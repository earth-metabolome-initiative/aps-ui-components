//! Which poses the page knows, computes and requests, decided apart from the
//! browser.

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fmt,
    sync::Arc,
};

use aps_animations::{
    scenes::{Part, Poses},
    theme,
};
use leptos::logging;
use serde::{Deserialize, Serialize};
use svgoat::{BuildError, Cast, Registry};

use crate::{
    drawings::Rows,
    keys::OrganizationKey,
    scenes::{SceneDigest, SceneText, StoreError},
    worker::JobError,
};

/// What the name of everything kept on the device begins with.
const KEPT: &str = "aps-lab-poses/";

/// The SHA-256 of all that poses are computed from, which
/// [`Poses::inputs`] gives.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Digest([u8; 32]);

impl Digest {
    /// Returns the digest of what fills the scenes of the lab in `cast`.
    ///
    /// # Errors
    /// As [`Poses::inputs`] says.
    pub fn of(registry: &Registry, cast: &Cast) -> Result<Self, BuildError> {
        Poses::inputs(registry, cast).map(Self)
    }

    /// Returns the digest of the bytes `bytes`.
    pub(crate) const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Returns its bytes, as `drawing_poses` holds them.
    #[must_use]
    pub const fn bytes(&self) -> &[u8] {
        self.0.as_slice()
    }

    /// Returns the name its record is kept under on the device.
    fn record(self) -> String {
        format!("{KEPT}record/{self}")
    }
}

impl fmt::Display for Digest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(formatter, "{byte:02x}"))
    }
}

impl fmt::Debug for Digest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

/// Where poses are computed and kept.
pub trait Device {
    /// Returns the text kept under `name`.
    fn kept(&self, name: &str) -> Option<String>;

    /// Keeps `text` under `name`.
    ///
    /// # Errors
    /// Why it cannot be kept.
    fn keep(&mut self, name: &str, text: &str) -> Result<(), StoreError>;

    /// Deletes what is kept under every name that begins with `start`.
    fn delete(&mut self, start: &str);

    /// Starts to compute the poses of `rows`, whose digest is `digest`. An
    /// answer for each part, or the reason there is none, reaches
    /// [`Desk::answered`] within a time limit. Nothing else is being computed.
    ///
    /// # Errors
    /// Why it cannot start.
    fn start(&mut self, digest: Digest, rows: &Rows) -> Result<(), JobError>;

    /// Stops what is being computed, which then gives no answer.
    fn stop(&mut self);
}

/// What is known of the poses of a digest.
#[derive(Debug, Clone)]
pub enum Resting {
    /// The poses.
    Known(Arc<Poses>),
    /// They are being computed, or wait for their turn.
    Computing,
    /// They cannot be computed, for the reason given.
    Failed(JobError),
}

/// What the computation of poses gives for one part. The one for the last part
/// ends it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Computed {
    /// The part.
    pub part: Part,
    /// The record, as `drawing_poses` holds it. The parts after `part` are
    /// empty.
    pub record: String,
    /// The scene composed on the way, by what it is found by.
    pub scene: Option<(SceneDigest, SceneText)>,
}

impl PartialEq for Resting {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Known(one), Self::Known(other)) => Arc::ptr_eq(one, other),
            (Self::Computing, Self::Computing) => true,
            (Self::Failed(one), Self::Failed(other)) => one == other,
            _ => false,
        }
    }
}

/// Decides which poses a device computes, keeps and requests.
#[derive(Debug)]
pub struct Desk<D> {
    /// The device.
    device: D,
    /// How many open steps need each digest.
    steps: BTreeMap<Digest, usize>,
    /// The poses found, up to the part beside them.
    known: BTreeMap<Digest, (Part, Arc<Poses>)>,
    /// Why the rest was not, which holds until the application is opened again.
    failed: BTreeMap<Digest, JobError>,
    /// The digests whose stored record this version cannot read.
    unreadable: BTreeSet<Digest>,
    /// What is being computed.
    running: Option<Digest>,
    /// What is computed after it, in order.
    waiting: VecDeque<(Digest, Rows)>,
}

