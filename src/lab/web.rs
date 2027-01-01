//! The worker of the browser that computes poses, and the storage that keeps
//! them.

use std::time::Duration;

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::{
    Blob, BlobPropertyBag, DedicatedWorkerGlobalScope, ErrorEvent, MessageEvent, Storage, Url,
    Worker, WorkerOptions, WorkerType,
};

use super::{Device, Digest, LabPoses, compute};
use crate::drawings::Rows;

/// The name of the worker, by which the application tells it from its others.
const WORKER: &str = "aps-lab-poses";

/// How long a worker may take for one digest. A recent phone needs under a
/// minute over `https`. Safari runs a page served over `http` about thirty
/// times slower.
const WITHIN: Duration = Duration::from_mins(10);

/// What the page sends to the worker.
#[derive(Serialize, Deserialize)]
struct Job {
    /// The digest, which the answer repeats.
    digest: Digest,
    /// The JSON of the rows.
    rows: String,
}

/// What the worker answers.
#[derive(Serialize, Deserialize)]
struct Answer {
    /// The digest of the job.
    digest: Digest,
    /// The record, or the reason there is none.
    record: Result<String, String>,
}

/// Where the answers go, each beside its digest.
pub type Answers = RwSignal<Option<(Digest, Result<String, String>)>>;

/// A worker that computes, with what listens to it.
#[derive(Debug)]
struct Running {
    /// The worker.
    worker: Worker,
    /// The timer that ends it.
    timer: i32,
    /// Hears its answer.
    _message: Closure<dyn FnMut(MessageEvent)>,
    /// Hears that it broke down.
    _error: Closure<dyn FnMut(ErrorEvent)>,
    /// Hears the timer.
    _expired: Closure<dyn FnMut()>,
}

/// The browser, which computes poses in a worker of their own and keeps them in
/// the local storage of the page.
#[derive(Debug)]
pub struct Browser {
    /// The URL of the JavaScript module that `wasm-bindgen` wrote for the
    /// application.
    module: String,
    /// Where the answers go.
    answers: Answers,
    /// How long a worker may take.
    within: Duration,
    /// The worker that computes.
    running: Option<Running>,
}

impl LabPoses<Browser> {
    /// Returns the poses of an application whose JavaScript module, as
    /// `wasm-bindgen` wrote it, is at the absolute URL `module`. Its
    /// WebAssembly is beside it.
    ///
    /// The worker loads the same module, and with it runs the `main` of the
    /// application, which has to return at once when [`Browser::is_worker`].
    #[must_use]
    pub fn new(module: String) -> Self {
        let answers = RwSignal::new(None);
        Self::with_device(Browser::new(module, answers), answers)
    }
}

impl Browser {
    /// Returns the browser for an application whose module is at the absolute
    /// URL `module`. It sets `answers` to what its worker finds.
    #[must_use]
    pub const fn new(module: String, answers: Answers) -> Self {
        Self { module, answers, within: WITHIN, running: None }
    }

    /// Returns the same browser whose worker may take `within` for one digest.
    #[must_use]
    pub const fn within(mut self, within: Duration) -> Self {
        self.within = within;
        self
    }

    /// Returns whether the code runs in the worker that computes poses.
    #[must_use]
    pub fn is_worker() -> bool {
        js_sys::global()
            .dyn_into::<DedicatedWorkerGlobalScope>()
            .is_ok_and(|scope| scope.name() == WORKER)
    }

    /// Returns a worker that loads the module and then serves one job.
    ///
    /// # Errors
    /// What the browser refuses it with.
    fn worker(&self) -> Result<Worker, JsValue> {
        let url = Url::new(&self.module)?;
        let path = url.pathname();
        let path = path.strip_suffix(".js").unwrap_or(&path);
        url.set_pathname(&format!("{path}_bg.wasm"));
        let [module, wasm] =
            [&self.module, &url.href()].map(|url| js_sys::JSON::stringify(&url.as_str().into()));
        // The worker says that it listens before the job can be sent.
        let source = format!(
            "const module = await import({});
             await module.default({{ module_or_path: {} }});
             self.onmessage = event => self.postMessage(module.aps_lab_poses_answer(event.data));
             self.postMessage(null);",
            String::from(module?),
            String::from(wasm?),
        );
        let options = BlobPropertyBag::new();
        options.set_type("text/javascript");
        let parts = js_sys::Array::of1(&source.into());
        let blob = Blob::new_with_str_sequence_and_options(&parts, &options)?;
        let script = Url::create_object_url_with_blob(&blob)?;
        let options = WorkerOptions::new();
        options.set_type(WorkerType::Module);
        options.set_name(WORKER);
        let worker = Worker::new_with_options(&script, &options);
        // The worker holds on to its script from its construction on.
        Url::revoke_object_url(&script)?;
        worker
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

    fn keep(&mut self, name: &str, text: &str) -> Result<(), String> {
        let storage = storage().ok_or("the browser has no storage")?;
        storage.set_item(name, text).map_err(|error| format!("{error:?}"))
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

    fn start(&mut self, digest: Digest, rows: &Rows) -> Result<(), String> {
        let rows = serde_json::to_string(rows).map_err(|error| error.to_string())?;
        let job =
            serde_json::to_string(&Job { digest, rows }).map_err(|error| error.to_string())?;
        let worker = self.worker().map_err(|error| format!("{error:?}"))?;
        let answers = self.answers;

        let to = worker.clone();
        let message = Closure::new(move |event: MessageEvent| {
            let Some(text) = event.data().as_string() else {
                // It listens. A text can always be sent to it.
                let _ = to.post_message(&JsValue::from_str(&job));
                return;
            };
            if let Ok(Answer { digest, record }) = serde_json::from_str(&text) {
                answers.set(Some((digest, record)));
            }
        });
        worker.set_onmessage(Some(message.as_ref().unchecked_ref()));
        let error = Closure::new(move |event: ErrorEvent| {
            // A module that cannot be loaded gives an event without a message.
            let why = js_sys::Reflect::get(&event, &"message".into())
                .ok()
                .and_then(|message| message.as_string())
                .unwrap_or_else(|| "the worker cannot start".to_owned());
            answers.set(Some((digest, Err(why))));
        });
        worker.set_onerror(Some(error.as_ref().unchecked_ref()));
        let expired = Closure::new(move || {
            answers.set(Some((digest, Err("the time limit passed".to_owned()))));
        });
        let limit = i32::try_from(self.within.as_millis()).unwrap_or(i32::MAX);
        let call = expired.as_ref().unchecked_ref();
        let timer = window().set_timeout_with_callback_and_timeout_and_arguments_0(call, limit);
        let timer = timer.map_err(|error| format!("{error:?}"))?;
        self.running =
            Some(Running { worker, timer, _message: message, _error: error, _expired: expired });
        Ok(())
    }

    fn stop(&mut self) {
        if let Some(running) = self.running.take() {
            running.worker.terminate();
            window().clear_timeout_with_handle(running.timer);
        }
    }
}

/// Computes the poses of `job` in the worker, which is the JSON of a digest and
/// its rows, and returns the JSON of the digest with its record or the reason
/// there is none.
///
/// # Errors
/// When `job` is none.
#[wasm_bindgen]
pub fn aps_lab_poses_answer(job: &str) -> Result<String, String> {
    let Job { digest, rows } = serde_json::from_str(job).map_err(|error| error.to_string())?;
    let answer = Answer { digest, record: compute(&rows) };
    serde_json::to_string(&answer).map_err(|error| error.to_string())
}
