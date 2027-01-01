//! The scenes kept in the database of the browser.

use std::rc::Rc;

use js_sys::{Array, Promise};
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{IdbDatabase, IdbObjectStore, IdbRequest, IdbTransaction, IdbTransactionMode};

use super::{SceneDigest, SceneText};
use crate::worker::told;

/// The object store of the texts of the scenes, by their digests.
const TEXTS: &str = "texts";

/// The object store of the [`Note`] of each text, by the same digests.
const NOTES: &str = "notes";

/// Why the device keeps nothing.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    /// The browser has no storage for the page.
    #[error("the browser has no storage")]
    Absent,
    /// The browser refused, for the reason given.
    #[error("the browser refused, {0}")]
    Refused(String),
}

impl From<JsValue> for StoreError {
    fn from(error: JsValue) -> Self {
        Self::Refused(told(&error))
    }
}

/// What is noted of a kept scene.
#[derive(Serialize, Deserialize)]
struct Note {
    /// The module of the application that made it.
    module: String,
    /// The bytes of its text.
    bytes: usize,
    /// When it was last shown, in milliseconds since 1970.
    shown: f64,
}

/// The database of the scenes, which opens in the background.
#[derive(Debug, Clone)]
pub(super) struct Store {
    /// The module of the application.
    module: Rc<str>,
    /// The bytes the texts may take together.
    limit: usize,
    /// Gives the database once it is open.
    database: Promise,
}

impl Store {
    /// Opens the database `name` for the application of the module `module`, to
    /// hold at most `limit` bytes. The scenes of another module are deleted.
    pub(super) fn open(name: &str, module: &str, limit: usize) -> Self {
        let (name, module) = (name.to_owned(), Rc::<str>::from(module));
        let own = Rc::clone(&module);
        let database = wasm_bindgen_futures::future_to_promise(async move {
            let database = opened(&name).await?;
            sweep(&database, &own).await?;
            Ok(database.into())
        });
        Self { module, limit, database }
    }

    /// Returns a transaction over both object stores, and those.
    ///
    /// The transactions of a page run in the order they are made, and the calls
    /// of this store wait for one promise, so they run in their order too.
    async fn transaction(
        &self,
    ) -> Result<(IdbTransaction, IdbObjectStore, IdbObjectStore), JsValue> {
        let database = JsFuture::from(self.database.clone()).await?;
        both(database.unchecked_ref())
    }

    /// Returns the text kept for `digest` and notes that it is shown now.
    pub(super) async fn look(&self, digest: SceneDigest) -> Result<Option<SceneText>, StoreError> {
        let (_, texts, notes) = self.transaction().await?;
        let key = JsValue::from(digest.to_string());
        let Some(text) = done(&texts.get(&key)?).await?.as_string() else { return Ok(None) };
        notes.put_with_key(&self.note(text.len())?, &key)?;
        Ok(Some(SceneText::kept(text)))
    }

    /// Keeps `text` for `digest`. Those shown longest ago make room, and more
    /// of them when the browser refuses it.
    pub(super) async fn keep(
        &self,
        digest: SceneDigest,
        text: &SceneText,
    ) -> Result<(), StoreError> {
        if self.put(digest, text, self.limit).await.is_ok() {
            return Ok(());
        }
        let (transaction, _, notes) = self.transaction().await?;
        let held: usize = noted(&notes).await?.iter().map(|(_, note)| note.bytes).sum();
        transaction.abort()?;
        self.put(digest, text, held / 2).await
    }

    /// Keeps `text` for `digest` once those shown longest ago are deleted that
    /// stand over `limit` bytes together with it.
    async fn put(
        &self,
        digest: SceneDigest,
        text: &SceneText,
        limit: usize,
    ) -> Result<(), StoreError> {
        let text = text.as_str();
        let (transaction, texts, notes) = self.transaction().await?;
        let mut kept = noted(&notes).await?;
        kept.sort_by(|(_, one), (_, other)| one.shown.total_cmp(&other.shown));
        let mut bytes = text.len() + kept.iter().map(|(_, note)| note.bytes).sum::<usize>();
        for (key, note) in kept {
            if bytes <= limit {
                break;
            }
            texts.delete(&key)?;
            notes.delete(&key)?;
            bytes -= note.bytes;
        }
        let key = JsValue::from(digest.to_string());
        texts.put_with_key(&text.into(), &key)?;
        notes.put_with_key(&self.note(text.len())?, &key)?;
        Ok(ended(&transaction).await?)
    }