impl<D: Device> Desk<D> {
    /// Returns a desk that knows what `device` keeps.
    pub const fn new(device: D) -> Self {
        Self {
            device,
            steps: BTreeMap::new(),
            known: BTreeMap::new(),
            failed: BTreeMap::new(),
            unreadable: BTreeSet::new(),
            running: None,
            waiting: VecDeque::new(),
        }
    }

    /// Returns the device.
    pub const fn device(&self) -> &D {
        &self.device
    }

    /// Returns what is known of the poses of `digest` up to `part`.
    #[must_use]
    pub fn resting(&self, digest: Digest, part: Part) -> Resting {
        if let Some((found, poses)) = self.known.get(&digest)
            && *found >= part
        {
            Resting::Known(Arc::clone(poses))
        } else if let Some(why) = self.failed.get(&digest) {
            Resting::Failed(why.clone())
        } else {
            Resting::Computing
        }
    }

    /// Notes that one more open step needs `digest`.
    pub fn opened(&mut self, digest: Digest) {
        *self.steps.entry(digest).or_default() += 1;
    }

    /// Notes that a step that needed `digest` is closed. What is being computed
    /// goes on, since the step may open again, and what waits is dropped.
    pub fn closed(&mut self, digest: Digest) {
        self.left(digest);
    }

    /// Notes that the drawings of a step changed, so that it needs `digest` no
    /// longer. Nobody will, unless another open step does.
    pub fn replaced(&mut self, digest: Digest) {
        if self.left(digest) && self.running == Some(digest) {
            self.stop();
            self.advance();
        }
    }

    /// Takes one step off `digest` and returns whether none is left.
    fn left(&mut self, digest: Digest) -> bool {
        let steps = self.steps.entry(digest).or_default();
        *steps = steps.saturating_sub(1);
        if *steps > 0 {
            return false;
        }
        self.steps.remove(&digest);
        self.waiting.retain(|(waiting, _)| *waiting != digest);
        true
    }

    /// Takes in what the replica holds for an open step, which are `rows` of
    /// `digest` and the record the organization has `stored`. Poses found
    /// nowhere are computed.
    pub fn read(&mut self, digest: Digest, rows: &Rows, stored: Option<&str>) {
        if let Some(record) = stored
            && !self.unreadable.contains(&digest)
        {
            match serde_json::from_str(record) {
                Ok(poses) => {
                    self.found(digest, poses);
                    return;
                }
                Err(error) => {
                    logging::error!("the stored poses of {digest} cannot be read, {error}");
                    self.unreadable.insert(digest);
                }
            }
        }
        if self.is_complete(digest)
            || self.failed.contains_key(&digest)
            || self.running == Some(digest)
            || self.waiting.iter().any(|(waiting, _)| *waiting == digest)
        {
            return;
        }
        let kept = self.device.kept(&digest.record());
        if let Some(poses) = kept.and_then(|record| serde_json::from_str(&record).ok()) {
            self.known.insert(digest, (Part::Packed, Arc::new(poses)));
            return;
        }
        self.waiting.push_back((digest, rows.clone()));
        self.advance();
    }

    /// Returns whether all poses of `digest` are known.
    fn is_complete(&self, digest: Digest) -> bool {
        matches!(self.known.get(&digest), Some((Part::Packed, _)))
    }

    /// Takes in the record of the organization. It takes the place of the one
    /// kept on the device, and of its computation.
    fn found(&mut self, digest: Digest, poses: Poses) {
        // Poses of one digest are equal, so a scene that plays keeps its own.
        if !self.is_complete(digest) {
            self.known.insert(digest, (Part::Packed, Arc::new(poses)));
        }
        self.failed.remove(&digest);
        self.device.delete(&digest.record());
        self.waiting.retain(|(waiting, _)| *waiting != digest);
        if self.running == Some(digest) {
            self.stop();
            self.advance();
        }
    }

