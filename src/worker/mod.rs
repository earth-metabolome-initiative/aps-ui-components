//! The workers of the browser, in which the page computes what takes long.

use std::{cell::RefCell, fmt, rc::Rc, time::Duration};

use js_sys::Array;
use leptos::{
    leptos_dom::helpers::{TimeoutHandle, set_timeout_with_handle},
    logging,
};
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{
    Blob, BlobPropertyBag, DedicatedWorkerGlobalScope, ErrorEvent, MessageEvent, Url, Worker,
    WorkerOptions, WorkerType,
};

/// The name of every worker of this crate, by which the application tells them
/// from its own.
const NAME: &str = "aps-ui-components";

/// How long a worker may take for one job. A recent phone needs under a minute
/// over `https`. Safari runs a page served over `http` about thirty times
/// slower.
pub(crate) const WITHIN: Duration = Duration::from_mins(10);

/// How long a worker without a job stays loaded.
const IDLE: Duration = Duration::from_mins(1);

/// Why a worker gives no result.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
pub enum JobError {
    /// The browser starts no worker.
    #[error("the worker cannot start, {0}")]
    Start(String),
    /// The worker broke down.
    #[error("the worker broke down, {0}")]
    Broke(String),
    /// The worker took too long.
    #[error("the time limit passed")]
    Expired,
    /// The job cannot be done, for the reason given.
    #[error("{0}")]
    Refused(String),
}

impl JobError {
    /// Returns the refusal of a job for the reason `error`.
    pub(crate) fn refused(error: impl fmt::Display) -> Self {
        Self::Refused(error.to_string())
    }
}

/// Returns whether the code runs in a worker of this crate. The `main` of an
/// application has to return at once when it does, since a worker loads the
/// module of the application and with it runs its `main`.
#[must_use]
pub fn is_worker() -> bool {
    js_sys::global()
        .dyn_into::<DedicatedWorkerGlobalScope>()
        .is_ok_and(|scope| scope.name() == NAME)
}

/// Returns what JavaScript says of `value`.
pub(crate) fn told(value: &JsValue) -> String {
    format!("{value:?}")
}

/// A timer, which dropping it stops.
pub(crate) struct Timer(TimeoutHandle);

impl Timer {
    /// Returns a timer that calls `then` after `wait`, none when the browser
    /// refuses it.
    pub(crate) fn start(wait: Duration, then: impl FnOnce() + 'static) -> Option<Self> {
        set_timeout_with_handle(then, wait)
            .inspect_err(|error| logging::error!("no timer starts, {}", told(error)))
            .ok()
            .map(Self)
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        self.0.clear();
    }
}

/// A worker that is loaded, which dropping it ends.
struct Loaded<K> {
    /// The worker.
    worker: Worker,
    /// Whether it listens.
    listens: bool,
    /// What the job it does is known by.
    doing: Option<K>,
    /// The job, until the worker listens.
    job: Option<String>,
    /// Ends the worker, when its job takes too long or none comes.
    timer: Option<Timer>,
    /// Hears its answers.
    _message: Closure<dyn FnMut(MessageEvent)>,
    /// Hears that it broke down.
    _error: Closure<dyn FnMut(ErrorEvent)>,
}

impl<K> Drop for Loaded<K> {
    fn drop(&mut self) {
        self.worker.set_onmessage(None);
        self.worker.set_onerror(None);
        self.worker.terminate();
    }
}

/// The worker of a [`Hand`], while it is loaded.
type Slot<K> = Rc<RefCell<Option<Loaded<K>>>>;

/// Hears the answers to the job known by the first.
type Hear<K> = Rc<dyn Fn(K, Result<String, JobError>)>;

/// Does one job at a time in a worker, which stays loaded for a while between
/// two jobs.
pub(crate) struct Hand<K> {
    /// The URL of the JavaScript module that `wasm-bindgen` wrote for the
    /// application.
    module: String,
    /// The function of the module that takes the text of a job and returns that
    /// of its last answer. It may give answers before that to the function it
    /// takes as its second argument.
    entry: &'static str,
    /// How long a job may take.
    pub(crate) within: Duration,
    /// How long the worker stays loaded without a job.
    pub(crate) idle: Duration,
    /// Hears the answers.
    hear: Hear<K>,
    /// The worker.
    slot: Slot<K>,
}

impl<K> fmt::Debug for Hand<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Hand").field("entry", &self.entry).finish_non_exhaustive()
    }
}

/// Ends the worker of `slot` and tells `hear` that its job failed by `why`.
fn fail<K>(slot: &Slot<K>, hear: &Hear<K>, why: JobError) {
    // The borrow ends before `hear` runs.
    let doing = slot.borrow_mut().take().and_then(|mut loaded| loaded.doing.take());
    if let Some(doing) = doing {
        hear(doing, Err(why));
    }
}

