//! The scenes of a page with the real worker and the real database, over the
//! demo's snapshot. `wasm-bindgen-test` runs it in a browser.
#![cfg(target_arch = "wasm32")]

use std::{sync::Arc, time::Duration};

use aps::asset_models;
use aps_animations::scenes::StageScene;
use aps_ui_components::{
    drawings::Rows,
    keys::AssetModelKey,
    scenes::{
        Job, Making, SceneDesk, SceneDevice, SceneDigest, SceneEvent, SceneText, Scenes, Studio,
    },
    worker::{JobError, is_worker},
};
use diesel::{Connection, ExpressionMethods, QueryDsl, RunQueryDsl, SqliteConnection};
use leptos::{mount::mount_to_body, prelude::*};
use rosetta_uuid::Uuid;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

/// The database `cargo xtask demo-snapshot` writes.
const SNAPSHOT: &[u8] = include_bytes!("../examples/runner-demo/snapshot.sqlite");

/// A limit that nothing here reaches.
const ROOM: usize = 1_000_000;

/// An hour, which nothing here takes.
const HOUR: Duration = Duration::from_hours(1);

/// Returns the URL of the module of this test.
fn module() -> String {
    js_sys::eval(
        "performance.getEntriesByType('resource').map(entry => entry.name).find(name => name.endsWith('_bg.wasm'))",
    )
    .unwrap()
    .as_string()
    .unwrap()
    .replace("_bg.wasm", ".js")
}

/// The cut of a leaf off the model `plant` of the snapshot.
fn cut(plant: &str) -> Job {
    let mut connection = SqliteConnection::establish(":memory:").unwrap();
    connection.deserialize_readonly_database_from_buffer(SNAPSHOT).unwrap();
    let models = [("source", plant), ("wrap", "Coffee filter"), ("scissors", "Scissors")];
    let models = models.map(|(key, name)| {
        let (namespace_id, id): (Uuid, Uuid) = asset_models::table
            .filter(asset_models::name.eq(name))
            .select((asset_models::namespace_id, asset_models::id))
            .first(&mut connection)
            .unwrap();
        (key, AssetModelKey { namespace_id, id })
    });
    let rows = Rows::read(&mut connection, &models).unwrap();
    Job::Stage { scene: StageScene::LeafCutScissors, rows: Arc::new(rows) }
}

/// Returns the owner of what a page shows, once effects can run.
fn page() -> Owner {
    // Mounting anything sets up what runs the effects.
    mount_to_body(|| ());
    let owner = Owner::new();
    owner.set();
    owner
}

/// Lets `wait` pass.
async fn pause(wait: Duration) {
    let passed = js_sys::Promise::new(&mut |resolve, _| {
        set_timeout(move || drop(resolve.call0(&resolve)), wait);
    });
    JsFuture::from(passed).await.unwrap();
}

/// Returns what the browser found until `wanted` picks something of it, for a
/// minute at most.
async fn heard<T>(
    events: RwSignal<Vec<SceneEvent>>,
    mut wanted: impl FnMut(SceneEvent) -> Option<T>,
) -> T {
    for _ in 0..1200 {
        let found = events.try_update_untracked(std::mem::take).unwrap();
        if let Some(found) = found.into_iter().find_map(&mut wanted) {
            return found;
        }
        pause(Duration::from_millis(50)).await;
    }
    panic!("the browser gives no answer");
}

/// The database of a browser.
struct Shelf {
    studio: Studio,
    events: RwSignal<Vec<SceneEvent>>,
}

impl Shelf {
    /// The database `name` of the application of `module`, which holds `limit`
    /// bytes.
    fn new(module: &str, name: &str, limit: usize) -> Self {
        let events = RwSignal::new(Vec::new());
        Self { studio: Studio::with_store(module, events, name, limit), events }
    }

    /// Keeps a scene of `bytes` bytes for `digest`.
    async fn keep(&mut self, digest: SceneDigest, bytes: usize) -> Result<(), String> {
        self.studio.keep(digest, &scene(bytes));
        let stored = heard(self.events, |event| {
            match event {
                SceneEvent::Stored(stored, result) if stored == digest => Some(result),
                _ => None,
            }
        })
        .await;
        // The next one is later by the clock of the page.
        pause(Duration::from_millis(5)).await;
        stored.map_err(|error| error.to_string())
    }

    /// Returns whether it holds a scene for each of `digests`.
    async fn holds<const N: usize>(&mut self, digests: [SceneDigest; N]) -> [bool; N] {
        let mut held = [false; N];
        for (digest, held) in digests.into_iter().zip(&mut held) {
            self.studio.look(digest);
            *held = heard(self.events, |event| {
                match event {
                    SceneEvent::Looked(looked, text) if looked == digest => Some(text.is_some()),
                    _ => None,
                }
            })
            .await;
            pause(Duration::from_millis(5)).await;
        }
        held
    }
}

/// The digest of 32 times `byte`.
fn digest(byte: u8) -> SceneDigest {
    serde_json::from_value(vec![byte; 32].into()).unwrap()
}