    /// Returns whether this device has yet to request the poses of `digest` for
    /// `organization`, and notes that it does now.
    ///
    /// A service of another version stores them under another digest and
    /// deletes the request, and a device without this note would ask it
    /// forever.
    pub fn requests(&mut self, digest: Digest, organization: OrganizationKey) -> bool {
        let OrganizationKey { namespace_id, id } = organization;
        let name = format!("{KEPT}requested/{namespace_id}/{id}/{digest}");
        if self.device.kept(&name).is_some() {
            return false;
        }
        match self.device.keep(&name, "") {
            Ok(()) => true,
            Err(error) => {
                logging::error!("the poses of {digest} are not requested, {error}");
                false
            }
        }
    }

    /// Takes in a part computed for `digest`, or the reason there are no more,
    /// and returns the scene composed on the way. An answer nobody waits for is
    /// dropped.
    pub fn answered(
        &mut self,
        digest: Digest,
        answer: Result<Computed, JobError>,
    ) -> Option<(SceneDigest, SceneText)> {
        if self.running != Some(digest) {
            return None;
        }
        let read = answer.and_then(|Computed { part, record, scene }| {
            let poses = serde_json::from_str(&record).map_err(JobError::refused)?;
            Ok((part, record, Arc::new(poses), scene))
        });
        let (part, record, poses, scene) = match read {
            Ok(read) => read,
            Err(why) => {
                self.failed.insert(digest, why);
                // The worker may still be computing later parts.
                self.stop();
                self.advance();
                return None;
            }
        };
        // A computation that starts again finds fewer parts than are known.
        if self.known.get(&digest).is_none_or(|(known, _)| *known < part) {
            self.known.insert(digest, (part, poses));
        }
        if part == Part::Packed {
            if let Err(error) = self.device.keep(&digest.record(), &record) {
                logging::error!("the poses of {digest} are not kept, {error}");
            }
            self.running = None;
            self.advance();
        }
        scene
    }

    /// Deletes all that is kept and known, and stops what is being computed.
    pub fn forget(&mut self) {
        self.stop();
        self.waiting.clear();
        self.known.clear();
        self.failed.clear();
        self.unreadable.clear();
        self.device.delete(KEPT);
    }

    /// Stops what is being computed.
    fn stop(&mut self) {
        if self.running.take().is_some() {
            self.device.stop();
        }
    }

    /// Starts the next computation that can start, unless one runs.
    fn advance(&mut self) {
        while self.running.is_none()
            && let Some((digest, rows)) = self.waiting.pop_front()
        {
            match self.device.start(digest, &rows) {
                Ok(()) => self.running = Some(digest),
                Err(why) => {
                    self.failed.insert(digest, why);
                }
            }
        }
    }
}

/// Computes the poses of `rows` for the application of the module `module`,
/// gives `before` each part but the last as it is found, and returns the last.
/// This takes about ten seconds on a recent phone.
///
/// # Errors
/// [`JobError::Refused`] when the rows lack a drawing or do not make the scenes
/// of the lab.
pub fn compute(
    rows: &Rows,
    module: &str,
    mut before: impl FnMut(Computed),
) -> Result<Computed, JobError> {
    let (registry, cast) = rows.cast().map_err(JobError::refused)?;
    let mut last = Err(JobError::refused("the last part is not reached"));
    Poses::played(&registry, theme(), &cast, |part, poses, composed| {
        let scene = composed.map(|(scene, composed)| {
            (SceneDigest::of_lab(module, scene, rows, poses), SceneText::of(composed))
        });
        let record = serde_json::to_string(poses).map_err(JobError::refused);
        let computed = record.map(|record| Computed { part, record, scene });
        if part == Part::Packed {
            last = computed;
        } else {
            computed.into_iter().for_each(&mut before);
        }
    })
    .map_err(JobError::refused)?;
    last
}
