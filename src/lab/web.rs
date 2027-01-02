//! The worker of the browser that computes poses, and the storage that keeps
//! them.

use std::time::Duration;

use js_sys::Function;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use web_sys::Storage;

use super::{Computed, Device, Digest, compute};
use crate::{
    drawings::Rows,
    scenes::StoreError,
    worker::{Hand, JobError},
};

/// What the page sends to the worker.
#[derive(Serialize, Deserialize)]
struct Job {
    /// The digest, which the answer repeats.
    digest: Digest,
    /// The module of the application, by which the scenes composed on the way
    /// are found.
    module: String,
    /// The rows.
    rows: Rows,
}

/// One answer of the worker.
#[derive(Serialize, Deserialize)]
struct Answer {
    /// The digest of the job.
    digest: Digest,
    /// What it computed, or the reason there is nothing.
    computed: Result<Computed, JobError>,
}

/// What a device computed, in order and each beside its digest, until the desk
/// takes it in.
pub type Answers = RwSignal<Vec<(Digest, Result<Computed, JobError>)>>;

/// The browser, which computes poses in a worker of their own and keeps them in
/// the local storage of the page.
#[derive(Debug)]
pub struct Browser {
    /// Computes.
    hand: Hand<Digest>,
}

impl Browser {
    /// Returns the browser for an application whose module is at the absolute
    /// URL `module`. It adds what its worker finds to `answers`.
    #[must_use]
    pub fn new(module: String, answers: Answers) -> Self {
        let hand = Hand::new(module, "aps_lab_poses_answer", move |digest, text| {
            let computed = text.and_then(|text| {
                let answer: Answer = serde_json::from_str(&text).map_err(JobError::refused)?;
                if answer.digest == digest {
                    answer.computed
                } else {
                    Err(JobError::refused("the worker answers another job"))
                }
            });
            answers.update(|answers| answers.push((digest, computed)));
        });
        Self { hand }
    }

    /// Returns the same browser whose worker may take `within` for one digest.
    #[must_use]
    pub const fn within(mut self, within: Duration) -> Self {
        self.hand.within = within;
        self
    }
}

/// Returns the local storage of the page.
fn storage() -> Option<Storage> {
    window().local_storage().ok().flatten()
}

impl Device for Browser {
    fn kept(&self, name: &str) -> Option<String> {
        storage()?.get_item(name).ok().flatten()
    }

    fn keep(&mut self, name: &str, text: &str) -> Result<(), StoreError> {
        Ok(storage().ok_or(StoreError::Absent)?.set_item(name, text)?)
    }

    fn delete(&mut self, start: &str) {
        let Some(storage) = storage() else { return };
        let names: Vec<String> = (0..storage.length().unwrap_or_default())
            .filter_map(|index| storage.key(index).ok().flatten())
            .filter(|name| name.starts_with(start))
            .collect();
        for name in names {
            // Only a name that is not there is refused.
            let _ = storage.remove_item(&name);
        }
    }

    fn start(&mut self, digest: Digest, rows: &Rows) -> Result<(), JobError> {
        let job = Job { digest, module: self.hand.module().to_owned(), rows: rows.clone() };
        self.hand.start(digest, serde_json::to_string(&job).map_err(JobError::refused)?)
    }

    fn stop(&mut self) {
        self.hand.stop();
    }
}

/// Computes the poses of `job` in the worker, which is the JSON of a digest,
/// its rows and the module. It gives `before` the JSON of the digest with each
/// part it finds, and returns that with the last one or with the reason there
/// is none.
///
/// # Errors
/// When `job` is none.
#[wasm_bindgen]
pub fn aps_lab_poses_answer(job: &str, before: &Function) -> Result<String, String> {
    let Job { digest, module, rows } =
        serde_json::from_str(job).map_err(|error| error.to_string())?;
    let told = |computed| serde_json::to_string(&Answer { digest, computed });
    let last = compute(&rows, &module, |part| {
        if let Ok(answer) = told(Ok(part)) {
            // The worker can always send a text.
            let _ = before.call1(&JsValue::NULL, &answer.into());
        }
    });
    told(last).map_err(|error| error.to_string())
}