/// A scene whose text has `bytes` bytes.
fn scene(bytes: usize) -> SceneText {
    serde_json::from_value("x".repeat(bytes).into()).unwrap()
}

/// Opens a step that shows the scene of `job` and returns what becomes of it,
/// once the browser has kept it if it was composed.
async fn shows(
    desk: &mut SceneDesk<Studio>,
    events: RwSignal<Vec<SceneEvent>>,
    job: &Job,
) -> Making {
    let digest = job.digest(&module());
    desk.opened(digest, job);
    heard(events, |event| {
        let ends = matches!(
            event,
            SceneEvent::Stored(..)
                | SceneEvent::Looked(_, Some(_))
                | SceneEvent::Composed(_, Err(_))
        );
        desk.heard(event);
        ends.then_some(())
    })
    .await;
    desk.making(digest)
}

/// The real worker composes what the page itself would, and the page answers
/// meanwhile. The next page finds the scene without a worker. An idle worker
/// ends.
#[wasm_bindgen_test]
async fn a_scene_is_composed_once_while_the_page_answers() {
    let _owner = page();
    let job = cut("Oxeye daisy");
    let studio = |idle| {
        let events = RwSignal::new(Vec::new());
        let studio = Studio::with_store(&module(), events, "composed", ROOM).lasting(HOUR, idle);
        (SceneDesk::new(studio), events)
    };
    let (mut desk, events) = studio(Duration::from_millis(300));
    let longest = RwSignal::new(0.0_f64);
    let last = RwSignal::new(js_sys::Date::now());
    let beats = set_interval_with_handle(
        move || {
            let now = js_sys::Date::now();
            longest.update(|longest| *longest = longest.max(now - last.get_untracked()));
            last.set(now);
        },
        Duration::from_millis(20),
    )
    .unwrap();
    let made = shows(&mut desk, events, &job).await;
    beats.clear();
    assert!(longest.get_untracked() < 300.0, "the page stands for {longest:?} ms");
    assert!(made == Making::Made(job.compose().unwrap()), "{made:?}");
    for _ in 0..100 {
        if !desk.device().is_loaded() {
            break;
        }
        pause(Duration::from_millis(50)).await;
    }
    assert!(!desk.device().is_loaded(), "the idle worker stays");

    let (mut again, events) = studio(HOUR);
    assert_eq!(shows(&mut again, events, &job).await, made);
    assert!(!again.device().is_loaded(), "a kept scene is composed");

    // One worker refuses a scene and composes the next.
    let refused = shows(&mut again, events, &cut("Plant without a drawing")).await;
    assert!(matches!(&refused, Making::Failed(JobError::Refused(_))), "{refused:?}");
    assert!(again.device().is_loaded());
    again.forget();
    assert!(matches!(shows(&mut again, events, &job).await, Making::Made(_)));
    again.forget();
    assert!(!is_worker());
}

/// A worker whose module is missing or that takes too long fails its scene.
#[wasm_bindgen_test]
async fn a_worker_that_gives_nothing_fails_its_scene() {
    let _owner = page();
    let cases = [
        ("http://localhost:1/none.js".to_owned(), HOUR),
        (module(), Duration::from_millis(1)),
        ("none".to_owned(), HOUR),
    ];
    for (index, (module, within)) in cases.into_iter().enumerate() {
        let events = RwSignal::new(Vec::new());
        let studio = Studio::with_store(&module, events, "failing", ROOM).lasting(within, HOUR);
        let mut desk = SceneDesk::new(studio);
        let (job, digest) = (cut("Oxeye daisy"), digest(1));
        desk.opened(digest, &job);
        desk.heard(SceneEvent::Looked(digest, None));
        if desk.making(digest) == Making::Pending {
            heard(events, |event| {
                let ends = matches!(event, SceneEvent::Composed(..));
                desk.heard(event);
                ends.then_some(())
            })
            .await;
        }
        match desk.making(digest) {
            Making::Failed(JobError::Expired) => assert_eq!(index, 1),
            Making::Failed(JobError::Broke(_)) => assert_eq!(index, 0),
            Making::Failed(JobError::Start(_)) => assert_eq!(index, 2),
            other => panic!("{index} gives {other:?}"),
        }
        assert!(!desk.device().is_loaded());
    }
}