    /// Deletes every scene.
    pub(super) async fn clear(&self) -> Result<(), StoreError> {
        let (transaction, texts, notes) = self.transaction().await?;
        texts.clear()?;
        notes.clear()?;
        Ok(ended(&transaction).await?)
    }

    /// Returns the note of a text of `bytes` bytes shown now.
    fn note(&self, bytes: usize) -> Result<JsValue, StoreError> {
        let note = Note { module: self.module.to_string(), bytes, shown: js_sys::Date::now() };
        serde_json::to_string(&note)
            .map(JsValue::from)
            .map_err(|error| StoreError::Refused(error.to_string()))
    }
}

/// Opens the database `name`, which is made when it is not there.
async fn opened(name: &str) -> Result<IdbDatabase, JsValue> {
    let scope = js_sys::global().unchecked_into::<web_sys::Window>();
    let factory = scope.indexed_db()?.ok_or("the browser has no database")?;
    let request = factory.open_with_u32(name, 1)?;
    let opening = request.clone();
    let fill = Closure::<dyn FnMut()>::new(move || {
        if let Ok(database) = opening.result() {
            let database: IdbDatabase = database.unchecked_into();
            for store in [TEXTS, NOTES] {
                // A store that is missing shows at the first transaction.
                let _ = database.create_object_store(store);
            }
        }
    });
    request.set_onupgradeneeded(Some(fill.as_ref().unchecked_ref()));
    Ok(done(&request).await?.unchecked_into())
}

/// Deletes the scenes that another module than `module` made.
async fn sweep(database: &IdbDatabase, module: &str) -> Result<(), JsValue> {
    let (transaction, texts, notes) = both(database)?;
    for (key, note) in noted(&notes).await? {
        if note.module != module {
            texts.delete(&key)?;
            notes.delete(&key)?;
        }
    }
    ended(&transaction).await
}

/// Returns a transaction over both object stores of `database`, and those.
fn both(
    database: &IdbDatabase,
) -> Result<(IdbTransaction, IdbObjectStore, IdbObjectStore), JsValue> {
    let names = Array::of2(&TEXTS.into(), &NOTES.into());
    let transaction =
        database.transaction_with_str_sequence_and_mode(&names, IdbTransactionMode::Readwrite)?;
    let [texts, notes] = [TEXTS, NOTES].map(|name| transaction.object_store(name));
    Ok((transaction, texts?, notes?))
}

/// Returns every note of `notes` beside its key. One that cannot be read counts
/// as that of another module.
async fn noted(notes: &IdbObjectStore) -> Result<Vec<(JsValue, Note)>, JsValue> {
    // Both are asked before either is awaited, which keeps them in step.
    let (keys, values) = (notes.get_all_keys()?, notes.get_all()?);
    let keys: Array = done(&keys).await?.unchecked_into();
    let values: Array = done(&values).await?.unchecked_into();
    let read = |value: JsValue| {
        value
            .as_string()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_else(|| Note { module: String::new(), bytes: 0, shown: 0.0 })
    };
    Ok(keys.iter().zip(values.iter()).map(|(key, value)| (key, read(value))).collect())
}

/// Returns what `request` gives.
async fn done(request: &IdbRequest) -> Result<JsValue, JsValue> {
    let heard = Promise::new(&mut |resolve, reject| {
        request.set_onsuccess(Some(&resolve));
        request.set_onerror(Some(&reject));
    });
    JsFuture::from(heard).await.map_err(|_| refusal(request.error().ok().flatten()))?;
    request.result()
}

/// Waits until `transaction` is written.
async fn ended(transaction: &IdbTransaction) -> Result<(), JsValue> {
    let heard = Promise::new(&mut |resolve, reject| {
        transaction.set_oncomplete(Some(&resolve));
        transaction.set_onabort(Some(&reject));
    });
    JsFuture::from(heard).await.map(drop).map_err(|_| refusal(transaction.error()))
}

/// Returns what JavaScript throws for `error`.
fn refusal(error: Option<web_sys::DomException>) -> JsValue {
    error.map_or_else(|| "it gives no reason".into(), JsValue::from)
}
