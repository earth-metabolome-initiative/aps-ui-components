//! Which scenes the page looks up, composes and keeps, decided apart from the
//! browser.

use std::collections::{BTreeMap, VecDeque};

use leptos::logging;

use super::{Job, SceneDigest, SceneText, StoreError};
use crate::worker::JobError;

/// Where scenes are composed and kept. What it finds reaches
/// [`SceneDesk::heard`].
pub trait SceneDevice {
    /// Looks for the scene kept for `digest` and notes that it is shown.
    /// [`SceneEvent::Looked`] follows within a time limit.
    fn look(&mut self, digest: SceneDigest);

    /// Keeps `text` for `digest`. [`SceneEvent::Stored`] says whether it
    /// worked.
    fn keep(&mut self, digest: SceneDigest, text: &SceneText);

    /// Deletes every scene that is kept.
    fn clear(&mut self);

    /// Starts to compose the scene of `job`, whose digest is `digest`.
    /// [`SceneEvent::Composed`] follows within a time limit. No other scene is
    /// being composed.
    ///
    /// # Errors
    /// Why it cannot start.
    fn start(&mut self, digest: SceneDigest, job: &Job) -> Result<(), JobError>;

    /// Stops what is being composed, which then gives no answer.
    fn stop(&mut self);
}

/// What a device found.
#[derive(Debug, Clone)]
pub enum SceneEvent {
    /// The scene kept for the digest, if any.
    Looked(SceneDigest, Option<SceneText>),
    /// Whether the scene of the digest is kept.
    Stored(SceneDigest, Result<(), StoreError>),
    /// The scene composed for the digest, or why there is none.
    Composed(SceneDigest, Result<SceneText, JobError>),
    /// A scene that the computation of the poses composed on its way.
    CameAlong(SceneDigest, SceneText),
}

/// What is known of the scene of a digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Making {
    /// It is being looked up or composed, or waits for its turn.
    Pending,
    /// The scene.
    Made(SceneText),
    /// It cannot be composed, for the reason given.
    Failed(JobError),
}

/// The situation of the scene of a digest.
#[derive(Debug)]
enum State {
    /// The device looks for it.
    Looking(Job),
    /// It waits to be composed.
    Waiting(Job),
    /// It is being composed.
    Composing,
    /// It is there.
    Made {
        /// The scene.
        text: SceneText,
        /// Whether the device keeps it.
        kept: bool,
    },
    /// It cannot be composed, which holds until the application is opened
    /// again.
    Failed(JobError),
}

/// Decides which scenes a device looks up, composes and keeps.
#[derive(Debug)]
pub struct SceneDesk<D> {
    /// The device.
    device: D,
    /// How many open steps show each scene.
    steps: BTreeMap<SceneDigest, usize>,
    /// The situation of each scene known of.
    states: BTreeMap<SceneDigest, State>,
    /// The scenes that wait, the next one first.
    queue: VecDeque<SceneDigest>,
    /// The scene that is being composed.
    composing: Option<SceneDigest>,
}

impl<D: SceneDevice> SceneDesk<D> {
    /// Returns a desk that knows of no scene yet.
    pub const fn new(device: D) -> Self {
        Self {
            device,
            steps: BTreeMap::new(),
            states: BTreeMap::new(),
            queue: VecDeque::new(),
            composing: None,
        }
    }

    /// Returns the device.
    pub const fn device(&self) -> &D {
        &self.device
    }

    /// Returns what is known of the scene of `digest`.
    #[must_use]
    pub fn making(&self, digest: SceneDigest) -> Making {
        match self.states.get(&digest) {
            Some(State::Made { text, .. }) => Making::Made(text.clone()),
            Some(State::Failed(why)) => Making::Failed(why.clone()),
            Some(State::Looking(_) | State::Waiting(_) | State::Composing) | None => {
                Making::Pending
            }
        }
    }

    /// Notes that a step that shows the scene of `digest` opens, which `job`
    /// composes. It goes before those that wait.
    pub fn opened(&mut self, digest: SceneDigest, job: &Job) {
        *self.steps.entry(digest).or_default() += 1;
        match self.states.get(&digest) {
            None => {
                self.states.insert(digest, State::Looking(job.clone()));
                self.device.look(digest);
            }
            Some(State::Waiting(_)) => {
                self.queue.retain(|waiting| *waiting != digest);
                self.queue.push_front(digest);
            }
            Some(State::Looking(_) | State::Composing | State::Made { .. } | State::Failed(_)) => {}
        }
    }

