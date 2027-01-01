//! The drawings of a scene, read from a replica that holds those of the
//! collection.

use std::{collections::BTreeMap, fs, path::Path};

use aps::drawings;
use aps_animations::{
    models::ModelError,
    scenes::{Poses, blade_clean},
};
use aps_test_utils::{Replica, Tenant};
use aps_ui_components::{
    drawings::{DrawingsError, SceneError, compose, load},
    keys::AssetModelKey,
};
use diesel::{Connection, ExpressionMethods, QueryDsl, RunQueryDsl, SqliteConnection, delete};
use rosetta_uuid::Uuid;
use svgoat::Fill;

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

/// The collection stored as rows gives each of its three samples the digest
/// under which the files have their poses.
#[test]
fn the_collection_in_a_replica_has_the_digests_of_its_files() {
    let digests: BTreeMap<String, [u8; 32]> =
        toml::from_str(&text("digests.toml")).expect("The digests parse.");
    let mut store = Store::new();
    let mut numbers: BTreeMap<String, Uuid> = BTreeMap::new();
    for sample in ["plant", "insect", "soil"] {
        let mut fills: BTreeMap<String, Fill> =
            toml::from_str(&text("cast.toml")).expect("The fills parse.");
        if sample != "plant" {
            let own = text(&format!("samples/{sample}.toml"));
            fills.retain(|key, _| key != "sample" && key != "wrap");
            fills.extend(toml::from_str::<BTreeMap<_, _>>(&own).expect("The fills parse."));
        }
        let mut models = Vec::new();
        for (key, fill) in &fills {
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
            models.push((key.as_str(), model));
        }
        let (registry, cast) =
            load(store.replica.connection(), &models).expect("The replica draws every model.");
        assert_eq!(
            Poses::inputs(&registry, &cast).expect("The rows fill the lab."),
            digests[sample],
            "{sample} has another digest"
        );
    }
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

    let scene = compose(store.replica.connection(), &models, blade_clean);
    assert!(scene.is_ok(), "{:?}", scene.err());

    let undrawn = [models[0], ("wipe", bare), models[2]];
    let refused = compose(store.replica.connection(), &undrawn, blade_clean).err();
    assert!(matches!(refused, Some(SceneError::Build(_))), "{refused:?}");

    store
        .replica
        .deliver(|connection| {
            delete(drawings::table.filter(drawings::id.eq(numbers[1]))).execute(connection)
        })
        .expect("The drawing is taken away.");
    let refused = compose(store.replica.connection(), &models, blade_clean).err();
    assert!(
        matches!(&refused, Some(SceneError::Drawings(DrawingsError::Absent { key, .. })) if key == "wipe"),
        "{refused:?}"
    );
}
