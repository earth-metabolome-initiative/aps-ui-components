//! The scenes of the lab in a browser, over the demo's snapshot, with a worker
//! that answers on command and with the real one. `wasm-bindgen-test` runs it
//! in a browser.
#![cfg(target_arch = "wasm32")]

use std::{cell::RefCell, rc::Rc, sync::Arc, time::Duration};

use aps::{asset_models, drawings};
use aps_animations::scenes::{LabScene, Part, Poses};
use aps_ui_components::{
    drawings::{Rows, SceneError},
    keys::{AssetModelKey, OrganizationKey},
    lab::{
        Answers, Browser, Computed, Desk, Device, Digest, LabDrawings, LabModels, PoseRequest,
        Resting, aps_lab_poses_answer,
    },
    scenes::{Job, SceneDevice, SceneDigest, SceneEvent, SceneText, Scenes, Shown, StoreError},
    worker::JobError,
};
use diesel::{
    Connection, ExpressionMethods, QueryDsl, RunQueryDsl, SqliteConnection,
    connection::SimpleConnection,
};
use leptos::{mount::mount_to_body, prelude::*, task::tick, web_sys::Storage};
use rosetta_uuid::Uuid;
use wasm_bindgen::{JsCast, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

/// The database `cargo xtask demo-snapshot` writes.
const SNAPSHOT: &[u8] = include_bytes!("../examples/runner-demo/snapshot.sqlite");

/// The poses of the leaf and of the insect in the collection.
const PLANT: &str = include_str!("../plans/animations/collection/poses/plant.toml");

/// The longest the real worker is waited for, in tenths of a second.
const TENTHS: usize = 600;

/// The record of the organization for the poses `text` of the collection.
fn record(text: &str) -> String {
    serde_json::to_string(&toml::from_str::<Poses>(text).unwrap()).unwrap()
}

/// Returns the snapshot, the organization of its drawings and the models of the
/// lab with the sample `sample` and the vial `vial`, and the balance beside its
/// key.
fn lab(
    sample: &str,
    vial: &str,
) -> (SqliteConnection, OrganizationKey, LabModels, (&'static str, AssetModelKey)) {
    let mut connection = SqliteConnection::establish(":memory:").unwrap();
    connection.deserialize_readonly_database_from_buffer(SNAPSHOT).unwrap();
    let (namespace_id, id): (Uuid, Uuid) = drawings::table
        .select((drawings::organization_namespace_id, drawings::organization_id))
        .first(&mut connection)
        .unwrap();
    let mut model = |name: &str| {
        let (namespace_id, id): (Uuid, Uuid) = asset_models::table
            .filter(asset_models::name.eq(name))
            .select((asset_models::namespace_id, asset_models::id))
            .first(&mut connection)
            .unwrap();
        AssetModelKey { namespace_id, id }
    };
    let models = LabModels {
        balls: model("Steel balls"),
        centrifuge: model("Centrifuge"),
        dispenser: model("Ethanol dispenser"),
        mill: model("Ball mill"),
        rack: model("Pan rack"),
        sample: model(sample),
        solvent: model("Ethanol"),
        vial: model(vial),
    };
    let balance = ("balance", model("Balance"));
    (connection, OrganizationKey { namespace_id, id }, models, balance)
}

/// Reads what a scene with the sample `sample` needs, with `stored` as the
/// record of the organization.
fn read(
    sample: &str,
    vial: &str,
    stored: Option<&str>,
) -> Result<Arc<LabDrawings>, Arc<SceneError>> {
    let (mut connection, organization, models, balance) = lab(sample, vial);
    let read = LabDrawings::read(&mut connection, organization, models, &[balance]);
    let Some(record) = stored else { return read.map(Arc::new).map_err(Arc::new) };
    // The snapshot is read only, so the record lies in a table in front of its
    // own.
    let digest = read.unwrap().digest();
    connection
        .batch_execute(&format!(
            "CREATE TEMP TABLE drawing_poses AS SELECT * FROM main.drawing_poses;
             INSERT INTO temp.drawing_poses
             SELECT organization_namespace_id, organization_id, x'{digest}', '{record}'
             FROM main.drawings LIMIT 1;"
        ))
        .unwrap();
    LabDrawings::read(&mut connection, organization, models, &[balance])
        .map(Arc::new)
        .map_err(Arc::new)
}

/// A device that computes nothing and notes what it is asked.
#[derive(Clone, Default)]
struct Still(Rc<RefCell<Asked>>);

/// What a device was asked.
#[derive(Default)]
struct Asked {
    /// The digests it is to compute.
    started: Vec<Digest>,
    /// How many computations it stopped.
    stopped: usize,
}

impl Device for Still {
    fn kept(&self, _: &str) -> Option<String> {
        None
    }

    fn keep(&mut self, _: &str, _: &str) -> Result<(), StoreError> {
        Ok(())
    }

    fn delete(&mut self, _: &str) {}

    fn start(&mut self, digest: Digest, _: &Rows) -> Result<(), JobError> {
        self.0.borrow_mut().started.push(digest);
        Ok(())
    }

    fn stop(&mut self) {
        self.0.borrow_mut().stopped += 1;
    }
}

/// A device that keeps nothing and notes what it is to compose.
#[derive(Clone)]
struct Easel {
    /// Where what it finds goes.
    events: RwSignal<Vec<SceneEvent>>,
    /// The scenes it is to compose.
    started: Rc<RefCell<Vec<SceneDigest>>>,
}

impl SceneDevice for Easel {
    fn look(&mut self, digest: SceneDigest) {
        let events = self.events;
        queue_microtask(move || {
            events.update(|heard| heard.push(SceneEvent::Looked(digest, None)));
        });
    }

    fn keep(&mut self, _: SceneDigest, _: &SceneText) {}

    fn clear(&mut self) {}

    fn start(&mut self, digest: SceneDigest, _: &Job) -> Result<(), JobError> {
        self.started.borrow_mut().push(digest);
        Ok(())
    }

    fn stop(&mut self) {}
}

/// Scenes on poses that `lab` computes, and what composes them.
fn scenes<P: Device + 'static>(lab: P, answers: Answers) -> (Scenes<P, Easel>, Easel) {
    let easel = Easel { events: RwSignal::new(Vec::new()), started: Rc::default() };
    (Scenes::with_devices("here", (lab, answers), (easel.clone(), easel.events)), easel)
}

/// A scene whose text is `text`.
fn scene(text: &str) -> SceneText {
    serde_json::from_value(text.into()).unwrap()
}

/// Returns the owner of what a page shows, once effects can run.
fn page() -> Owner {
    // Mounting anything sets up what runs the effects.
    mount_to_body(|| ());
    let owner = Owner::new();
    owner.set();
    owner
}

/// Lets the effects run, those that other effects set off included.
async fn settle() {
    for _ in 0..4 {
        tick().await;
    }
}

/// Whether `shown` waits for its poses.
fn waits(shown: Signal<Shown>) -> bool {
    matches!(shown.get_untracked(), Err(error) if matches!(*error, SceneError::Computing))
}

#[wasm_bindgen_test]
async fn a_scene_waits_for_the_first_of_the_device_and_the_organization() {
    let owner = page();
    let device = Still::default();
    let answers: Answers = RwSignal::new(Vec::new());
    let (scenes, easel) = scenes(device.clone(), answers);
    let requests = RwSignal::new(Vec::<PoseRequest>::new());
    let request = Callback::new(move |request| requests.update(|made| made.push(request)));
    let writes = RwSignal::new(false);
    let leaf = read("Leaf", "Grinding vial", None);
    let digest = leaf.as_ref().unwrap().digest();
    let lab = RwSignal::new(leaf);
    let played = RwSignal::new(LabScene::BallsDrop);
    let shown = scenes.lab(lab.into(), writes.into(), request, played.into());
    settle().await;
    assert!(waits(shown));
    assert_eq!(device.0.borrow().started, [digest]);
    assert!(requests.get_untracked().is_empty(), "a reader requests poses");
    writes.set(true);
    settle().await;
    assert_eq!(requests.get_untracked().len(), 1);

    let along: SceneDigest = serde_json::from_value(vec![7; 32].into()).unwrap();
    let mut early: Poses = toml::from_str(PLANT).unwrap();
    early.ground.heap.clear();
    let early = serde_json::to_string(&early).unwrap();
    let computed = Computed { part: Part::Dropped, record: early, scene: None };
    answers.update(|heard| heard.push((digest, Ok(computed))));
    settle().await;
    let pending = shown.get_untracked().unwrap_err();
    assert!(matches!(*pending, SceneError::Composing), "{pending}");
    let composing = easel.started.borrow()[0];
    easel.events.update(|heard| heard.push(SceneEvent::Composed(composing, Ok(scene("drop")))));
    settle().await;
    assert_eq!(shown.get_untracked().unwrap(), scene("drop"));
    // The rest is found while the scene plays, two parts at once.
    let rest = |part, scene| Ok(Computed { part, record: record(PLANT), scene });
    answers.update(|heard| {
        heard.push((digest, rest(Part::Ground, Some((along, scene("grind"))))));
        heard.push((digest, rest(Part::Packed, None)));
    });
    settle().await;
    assert_eq!(shown.get_untracked().unwrap(), scene("drop"));
    easel.events.update(|heard| heard.push(SceneEvent::Stored(composing, Ok(()))));
    settle().await;
    assert_eq!(shown.get_untracked().unwrap(), scene("drop"));
    // The record of the organization arrives while the scene plays.
    lab.set(read("Leaf", "Grinding vial", Some(&record(PLANT))));
    settle().await;
    assert_eq!(shown.get_untracked().unwrap(), scene("drop"));
    assert_eq!(easel.started.borrow().len(), 1, "the scene is composed anew");

    // The step shows another scene, which cannot be composed.
    played.set(LabScene::VialClamp);
    settle().await;
    let other = easel.started.borrow()[1];
    let why = JobError::Refused("torn".to_owned());
    easel.events.update(|heard| heard.push(SceneEvent::Composed(other, Err(why))));
    settle().await;
    let failed = shown.get_untracked().unwrap_err().to_string();
    assert_eq!(failed, "the scene cannot be composed, torn");

    // Another sample is drawn, for which the device finds nothing.
    let insect = read("Insect", "Grinding vial", None);
    let other = insect.as_ref().unwrap().digest();
    lab.set(insect);
    settle().await;
    assert!(waits(shown));
    assert_eq!(device.0.borrow().started, [digest, other]);
    answers.update(|heard| heard.push((other, Err(JobError::Refused("broken".to_owned())))));
    settle().await;
    assert_eq!(shown.get_untracked().unwrap_err().to_string(), failed_by("broken"));

    // A drawing is missing.
    lab.set(Err(Arc::new(SceneError::Poses(JobError::Refused("no drawing".to_owned())))));
    settle().await;
    assert_eq!(shown.get_untracked().unwrap_err().to_string(), failed_by("no drawing"));
    // The step closes, and with it the last one that needs anything.
    owner.cleanup();
}

/// The text of a scene whose poses fail by `why`.
fn failed_by(why: &str) -> String {
    format!("where the balls and the powder lie cannot be computed, {why}")
}

/// A scene that came along with the poses is shown without being composed, and
/// a logout makes it wait.
#[wasm_bindgen_test]
async fn a_scene_that_came_along_shows_until_the_logout() {
    let owner = page();
    let answers: Answers = RwSignal::new(Vec::new());
    let (scenes, easel) = scenes(Still::default(), answers);
    let leaf = read("Leaf", "Grinding vial", None);
    let digest = leaf.as_ref().unwrap().digest();
    let (mut connection, _, models, balance) = lab("Leaf", "Grinding vial");
    let filled: Vec<_> = models.keyed().into_iter().chain([balance]).collect();
    let job = Job::Lab {
        scene: LabScene::VialGrind,
        rows: Arc::new(Rows::read(&mut connection, &filled).unwrap()),
        poses: Arc::new(toml::from_str(PLANT).unwrap()),
    };
    let shown = scenes.lab(
        Signal::stored(leaf),
        Signal::stored(false),
        Callback::new(|_| ()),
        Signal::stored(LabScene::VialGrind),
    );
    settle().await;
    let along = Some((job.digest("here"), scene("grind")));
    let computed = Computed { part: Part::Ground, record: record(PLANT), scene: along };
    answers.update(|heard| heard.push((digest, Ok(computed))));
    settle().await;
    assert_eq!(shown.get_untracked().unwrap(), scene("grind"));
    assert!(easel.started.borrow().is_empty());
    scenes.clone().forget();
    settle().await;
    assert!(waits(shown));
    owner.cleanup();
}

/// Returns the storage of the page.
fn storage() -> Storage {
    window().local_storage().unwrap().unwrap()
}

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

/// Waits until `shown` is done waiting and returns it.
async fn done(shown: Signal<Shown>) -> Shown {
    for _ in 0..TENTHS {
        if !waits(shown) {
            return shown.get_untracked();
        }
        pause().await;
    }
    panic!("the worker gives no answer");
}

/// Lets a tenth of a second pass.
async fn pause() {
    let passed = js_sys::Promise::new(&mut |resolve, _| {
        set_timeout(move || drop(resolve.call0(&resolve)), Duration::from_millis(100));
    });
    JsFuture::from(passed).await.unwrap();
}

/// The worker gets the rows and says what the vial lacks, which is a ball here.
/// An application without its module gets a reason too, and so does one whose
/// worker takes too long.
#[wasm_bindgen_test]
async fn the_worker_answers_for_the_rows_it_gets() {
    let hour = Duration::from_hours(1);
    let cases = [
        (module(), "Steel balls", hour, "foot"),
        ("http://localhost:1/none.js".to_owned(), "Grinding vial", hour, ""),
        (module(), "Grinding vial", Duration::from_millis(1), "the time limit passed"),
    ];
    for (module, vial, within, why) in cases {
        let owner = page();
        let answers: Answers = RwSignal::new(Vec::new());
        let (scenes, _) = scenes(Browser::new(module, answers).within(within), answers);
        let requests = RwSignal::new(0);
        let shown = scenes.lab(
            Signal::stored(read("Leaf", vial, None)),
            Signal::stored(true),
            Callback::new(move |_| requests.update(|made| *made += 1)),
            Signal::stored(LabScene::BallsDrop),
        );
        settle().await;
        let failed = done(shown).await.unwrap_err().to_string();
        assert!(failed.starts_with(&failed_by("")) && failed.contains(why), "{failed}");
        assert_eq!(requests.get_untracked(), 1);
        assert_eq!(storage().length().unwrap(), 1, "the request is not noted");
        scenes.forget();
        assert_eq!(storage().length().unwrap(), 0);
        owner.cleanup();
    }
}

#[wasm_bindgen_test]
fn the_page_keeps_what_was_computed() {
    let _owner = page();
    let (mut connection, _, models, _) = lab("Leaf", "Grinding vial");
    let rows = Rows::read(&mut connection, &models.keyed()).unwrap();
    let digest = read("Leaf", "Grinding vial", None).unwrap().digest();
    let mut desk = Desk::new(Browser::new(module(), RwSignal::new(Vec::new())));
    desk.opened(digest);
    desk.read(digest, &rows, None);
    let computed = Computed { part: Part::Packed, record: record(PLANT), scene: None };
    desk.answered(digest, Ok(computed));
    let mut again = Desk::new(Browser::new(module(), RwSignal::new(Vec::new())));
    again.read(digest, &rows, None);
    assert!(matches!(again.resting(digest, Part::Packed), Resting::Known(_)));
    again.forget();
    assert_eq!(storage().length().unwrap(), 0);
}

/// A logout ends the computation that runs, and the next one starts afresh. An
/// answer to another job is refused.
#[wasm_bindgen_test]
async fn an_answer_to_another_job_is_refused() {
    let _owner = page();
    let (mut connection, _, models, _) = lab("Leaf", "Grinding vial");
    let rows = Rows::read(&mut connection, &models.keyed()).unwrap();
    let digest = read("Leaf", "Grinding vial", None).unwrap().digest();
    let zeros = serde_json::to_string(&[0; 32]).unwrap();
    let other = format!(r#"{{"digest":{zeros},"computed":{{"Err":"Expired"}}}}"#);
    let module = format!(
        "data:text/javascript,export default async () => {{}};
         export const aps_lab_poses_answer = () => '{other}';"
    );
    let answers: Answers = RwSignal::new(Vec::new());
    let mut desk = Desk::new(Browser::new(module, answers));
    for _ in 0..2 {
        desk.forget();
        desk.opened(digest);
        desk.read(digest, &rows, None);
    }
    let (answered, computed) = heard(answers, 1).await.remove(0);
    assert_eq!(answered, digest);
    assert_eq!(computed.unwrap_err().to_string(), "the worker answers another job");
}

/// Waits until `answers` holds `count` and returns them.
async fn heard(answers: Answers, count: usize) -> Vec<(Digest, Result<Computed, JobError>)> {
    for _ in 0..TENTHS {
        if answers.with_untracked(Vec::len) >= count {
            return answers.get_untracked();
        }
        pause().await;
    }
    panic!("the worker gives no answer");
}

/// The page hears each answer of the worker, those before the last included.
#[wasm_bindgen_test]
async fn a_worker_answers_part_by_part() {
    let _owner = page();
    let digest = read("Leaf", "Grinding vial", None).unwrap().digest();
    let text = serde_json::to_string(&digest).unwrap();
    let module = format!(
        "data:text/javascript,export default async () => {{}};
         const answer = computed => JSON.stringify({{digest: {text}, computed}});
         export const aps_lab_poses_answer = (job, before) => {{
             before(answer({{Ok: {{part: 'Dropped', record: '', scene: null}}}}));
             return answer({{Err: 'Expired'}});
         }};"
    );
    let answers: Answers = RwSignal::new(Vec::new());
    let (mut connection, _, models, _) = lab("Leaf", "Grinding vial");
    let rows = Rows::read(&mut connection, &models.keyed()).unwrap();
    let mut browser = Browser::new(module, answers);
    browser.start(digest, &rows).unwrap();
    let first = Computed { part: Part::Dropped, record: String::new(), scene: None };
    assert_eq!(heard(answers, 2).await, [(digest, Ok(first)), (digest, Err(JobError::Expired))]);
}

/// The computation tells the parts it finds before it fails, here for a ball
/// in the place of the mill.
#[wasm_bindgen_test]
fn a_computation_tells_the_parts_it_finds() {
    let _owner = page();
    let (mut connection, _, models, _) = lab("Leaf", "Grinding vial");
    let models = LabModels { mill: models.balls, ..models };
    let rows = Rows::read(&mut connection, &models.keyed()).unwrap();
    let digest = read("Leaf", "Grinding vial", None).unwrap().digest();
    let job = serde_json::json!({ "digest": digest, "module": "here", "rows": rows });
    let told = Rc::new(RefCell::new(Vec::new()));
    let heard = Rc::clone(&told);
    let before = Closure::<dyn FnMut(String)>::new(move |answer| heard.borrow_mut().push(answer));
    let last = aps_lab_poses_answer(&job.to_string(), before.as_ref().unchecked_ref()).unwrap();
    assert!(last.contains("Refused"), "{last}");
    let told = told.borrow();
    let [first] = told.as_slice() else { panic!("{} parts are told", told.len()) };
    assert!(first.contains(r#""part":"Dropped""#), "{first}");
}
