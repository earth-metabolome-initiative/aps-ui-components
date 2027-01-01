//! The drawings of a scene, read from a replica that holds those of the
//! collection.

use std::{collections::BTreeMap, fs, path::Path};

use aps::{TableKind, aps_drawing_views::*, aps_resources::*, asset_models};
use aps_animations::scenes::Poses;
use aps_test_utils::{Replica, Tenant};
use aps_ui_components::{
    drawings::{DrawingsError, load},
    keys::AssetModelKey,
};
use diesel::{
    ExpressionMethods, QueryDsl, QueryResult, RunQueryDsl, SqliteConnection, delete, insert_into,
    update,
};
use diesel_builders::{BuildableTable, GetModel, Insert};
use rosetta_uuid::Uuid;
use svgoat::Fill;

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
            .write(|connection| {
                let model = tenant.asset_model(name, parent, connection);
                let key = GetModel::<asset_models::table>::get_model_ref(&model).key();
                update(asset_models::table.filter(asset_models::id.eq(key.id)))
                    .set(asset_models::drawing_part.eq(part))
                    .execute(connection)?;
                for (view, drawing) in views {
                    show(connection, &tenant, key, view, *drawing)?;
                }
                Ok(key)
            })
            .expect("The model is stored.")
    }
}

/// Inserts a drawing named `name` and returns its number.
fn insert_drawing(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    name: &str,
    svg: &str,
) -> Uuid {
    let key = DrawingKey { namespace_id: tenant.namespace(), id: Uuid::new_v4() };
    let organization = tenant.organization();
    let project = tenant.project();
    let builder = drawings::table::try_builder().expect("The defaults of a drawing.");
    let builder = SetDrawingKey::key(builder, key);
    let builder = SetResourceOrganizationKey::organization_key(builder, organization);
    let builder = SetResourceParentNamespaceId::parent_namespace_id(builder, project.namespace_id);
    let builder = SetResourceParentId::parent_id(builder, project.id);
    SetDrawingOrganizationId::organization_id(
        SetDrawingOrganizationNamespaceId::organization_namespace_id(
            builder,
            organization.namespace_id,
        ),
        organization.id,
    )
    .project_namespace_id(project.namespace_id)
    .project_id(project.id)
    .created_by_id(tenant.user())
    .try_table_name_id(TableKind::Drawings)
    .expect("The table of the drawing.")
    .try_name(name)
    .expect("The name of the drawing.")
    .try_svg(svg)
    .expect("The text of the drawing.")
    .insert(connection)
    .expect("The drawing is stored.");
    key.id
}

/// Shows `model` by `drawing` in `view`.
fn show(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: AssetModelKey,
    view: &str,
    drawing: Uuid,
) -> QueryResult<usize> {
    let organization = tenant.organization();
    insert_into(asset_model_drawings::table)
        .values((
            asset_model_drawings::asset_model_namespace_id.eq(model.namespace_id),
            asset_model_drawings::asset_model_id.eq(model.id),
            asset_model_drawings::view_id.eq(view),
            asset_model_drawings::organization_namespace_id.eq(organization.namespace_id),
            asset_model_drawings::organization_id.eq(organization.id),
            asset_model_drawings::drawing_namespace_id.eq(tenant.namespace()),
            asset_model_drawings::drawing_id.eq(drawing),
        ))
        .execute(connection)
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
