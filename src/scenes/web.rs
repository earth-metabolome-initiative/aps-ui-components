//! The worker of the browser that composes scenes, and the database that keeps
//! them.

use std::time::Duration;

use leptos::{logging, prelude::*};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen_futures::spawn_local;

use super::{
    Job, SceneDevice, SceneDigest, SceneEvent, SceneEvents, SceneText,
    store::{Store, StoreError},
};
use crate::worker::{Hand, JobError, Timer};

/// The name of the database of the scenes.
const DATABASE: &str = "aps-scenes";

/// The bytes the kept scenes may take together.
const LIMIT: usize = 50_000_000;

/// How long the database may take to give a scene.
const LOOK_WITHIN: Duration = Duration::from_secs(5);

/// What the page sends to the worker.
#[derive(Serialize, Deserialize)]
struct Order {
    /// The digest, which the answer repeats.
    digest: SceneDigest,
    /// What to compose.
    job: Job,
}

/// What the worker answers.
#[derive(Serialize, Deserialize)]
struct Answer {
    /// The digest of the order.
    digest: SceneDigest,
    /// The scene, or why there is none.
    scene: Result<SceneText, JobError>,
}

/// The browser, which composes scenes in a worker of their own and keeps them
/// in its database.
#[derive(Debug)]
pub struct Studio {
    /// Where what it finds goes.
    events: SceneEvents,
    /// Composes.
    hand: Hand<SceneDigest>,
    /// Keeps.
    store: Store,
}

/// Adds `event` to `events`.
fn tell(events: SceneEvents, event: SceneEvent) {
    // Nobody listens once the application is closed.
    let _ = events.try_update(|heard| heard.push(event));
}

impl Studio {
    /// Returns the browser for an application whose module is at the absolute
    /// URL `module`, which adds what it finds to `events`.
    #[must_use]
    pub fn new(module: &str, events: SceneEvents) -> Self {
        Self::with_store(module, events, DATABASE, LIMIT)
    }

    /// Returns the same with the database `name`, which holds at most `limit`
    /// bytes.
    #[must_use]
    pub fn with_store(module: &str, events: SceneEvents, name: &str, limit: usize) -> Self {
        let hand = Hand::new(module.to_owned(), "aps_scene_answer", move |digest, text| {
            let scene = text.and_then(|text| {
                let answer: Answer = serde_json::from_str(&text).map_err(JobError::refused)?;
                if answer.digest == digest {
                    answer.scene
                } else {
                    Err(JobError::refused("the worker answers another order"))
                }
            });
            tell(events, SceneEvent::Composed(digest, scene));
        });
        Self { events, hand, store: Store::open(name, module, limit) }
    }

    /// Returns the same browser whose worker may take `within` for one scene
    /// and stays loaded for `idle` without one.
    #[must_use]
    pub const fn lasting(mut self, within: Duration, idle: Duration) -> Self {
        self.hand.within = within;
        self.hand.idle = idle;
        self
    }

    /// Returns whether the worker is loaded.
    #[must_use]
    pub fn is_loaded(&self) -> bool {
        self.hand.is_loaded()
    }
}

impl SceneDevice for Studio {
    fn look(&mut self, digest: SceneDigest) {
        let (store, events) = (self.store.clone(), self.events);
        let limit = Timer::start(LOOK_WITHIN, move || {
            tell(events, SceneEvent::Looked(digest, None));
        });
        spawn_local(async move {
            let text = store.look(digest).await.unwrap_or_else(|error| {
                logging::error!("the scene of {digest} cannot be looked up, {error}");
                None
            });
            // The limit of this look must not end a later one.
            drop(limit);
            tell(events, SceneEvent::Looked(digest, text));
        });
    }

    fn keep(&mut self, digest: SceneDigest, text: &SceneText) {
        let (store, events, text) = (self.store.clone(), self.events, text.clone());
        spawn_local(async move {
            tell(events, SceneEvent::Stored(digest, store.keep(digest, &text).await));
        });
    }

    fn clear(&mut self) {
        let store = self.store.clone();
        spawn_local(async move {
            match store.clear().await {
                // Without a storage nothing was kept either.
                Ok(()) | Err(StoreError::Absent) => {}
                Err(error) => logging::error!("the scenes are not deleted, {error}"),
            }
        });
    }

    fn start(&mut self, digest: SceneDigest, job: &Job) -> Result<(), JobError> {
        let order = Order { digest, job: job.clone() };
        self.hand.start(digest, serde_json::to_string(&order).map_err(JobError::refused)?)
    }

    fn stop(&mut self) {
        self.hand.stop();
    }
}

/// Composes the scene of `order` in the worker, which is the JSON of a digest
/// and a job, and returns the JSON of the digest with the scene or the reason
/// there is none.
///
/// # Errors
/// When `order` is none.
#[wasm_bindgen]
pub fn aps_scene_answer(order: &str) -> Result<String, String> {
    let Order { digest, job } = serde_json::from_str(order).map_err(|error| error.to_string())?;
    let answer = Answer { digest, scene: job.compose() };
    serde_json::to_string(&answer).map_err(|error| error.to_string())
}
