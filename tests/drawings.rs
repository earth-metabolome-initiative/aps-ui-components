//! The drawings of a scene, read from a replica that holds those of the
//! collection.

use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

use aps::drawings;
use aps_animations::{
    displays::Displays,
    models::ModelError,
    scenes::{
        Carried, Cell, Content, Holder, Lab, LabScene, Polarity, Poses, Seat, Solvents, Stage,
        StageScene, VialBox,
    },
    theme,
};
use aps_test_utils::{Replica, Tenant};
use aps_ui_components::{
    drawings::{DrawingsError, Rows, load},
    keys::AssetModelKey,
    scenes::Job,
    worker::JobError,
};
use diesel::{Connection, ExpressionMethods, QueryDsl, RunQueryDsl, SqliteConnection, delete};
use rosetta_uuid::Uuid;
use svgoat::{Fill, RenderCtx, Scene};

#[expect(dead_code, reason = "other test targets use the rest of the bench")]
mod bench;
use bench::drawn::{insert_drawing, insert_model};

/// Returns the text of `file` in the collection project.
fn text(file: &str) -> String {
    let collection = Path::new(env!("CARGO_MANIFEST_DIR")).join("plans/animations/collection");
    fs::read_to_string(collection.join(file)).expect("The collection has the file.")
}

/// A replica acting as the user of a tenant.
struct Store {
    replica: Replica,
    tenant: Tenant,
}

impl Store {
    /// A replica without drawings.
    fn new() -> Self {
        let mut replica = Replica::new();
        let tenant =
            replica.deliver(|connection| Ok(Tenant::insert(connection))).expect("The tenant.");
        replica.act_as(Some(tenant.user()));
        Self { replica, tenant }
    }

    /// Inserts the drawing `file` of the collection and returns its number.
    fn drawing(&mut self, file: &str) -> Uuid {
        let tenant = self.tenant;
        let svg = text(&format!("assets/{file}.svg"));
        self.replica
            .write(|connection| Ok(insert_drawing(connection, &tenant, file, &svg)))
            .expect("The drawing is stored.")
    }

    /// Inserts a model below `parent`, shown by the part `part` of `views`,
    /// each the name of a view and a drawing.
    fn model(
        &mut self,
        name: &str,
        parent: Option<AssetModelKey>,
        part: Option<&str>,
        views: &[(&str, Uuid)],
    ) -> AssetModelKey {
        let tenant = self.tenant;
        self.replica
            .write(|connection| insert_model(connection, &tenant, name, parent, part, views))
            .expect("The model is stored.")
    }
}

/// Stores what the collection shows with the sample `sample` and returns the
/// model of each key. `numbers` are those of the drawings stored so far.
fn collection(
    store: &mut Store,
    numbers: &mut BTreeMap<String, Uuid>,
    sample: &str,
) -> Vec<(String, AssetModelKey)> {
    let mut fills: BTreeMap<String, Fill> =
        toml::from_str(&text("cast.toml")).expect("The fills parse.");
    if sample != "plant" {
        let own = text(&format!("samples/{sample}.toml"));
        fills.retain(|key, _| key != "sample" && key != "wrap");
        fills.extend(toml::from_str::<BTreeMap<_, _>>(&own).expect("The fills parse."));
    }
    let mut models = Vec::new();
    for (key, fill) in fills {
        let part = fill.drawing.split_once('/').map(|(_, part)| part);
        let front = core::iter::once(("front", &fill.drawing));
        let others = fill.views.iter().map(|(view, drawing)| (view.as_str(), drawing));
        let mut views = Vec::new();
        for (view, drawing) in front.chain(others) {
            let whole = drawing.split('/').next().expect("A split has a first piece.");
            if !numbers.contains_key(whole) {
                numbers.insert(whole.to_owned(), store.drawing(whole));
            }
            views.push((view, numbers[whole]));
        }
        let model = store.model(&format!("{key} of {sample}"), None, part, &views);
        models.push((key, model));
    }
    models
}

/// Returns `models` by the names of their keys.
fn named(models: &[(String, AssetModelKey)]) -> Vec<(&str, AssetModelKey)> {
    models.iter().map(|(key, model)| (key.as_str(), *model)).collect()
}

