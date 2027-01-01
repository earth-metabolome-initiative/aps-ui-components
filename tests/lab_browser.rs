//! The scenes of the lab in a browser, over the demo's snapshot, with a worker
//! that answers on command and with the real one. `wasm-bindgen-test` runs it
//! in a browser.
#![cfg(target_arch = "wasm32")]

use std::{cell::RefCell, rc::Rc, sync::Arc, time::Duration};

use aps::{asset_models, drawings};
use aps_animations::scenes;
use aps_ui_components::{
    drawings::{Rows, SceneError},
    keys::{AssetModelKey, OrganizationKey},
    lab::{Browser, Desk, Device, Digest, LabDrawings, LabModels, LabPoses, PoseRequest},
};
use diesel::{
    Connection, ExpressionMethods, QueryDsl, RunQueryDsl, SqliteConnection,
    connection::SimpleConnection,
};
use leptos::{mount::mount_to_body, prelude::*, task::tick, web_sys::Storage};
use rosetta_uuid::Uuid;
use svgoat::StandardScene;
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
    serde_json::to_string(&toml::from_str::<scenes::Poses>(text).unwrap()).unwrap()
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

    fn keep(&mut self, _: &str, _: &str) -> Result<(), String> {
        Ok(())
    }

    fn delete(&mut self, _: &str) {}

    fn start(&mut self, digest: Digest, _: &Rows) -> Result<(), String> {
        self.0.borrow_mut().started.push(digest);
        Ok(())
    }

    fn stop(&mut self) {
        self.0.borrow_mut().stopped += 1;
    }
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

/// Whether `scene` waits for its poses.
fn waits(scene: Signal<Result<Arc<StandardScene>, Arc<SceneError>>>) -> bool {
    matches!(scene.get_untracked(), Err(error) if matches!(*error, SceneError::Computing))
}

#[wasm_bindgen_test]
async fn a_scene_waits_for_the_first_of_the_device_and_the_organization() {
    let owner = page();
    let device = Still::default();
    let answers = RwSignal::new(None);
    let poses = LabPoses::with_device(device.clone(), answers);
    let requests = RwSignal::new(Vec::<PoseRequest>::new());
    let request = Callback::new(move |request| requests.update(|made| made.push(request)));
    let writes = RwSignal::new(false);
    let leaf = read("Leaf", "Grinding vial", None);
    let digest = leaf.as_ref().unwrap().digest();
    let lab = RwSignal::new(leaf);
    let scene = poses.scene(lab.into(), writes.into(), request, scenes::balls_drop);
    settle().await;
    assert!(waits(scene));
    assert_eq!(device.0.borrow().started, [digest]);
    assert!(requests.get_untracked().is_empty(), "a reader requests poses");
    writes.set(true);
    settle().await;
    assert_eq!(requests.get_untracked().len(), 1);

    answers.set(Some((digest, Ok(record(PLANT)))));
    settle().await;
    let shown = scene.get_untracked().unwrap();
    // The record of the organization arrives while the scene plays.
    lab.set(read("Leaf", "Grinding vial", Some(&record(PLANT))));
    settle().await;
    assert!(Arc::ptr_eq(&shown, &scene.get_untracked().unwrap()), "the scene starts anew");

    // Another sample is drawn, for which the device finds nothing.
    let insect = read("Insect", "Grinding vial", None);
    let other = insect.as_ref().unwrap().digest();
    lab.set(insect);
    settle().await;
    assert!(waits(scene));
    assert_eq!(device.0.borrow().started, [digest, other]);
    answers.set(Some((other, Err("broken".to_owned()))));
    settle().await;
    let failed = scene.get_untracked().err().unwrap();
    assert!(matches!(&*failed, SceneError::Poses(why) if why == "broken"), "{failed}");

    // A drawing is missing.
    lab.set(Err(Arc::new(SceneError::Poses("no drawing".to_owned()))));
    settle().await;
    assert_eq!(scene.get_untracked().err().unwrap().to_string(), failed_by("no drawing"));
    // The step closes, and with it the last one that needs anything.
    owner.cleanup();
}

/// The text of a scene whose poses fail by `why`.
fn failed_by(why: &str) -> String {
    format!("where the balls and the powder lie cannot be computed, {why}")
}

#[wasm_bindgen_test]
async fn a_logout_makes_a_scene_wait() {
    let _owner = page();
    let poses = LabPoses::with_device(Still::default(), RwSignal::new(None));
    let leaf = read("Leaf", "Grinding vial", Some(&record(PLANT)));
    let scene = poses.scene(
        Signal::stored(leaf),
        Signal::stored(true),
        Callback::new(|_: PoseRequest| panic!("stored poses are requested")),
        scenes::balls_drop,
    );
    settle().await;
    assert!(scene.get_untracked().is_ok());
    poses.forget();
    settle().await;
    assert!(waits(scene));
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

/// Waits until `scene` is done waiting and returns it.
async fn done(
    scene: Signal<Result<Arc<StandardScene>, Arc<SceneError>>>,
) -> Result<Arc<StandardScene>, Arc<SceneError>> {
    for _ in 0..TENTHS {
        if !waits(scene) {
            return scene.get_untracked();
        }
        let pause = js_sys::Promise::new(&mut |resolve, _| {
            set_timeout(move || drop(resolve.call0(&resolve)), Duration::from_millis(100));
        });
        JsFuture::from(pause).await.unwrap();
    }
    panic!("the worker gives no answer");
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
        let answers = RwSignal::new(None);
        let poses = LabPoses::with_device(Browser::new(module, answers).within(within), answers);
        let requests = RwSignal::new(0);
        let scene = poses.scene(
            Signal::stored(read("Leaf", vial, None)),
            Signal::stored(true),
            Callback::new(move |_| requests.update(|made| *made += 1)),
            scenes::balls_drop,
        );
        settle().await;
        let failed = done(scene).await.err().unwrap().to_string();
        assert!(failed.starts_with(&failed_by("")) && failed.contains(why), "{failed}");
        assert_eq!(requests.get_untracked(), 1);
        assert_eq!(storage().length().unwrap(), 1, "the request is not noted");
        poses.forget();
        assert_eq!(storage().length().unwrap(), 0);
        owner.cleanup();
    }
    assert!(!Browser::is_worker());
}

#[wasm_bindgen_test]
fn the_page_keeps_what_was_computed() {
    let _owner = page();
    let (mut connection, _, models, _) = lab("Leaf", "Grinding vial");
    let rows = Rows::read(&mut connection, &models.keyed()).unwrap();
    let digest = read("Leaf", "Grinding vial", None).unwrap().digest();
    // The poses an application shares between its steps are those of a browser.
    LabPoses::new(module()).forget();
    let mut desk = Desk::new(Browser::new(module(), RwSignal::new(None)));
    desk.opened(digest);
    desk.read(digest, &rows, None);
    desk.answered(digest, Ok(record(PLANT)));
    let mut again = Desk::new(Browser::new(module(), RwSignal::new(None)));
    again.read(digest, &rows, None);
    assert!(matches!(again.resting(digest), aps_ui_components::lab::Resting::Known(_)));
    again.forget();
    assert_eq!(storage().length().unwrap(), 0);
}