impl<K: Copy + 'static> Hand<K> {
    /// Returns a hand that does its jobs with the function `entry` of the
    /// module at the absolute URL `module`, and tells `hear` the answers.
    pub(crate) fn new(
        module: String,
        entry: &'static str,
        hear: impl Fn(K, Result<String, JobError>) + 'static,
    ) -> Self {
        Self { module, entry, within: WITHIN, idle: IDLE, hear: Rc::new(hear), slot: Rc::default() }
    }

    /// Returns the URL of the module.
    pub(crate) fn module(&self) -> &str {
        &self.module
    }

    /// Returns whether the worker is loaded.
    pub(crate) fn is_loaded(&self) -> bool {
        self.slot.borrow().is_some()
    }

    /// Starts `job`, known by `key`. Its last answer, or the reason there is
    /// none, is heard within the time limit. No other job is being done.
    ///
    /// # Errors
    /// [`JobError::Start`] when the browser refuses the worker.
    pub(crate) fn start(&self, key: K, job: String) -> Result<(), JobError> {
        let mut slot = self.slot.borrow_mut();
        let loaded = match &mut *slot {
            Some(loaded) => loaded,
            empty => {
                let loaded = self.load().map_err(|error| JobError::Start(told(&error)))?;
                empty.insert(loaded)
            }
        };
        let (expired, hear) = (Rc::clone(&self.slot), Rc::clone(&self.hear));
        loaded.timer = Timer::start(self.within, move || fail(&expired, &hear, JobError::Expired));
        loaded.doing = Some(key);
        if loaded.listens {
            // A text can always be sent.
            let _ = loaded.worker.post_message(&JsValue::from_str(&job));
        } else {
            loaded.job = Some(job);
        }
        Ok(())
    }

    /// Ends the worker and with it its job, which then gives no answer.
    pub(crate) fn stop(&self) {
        self.slot.borrow_mut().take();
    }

    /// Returns a worker that loads the module.
    ///
    /// # Errors
    /// What the browser refuses it with.
    fn load(&self) -> Result<Loaded<K>, JsValue> {
        let script = self.script()?;
        let worker = Worker::new_with_options(&script, &options());
        // The worker holds on to its script from its construction on.
        Url::revoke_object_url(&script)?;
        let worker = worker?;
        let (slot, hear, idle) = (Rc::clone(&self.slot), Rc::clone(&self.hear), self.idle);
        let message = Closure::new(move |event: MessageEvent| {
            let data = event.data();
            // An answer before the last one comes in an array.
            let before = data.dyn_ref::<Array>().and_then(|answer| answer.get(0).as_string());
            let goes_on = before.is_some();
            let text = before.or_else(|| data.as_string());
            let doing = {
                let mut slot_now = slot.borrow_mut();
                let Some(loaded) = &mut *slot_now else { return };
                if text.is_none() {
                    // It says that it listens.
                    loaded.listens = true;
                    if let Some(job) = loaded.job.take() {
                        let _ = loaded.worker.post_message(&JsValue::from_str(&job));
                    }
                    return;
                }
                if goes_on {
                    loaded.doing
                } else {
                    let unused = Rc::clone(&slot);
                    loaded.timer = Timer::start(idle, move || drop(unused.borrow_mut().take()));
                    loaded.doing.take()
                }
            };
            if let (Some(doing), Some(text)) = (doing, text) {
                hear(doing, Ok(text));
            }
        });
        worker.set_onmessage(Some(message.as_ref().unchecked_ref()));
        let (slot, hear) = (Rc::clone(&self.slot), Rc::clone(&self.hear));
        let error = Closure::new(move |event: ErrorEvent| {
            // A browser may give an event without a message.
            let message = js_sys::Reflect::get(&event, &"message".into()).ok();
            let why = message.and_then(|message| message.as_string()).unwrap_or_default();
            fail(&slot, &hear, JobError::Broke(why));
        });
        worker.set_onerror(Some(error.as_ref().unchecked_ref()));
        Ok(Loaded {
            worker,
            listens: false,
            doing: None,
            job: None,
            timer: None,
            _message: message,
            _error: error,
        })
    }

    /// Returns the URL of the script of the worker.
    ///
    /// # Errors
    /// What the browser refuses it with.
    fn script(&self) -> Result<String, JsValue> {
        let url = Url::new(&self.module)?;
        let path = url.pathname();
        let path = path.strip_suffix(".js").unwrap_or(&path);
        url.set_pathname(&format!("{path}_bg.wasm"));
        let quoted = |text: &str| js_sys::JSON::stringify(&text.into()).map(String::from);
        let (module, wasm, entry) = (quoted(&self.module)?, quoted(&url.href())?, self.entry);
        let import = format!("const module = await import({module});");
        let load = format!("await module.default({{ module_or_path: {wasm} }});");
        let before = "const before = answer => self.postMessage([answer]);";
        let call = format!("module.{entry}(data, before)");
        let answer = format!("self.onmessage = ({{ data }}) => self.postMessage({call});");
        // The worker says that it listens before a job can be sent.
        let listens = "self.postMessage(null);";
        let parts = [&import, &load, before, &answer, listens];
        let parts: Array = parts.into_iter().map(JsValue::from_str).collect();
        let options = BlobPropertyBag::new();
        options.set_type("text/javascript");
        let blob = Blob::new_with_str_sequence_and_options(&parts, &options)?;
        Url::create_object_url_with_blob(&blob)
    }
}

/// Returns what every worker is started with.
fn options() -> WorkerOptions {
    let options = WorkerOptions::new();
    options.set_type(WorkerType::Module);
    options.set_name(NAME);
    options
}