/// The collection stored as rows gives each of its three samples the digest
/// under which the files have their poses.
#[test]
fn the_collection_in_a_replica_has_the_digests_of_its_files() {
    let digests: BTreeMap<String, [u8; 32]> =
        toml::from_str(&text("digests.toml")).expect("The digests parse.");
    let mut store = Store::new();
    let mut numbers = BTreeMap::new();
    for sample in ["plant", "insect", "soil"] {
        let models = collection(&mut store, &mut numbers, sample);
        let (registry, cast) = load(store.replica.connection(), &named(&models))
            .expect("The replica draws every model.");
        assert_eq!(
            Poses::inputs(&registry, &cast).expect("The rows fill the lab."),
            digests[sample],
            "{sample} has another digest"
        );
    }
}

/// Every scene composed from drawings alone.
fn stage_scenes() -> Vec<StageScene> {
    let (displays, solvents) = (Displays::default(), Solvents::STOCKED);
    let held = Holder::default().with(Seat::FIRST, Content::Sample);
    let cell = Cell::new(3, 3).expect("The box has the cell.");
    let started = |polarity| {
        let held = held.clone();
        StageScene::SequenceStart { polarity, held, solvents, injected: Seat::FIRST }
    };
    vec![
        StageScene::BarkCutGouge,
        StageScene::BeadsSonicate,
        StageScene::BladeClean,
        StageScene::BoxFreeze(displays),
        StageScene::BoxPreserve,
        StageScene::BoxRetrieve(displays),
        StageScene::DetailPhotoFlower,
        StageScene::DetailPhotoHerbivory,
        StageScene::DetailPhotoLeaf,
        StageScene::DetailPhotoRefuge,
        StageScene::EcosystemPhoto,
        StageScene::FlowerCutScalpel,
        StageScene::FruitCutScalpel,
        StageScene::FruitCutScissors,
        StageScene::HolderDock { held: held.clone(), solvents },
        StageScene::InsectCatch,
        StageScene::LabelPhoto,
        StageScene::LabelledSamplePhoto,
        StageScene::LeafCutScalpel,
        StageScene::LeafCutScissors,
        StageScene::LeafWrap,
        StageScene::PacketWeigh,
        StageScene::RootCutScalpel,
        StageScene::RootCutScissors,
        StageScene::SamplePhoto,
        StageScene::SampleVideo,
        started(Polarity::Positive),
        started(Polarity::Negative),
        StageScene::SiteVideo,
        StageScene::SplatRecording,
        StageScene::SystemScan(solvents),
        StageScene::TubeDried(displays),
        StageScene::TubeDry(displays),
        StageScene::TubeRetrieve,
        StageScene::TubeScan,
        StageScene::VialBoxFreeze(displays),
        StageScene::VialBoxRetrieve(displays),
        StageScene::VialPlace {
            boxed: VialBox::default().with(cell, Content::Sample),
            held,
            vial: Carried { from: Cell::FIRST, to: Seat::FIRST, content: Content::Blank },
        },
    ]
}

/// The scenes of the lab besides [`LabScene::PLAYED`], which `tests/lab.rs`
/// compares.
const LAB_SCENES: [LabScene; 9] = [
    LabScene::BallsDrop,
    LabScene::BeadsWash,
    LabScene::ExtractStore,
    LabScene::ExtractTake,
    LabScene::ExtractWeigh,
    LabScene::FractionWeigh,
    LabScene::InsectPlace,
    LabScene::PacketReturn,
    LabScene::VialClamp,
];