/// An answer to another order is refused, and a logout ends the worker that
/// composes.
#[wasm_bindgen_test]
async fn an_answer_to_another_order_is_refused() {
    let _owner = page();
    let zeros = serde_json::to_string(&[0; 32]).unwrap();
    let other = format!(r#"{{"digest":{zeros},"scene":{{"Ok":"other"}}}}"#);
    let module = format!(
        "data:text/javascript,export default async () => {{}};
         export const aps_scene_answer = () => '{other}';"
    );
    let events = RwSignal::new(Vec::new());
    let mut desk = SceneDesk::new(Studio::with_store(&module, events, "another", ROOM));
    let (job, digest) = (cut("Oxeye daisy"), digest(1));
    for _ in 0..2 {
        desk.forget();
        assert!(!desk.device().is_loaded());
        desk.opened(digest, &job);
        desk.heard(SceneEvent::Looked(digest, None));
        assert!(desk.device().is_loaded());
    }
    let refused = heard(events, |event| {
        match event {
            SceneEvent::Composed(_, scene) => Some(scene.unwrap_err()),
            _ => None,
        }
    })
    .await;
    assert_eq!(refused.to_string(), "the worker answers another order");
}

/// A database that a later release wrote gives nothing and keeps nothing, and
/// one that does not answer gives nothing in time.
#[wasm_bindgen_test]
async fn a_database_that_cannot_be_used_finds_nothing() {
    let _owner = page();
    let later = js_sys::eval(
        "new Promise((resolve, reject) => {
            const request = indexedDB.open('later', 2);
            request.onerror = reject;
            request.onsuccess = () => { request.result.close(); resolve(); };
        })",
    );
    JsFuture::from(js_sys::Promise::from(later.unwrap())).await.unwrap();
    let mut shelf = Shelf::new("first", "later", 100);
    let refused = shelf.keep(digest(1), 40).await.unwrap_err();
    assert!(refused.contains("VersionError"), "{refused}");
    shelf.studio.clear();
    assert_eq!(shelf.holds([digest(1)]).await, [false]);

    js_sys::eval(
        "IDBFactory.prototype.real = IDBFactory.prototype.open;
         IDBFactory.prototype.open = () => new EventTarget();",
    )
    .unwrap();
    let mut silent = Shelf::new("first", "silent", 100);
    // It opens once the page has nothing else to do.
    pause(Duration::from_millis(50)).await;
    js_sys::eval("IDBFactory.prototype.open = IDBFactory.prototype.real;").unwrap();
    assert_eq!(silent.holds([digest(1)]).await, [false]);
}

/// The scenes shown longest ago make room for a new one. Another release finds
/// none of them, and neither does a page after a logout.
#[wasm_bindgen_test]
async fn the_database_keeps_what_was_shown_last() {
    let _owner = page();
    let [one, two, three] = [1, 2, 3].map(digest);
    let mut shelf = Shelf::new("first", "shelf", 100);
    shelf.keep(one, 40).await.unwrap();
    shelf.keep(two, 40).await.unwrap();
    assert_eq!(shelf.holds([two, one]).await, [true, true]);
    shelf.keep(three, 40).await.unwrap();
    assert_eq!(shelf.holds([one, two, three]).await, [true, false, true]);

    let mut same = Shelf::new("first", "shelf", 100);
    assert_eq!(same.holds([one, three]).await, [true, true]);
    let mut release = Shelf::new("second", "shelf", 100);
    assert_eq!(release.holds([one, three]).await, [false, false]);
    release.keep(one, 40).await.unwrap();
    release.studio.clear();
    assert_eq!(release.holds([one]).await, [false]);
}

/// A browser that is out of room gets a second chance once older scenes are
/// gone. One that refuses for good says so.
#[wasm_bindgen_test]
async fn a_full_browser_makes_room_once() {
    let _owner = page();
    let [one, two, three] = [1, 2, 3].map(digest);
    let refusing = |times: u32| {
        js_sys::eval(&format!(
            "{{ const prototype = IDBObjectStore.prototype;
                prototype.real ??= prototype.put;
                let left = {times};
                prototype.put = function (...given) {{
                    if (left-- > 0) throw new DOMException('full', 'QuotaExceededError');
                    return this.real(...given);
                }}; }}"
        ))
        .unwrap();
    };
    let mut shelf = Shelf::new("first", "full", 1000);
    shelf.keep(one, 40).await.unwrap();
    shelf.keep(two, 40).await.unwrap();
    refusing(1);
    shelf.keep(three, 20).await.unwrap();
    assert_eq!(shelf.holds([one, two, three]).await, [false, false, true]);
    refusing(2);
    let refused = shelf.keep(one, 20).await.unwrap_err();
    assert!(refused.contains("full"), "{refused}");
    // A look that cannot note the time finds nothing, and the page goes on.
    refusing(1);
    assert_eq!(shelf.holds([three]).await, [false]);
    refusing(0);
}

/// The scenes an application shares between its steps are those of its browser.
#[wasm_bindgen_test]
async fn an_application_starts_with_its_module() {
    let owner = page();
    let Job::Stage { rows, scene } = cut("Oxeye daisy") else { panic!("The cut is in the lab.") };
    let scenes = Scenes::new(&module());
    let shown = scenes.stage(Signal::stored(Ok(rows)), Signal::stored(scene));
    for _ in 0..1200 {
        if shown.get_untracked().is_ok() {
            break;
        }
        pause(Duration::from_millis(50)).await;
    }
    let text = shown.get_untracked().unwrap();
    assert!(text.with_prefix("mine-").contains("mine-"));
    scenes.forget();
    owner.cleanup();
}