    /// Notes that a step that showed the scene of `digest` is closed. A scene
    /// that is being composed goes on, since the step may open again.
    pub fn closed(&mut self, digest: SceneDigest) {
        let steps = self.steps.entry(digest).or_default();
        *steps = steps.saturating_sub(1);
        if *steps > 0 {
            return;
        }
        self.steps.remove(&digest);
        match self.states.get(&digest) {
            Some(State::Waiting(_)) => {
                self.queue.retain(|waiting| *waiting != digest);
                self.states.remove(&digest);
            }
            Some(State::Made { kept: true, .. }) => {
                self.states.remove(&digest);
            }
            _ => {}
        }
    }

    /// Notes that the drawings of a step changed, so that it shows the scene of
    /// `digest` no longer. Nobody will, unless another open step does.
    pub fn replaced(&mut self, digest: SceneDigest) {
        self.closed(digest);
        if self.composing == Some(digest) && !self.is_shown(digest) {
            self.stop();
            self.advance();
        }
    }

    /// Returns whether an open step shows the scene of `digest`.
    fn is_shown(&self, digest: SceneDigest) -> bool {
        self.steps.contains_key(&digest)
    }

    /// Takes in what the device found. What nobody waits for is dropped.
    pub fn heard(&mut self, event: SceneEvent) {
        match event {
            SceneEvent::Looked(digest, text) => self.looked(digest, text),
            SceneEvent::Stored(digest, stored) => self.stored(digest, stored),
            SceneEvent::Composed(digest, scene) => self.composed(digest, scene),
            SceneEvent::CameAlong(digest, text) => self.came_along(digest, text),
        }
    }

    /// Takes in the scene the device keeps for `digest`, if any. One that it
    /// does not keep is composed first.
    fn looked(&mut self, digest: SceneDigest, text: Option<SceneText>) {
        let job = match self.states.remove(&digest) {
            Some(State::Looking(job)) => job,
            Some(state) => {
                self.states.insert(digest, state);
                return;
            }
            None => return,
        };
        if !self.is_shown(digest) {
            return;
        }
        if let Some(text) = text {
            self.states.insert(digest, State::Made { text, kept: true });
        } else {
            self.states.insert(digest, State::Waiting(job));
            self.queue.push_front(digest);
            self.advance();
        }
    }

    /// Takes in whether the device keeps the scene of `digest`. One it refuses
    /// stays in memory.
    fn stored(&mut self, digest: SceneDigest, stored: Result<(), StoreError>) {
        if let Err(error) = stored {
            logging::error!("the scene of {digest} is not kept, {error}");
            return;
        }
        let shown = self.is_shown(digest);
        if let Some(State::Made { kept, .. }) = self.states.get_mut(&digest) {
            *kept = true;
            if !shown {
                self.states.remove(&digest);
            }
        }
    }

    /// Takes in the scene composed for `digest`, or why there is none.
    fn composed(&mut self, digest: SceneDigest, scene: Result<SceneText, JobError>) {
        if self.composing != Some(digest) {
            return;
        }
        self.composing = None;
        match scene {
            Ok(text) => self.made(digest, text),
            Err(why) => {
                self.states.insert(digest, State::Failed(why));
            }
        }
        self.advance();
    }

    /// Takes in a scene that the computation of the poses composed on its way.
    fn came_along(&mut self, digest: SceneDigest, text: SceneText) {
        if matches!(self.states.get(&digest), Some(State::Made { .. })) {
            return;
        }
        self.queue.retain(|waiting| *waiting != digest);
        if self.composing == Some(digest) {
            self.stop();
        }
        self.made(digest, text);
        self.advance();
    }

    /// Shows `text` for `digest` and keeps it.
    fn made(&mut self, digest: SceneDigest, text: SceneText) {
        self.device.keep(digest, &text);
        self.states.insert(digest, State::Made { text, kept: false });
    }

    /// Forgets and deletes every scene, and stops what is being composed.
    pub fn forget(&mut self) {
        self.stop();
        self.states.clear();
        self.queue.clear();
        self.device.clear();
    }

    /// Stops what is being composed.
    fn stop(&mut self) {
        if let Some(digest) = self.composing.take() {
            self.states.remove(&digest);
            self.device.stop();
        }
    }

    /// Starts the next scene that can start, unless one is being composed.
    fn advance(&mut self) {
        while self.composing.is_none()
            && let Some(digest) = self.queue.pop_front()
        {
            let Some(State::Waiting(job)) = self.states.get(&digest) else { continue };
            let state = match self.device.start(digest, job) {
                Ok(()) => {
                    self.composing = Some(digest);
                    State::Composing
                }
                Err(why) => State::Failed(why),
            };
            self.states.insert(digest, state);
        }
    }
}