/// Checks that `job`, sent as text, gives the scene composed in place, under
/// the prefix of its player. The scene bears the name of its entry in the list,
/// which is returned when both refuse it.
fn refused(job: &Job) -> Option<String> {
    let sent = serde_json::to_string(job).expect("The job is written.");
    let sent: Job = serde_json::from_str(&sent).expect("The job is read.");
    assert_eq!(sent.digest("here"), job.digest("here"));
    let (Job::Stage { rows, .. } | Job::Lab { rows, .. }) = job;
    let (registry, cast) = rows.cast().expect("The rows draw every model.");
    let stage = Stage { registry: &registry, theme: theme(), cast: &cast };
    let (entry, built) = match job {
        Job::Stage { scene, .. } => (format!("{scene:?}"), scene.compose(stage)),
        Job::Lab { scene, poses, .. } => {
            (format!("{scene:?}"), scene.compose(Lab { stage, poses }))
        }
    };
    let there = sent.compose();
    let entry: String = entry.chars().take_while(|letter| letter.is_alphanumeric()).collect();
    let here = match built {
        Ok(built) => built.output,
        Err(error) => {
            assert_eq!(there.err(), Some(JobError::Refused(error.to_string())));
            return Some(entry);
        }
    };
    let name = here.id().split('-').flat_map(|word| {
        let mut letters = word.chars();
        letters.next().map(|first| first.to_ascii_uppercase()).into_iter().chain(letters)
    });
    let name: String = name.collect();
    assert!(name.starts_with(&entry), "{entry} composes {name}");
    let options =
        RenderCtx { captions: false, prefix: "player-".to_owned(), ..RenderCtx::default() };
    let there = there.expect("The worker composes the scene.");
    assert!(
        there.with_prefix("player-") == here.render(&options).as_str(),
        "{entry} changes on its way"
    );
    None
}

/// Every scene of the collection is the same when a worker composes it. Those
/// that draw a part of an asset anew name the drawing they are true of, which
/// no drawing of the database is, so both refuse them.
#[test]
fn every_scene_survives_the_way_through_a_worker() {
    let mut store = Store::new();
    let mut numbers = BTreeMap::new();
    let [plant, insect] =
        ["plant", "insect"].map(|sample| collection(&mut store, &mut numbers, sample));
    let drawing = store.drawing("tree");
    let tree = store.model("tree", None, None, &[("front", drawing)]);
    let mut wood = plant.clone();
    for (key, model) in &mut wood {
        if key == "source" {
            *model = tree;
        }
    }
    let mut read = |models: &[(String, AssetModelKey)]| {
        let rows = Rows::read(store.replica.connection(), &named(models));
        Arc::new(rows.expect("The rows."))
    };
    let [plant, insect, wood] = [&plant, &insect, &wood].map(|models| read(models));
    let [leaf, whole] = ["plant", "insect"].map(|sample| {
        let poses = toml::from_str::<Poses>(&text(&format!("poses/{sample}.toml")));
        Arc::new(poses.expect("The poses parse."))
    });
    let staged = stage_scenes().into_iter().map(|scene| {
        let rows = match scene {
            StageScene::BarkCutGouge => &wood,
            StageScene::InsectCatch => &insect,
            _ => &plant,
        };
        Job::Stage { scene, rows: Arc::clone(rows) }
    });
    let played = LAB_SCENES.into_iter().map(|scene| {
        let (rows, poses) =
            if scene == LabScene::InsectPlace { (&insect, &whole) } else { (&plant, &leaf) };
        Job::Lab { scene, rows: Arc::clone(rows), poses: Arc::clone(poses) }
    });
    let jobs: Vec<Job> = staged.chain(played).collect();
    let next = AtomicUsize::new(0);
    let worker = || {
        core::iter::from_fn(|| jobs.get(next.fetch_add(1, Ordering::Relaxed)))
            .filter_map(refused)
            .collect::<Vec<_>>()
    };
    let mut none: Vec<String> = thread::scope(|scope| {
        let workers: Vec<_> = (0..8).map(|_| scope.spawn(worker)).collect();
        workers.into_iter().flat_map(|worker| worker.join().expect("A worker ends.")).collect()
    });
    none.sort_unstable();
    assert_eq!(
        none,
        [
            "DetailPhotoFlower",
            "DetailPhotoHerbivory",
            "DetailPhotoLeaf",
            "DetailPhotoRefuge",
            "SampleVideo",
            "SiteVideo",
            "SplatRecording",
            "VialBoxFreeze",
            "VialBoxRetrieve",
        ]
    );
}

/// A place or a share that no record can state is refused on its way.
#[test]
fn a_record_that_cannot_be_is_refused() {
    assert!(serde_json::from_str::<Seat>("[8, 5]").is_ok());
    assert!(serde_json::from_str::<Seat>("[9, 0]").is_err());
    assert!(serde_json::from_str::<Solvents>("[0.0, 1.0, 0.5, 0.5]").is_ok());
    assert!(serde_json::from_str::<Solvents>("[0.0, 1.1, 0.5, 0.5]").is_err());
}

