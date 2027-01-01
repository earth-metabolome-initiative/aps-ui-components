//! Which poses the page knows, computes and requests, decided apart from the
//! browser.

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fmt,
    sync::Arc,
};

use aps_animations::{scenes::Poses, theme};
use leptos::logging;
use serde::{Deserialize, Serialize};
use svgoat::{BuildError, Cast, Registry};

use crate::{drawings::Rows, keys::OrganizationKey};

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
    fn keep(&mut self, name: &str, text: &str) -> Result<(), String>;

    /// Deletes what is kept under every name that begins with `start`.
    fn delete(&mut self, start: &str);

    /// Starts to compute the poses of `rows`, whose digest is `digest`. The
    /// answer, or the reason there is none, reaches [`Desk::answered`] within a
    /// time limit. Nothing else is being computed.
    ///
    /// # Errors
    /// Why it cannot start.
    fn start(&mut self, digest: Digest, rows: &Rows) -> Result<(), String>;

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
    Failed(String),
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
    /// The poses found.
    known: BTreeMap<Digest, Arc<Poses>>,
    /// Why others were not, which holds until the application is opened again.
    failed: BTreeMap<Digest, String>,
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

    /// Returns what is known of the poses of `digest`.
    #[must_use]
    pub fn resting(&self, digest: Digest) -> Resting {
        if let Some(poses) = self.known.get(&digest) {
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
        if self.known.contains_key(&digest)
            || self.failed.contains_key(&digest)
            || self.running == Some(digest)
            || self.waiting.iter().any(|(waiting, _)| *waiting == digest)
        {
            return;
        }
        let kept = self.device.kept(&digest.record());
        if let Some(poses) = kept.and_then(|record| serde_json::from_str(&record).ok()) {
            self.known.insert(digest, Arc::new(poses));
            return;
        }
        self.waiting.push_back((digest, rows.clone()));
        self.advance();
    }

    /// Takes in the record of the organization. It takes the place of the one
    /// kept on the device, and of its computation.
    fn found(&mut self, digest: Digest, poses: Poses) {
        // Poses of one digest are equal, so a scene that plays keeps its own.
        self.known.entry(digest).or_insert_with(|| Arc::new(poses));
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

    /// Takes in the record computed for `digest`, or the reason there is none.
    /// An answer nobody waits for is dropped.
    pub fn answered(&mut self, digest: Digest, answer: Result<String, String>) {
        if self.running != Some(digest) {
            return;
        }
        self.stop();
        let poses = answer.and_then(|record| {
            let poses = serde_json::from_str(&record).map_err(|error| error.to_string())?;
            Ok((record, poses))
        });
        match poses {
            Ok((record, poses)) => {
                if let Err(error) = self.device.keep(&digest.record(), &record) {
                    logging::error!("the poses of {digest} are not kept, {error}");
                }
                self.known.insert(digest, Arc::new(poses));
            }
            Err(why) => {
                self.failed.insert(digest, why);
            }
        }
        self.advance();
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

/// Computes the poses of the JSON of [`Rows`] and returns their JSON, as
/// `drawing_poses` holds it. This takes the better part of a minute.
///
/// # Errors
/// Why there are none.
pub fn compute(rows: &str) -> Result<String, String> {
    let rows: Rows = serde_json::from_str(rows).map_err(|error| error.to_string())?;
    let (registry, cast) = rows.cast().map_err(|error| error.to_string())?;
    let poses = Poses::played(&registry, theme(), &cast).map_err(|error| error.to_string())?;
    serde_json::to_string(&poses).map_err(|error| error.to_string())
}