/// A model without drawings shows those of its nearest ancestor, one with its
/// own takes none from an ancestor, and one without any leaves its key open. A
/// model fills each key it stands beside.
#[test]
fn a_model_shows_the_drawings_of_its_nearest_drawn_ancestor() {
    let mut store = Store::new();
    let (insect, vial, top) =
        (store.drawing("insect"), store.drawing("aliquot-vial"), store.drawing("vial-top"));
    let root = store.model("container", None, None, &[("front", vial), ("above", top)]);
    let plain = store.model("vial", Some(root), None, &[]);
    let own = store.model("insect", Some(plain), None, &[("front", insect)]);
    let bare = store.model("bare", None, None, &[]);

    let models =
        [("vial", plain), ("root", root), ("sample", own), ("second", own), ("open", bare)];
    let (_, cast) = load(store.replica.connection(), &models).expect("Every drawing is there.");
    let fill = cast.get("vial").expect("The vial is filled.");
    assert!(fill.views.contains_key("above"));
    assert_eq!(cast.get("root"), Some(fill));
    let sample = cast.get("sample").expect("The sample is filled.");
    assert_ne!(sample.drawing, fill.drawing);
    assert!(sample.views.is_empty(), "a view comes from the ancestor");
    assert_eq!(cast.get("second"), Some(sample));
    assert_eq!(cast.get("open"), None);
}

/// A view whose drawing has not reached the device is refused by its key and
/// its name.
#[test]
fn a_drawing_the_device_lacks_is_refused() {
    let mut store = Store::new();
    let (vial, top) = (store.drawing("aliquot-vial"), store.drawing("vial-top"));
    let model = store.model("vial", None, None, &[("front", vial), ("above", top)]);
    store
        .replica
        .deliver(|connection| {
            delete(drawings::table.filter(drawings::id.eq(top))).execute(connection)
        })
        .expect("The drawing is taken away.");
    let refused = load(store.replica.connection(), &[("vial", model)]).err();
    assert!(
        matches!(&refused, Some(DrawingsError::Absent { key, view }) if key == "vial" && view == "above"),
        "{refused:?}"
    );
}

/// A model without a view from the front is refused by its key, and a database
/// without the tables by its own error.
#[test]
fn what_cannot_be_shown_gives_its_reason() {
    let mut store = Store::new();
    let top = store.drawing("vial-top");
    let models = [("vial", store.model("vial", None, None, &[("above", top)]))];
    let refused = load(store.replica.connection(), &models).err();
    assert!(
        matches!(&refused, Some(DrawingsError::Model(ModelError::NoFront(key))) if key == "vial"),
        "{refused:?}"
    );

    let mut empty = SqliteConnection::establish(":memory:").expect("An empty database.");
    let refused = load(&mut empty, &models).err();
    assert!(matches!(refused, Some(DrawingsError::Query(_))), "{refused:?}");
}

/// A scene is composed from the drawings of its models. One with a model that
/// has none is refused, and so is one whose drawing the device lacks.
#[test]
fn a_scene_needs_a_drawing_of_each_model() {
    let mut store = Store::new();
    let keys = ["scalpel", "wipe", "wash-bottle"];
    let numbers = keys.map(|key| store.drawing(key));
    let mut models = Vec::new();
    for (key, number) in keys.into_iter().zip(numbers) {
        models.push((key, store.model(key, None, None, &[("front", number)])));
    }
    let bare = store.model("bare", None, None, &[]);

    let compose = |store: &mut Store, models: &[_]| {
        let rows = Rows::read(store.replica.connection(), models).expect("The rows.");
        Job::Stage { scene: StageScene::BladeClean, rows: Arc::new(rows) }.compose()
    };
    assert!(compose(&mut store, &models).is_ok());

    let undrawn = [models[0], ("wipe", bare), models[2]];
    let refused = compose(&mut store, &undrawn).err();
    assert!(matches!(refused, Some(JobError::Refused(_))), "{refused:?}");

    store
        .replica
        .deliver(|connection| {
            delete(drawings::table.filter(drawings::id.eq(numbers[1]))).execute(connection)
        })
        .expect("The drawing is taken away.");
    let refused = compose(&mut store, &models).err();
    assert!(
        matches!(&refused, Some(JobError::Refused(why)) if why.contains("`wipe`")),
        "{refused:?}"
    );
}
