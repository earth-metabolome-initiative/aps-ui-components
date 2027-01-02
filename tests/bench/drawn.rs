//! Asset models with drawings, in an APS replica.

use aps::{
    TableKind,
    aps_asset_models::AssetModelKey,
    aps_drawing_views::{
        DrawingKey, SetDrawingKey, SetDrawingOrganizationId, SetDrawingOrganizationNamespaceId,
        SetDrawingProjectId, SetDrawingProjectNamespaceId, TrySetDrawingName, TrySetDrawingSvg,
        TrySetDrawingTableNameId,
    },
    aps_resources::{
        SetResourceCreatedById, SetResourceOrganizationKey, SetResourceParentId,
        SetResourceParentNamespaceId,
    },
    asset_model_drawings, asset_models, drawings,
};
use aps_test_utils::Tenant;
use diesel::{
    ExpressionMethods, QueryDsl, QueryResult, RunQueryDsl, SqliteConnection, insert_into, update,
};
use diesel_builders::{BuildableTable, GetModel, Insert};
use rosetta_uuid::Uuid;

/// The text of a drawing of the collection.
macro_rules! asset {
    ($name:literal) => {
        include_str!(concat!("../../plans/animations/collection/assets/", $name, ".svg"))
    };
}

/// The views of a model, each with the text of its drawing.
type Views = &'static [(&'static str, &'static str)];

/// The names of the models [`cutting`] inserts, by the key of the scenes of a
/// cut each fills.
pub(crate) const CUTTING: [(&str, &str); 3] =
    [("source", "Oxeye daisy"), ("wrap", "Coffee filter"), ("scissors", "Scissors")];

/// The name of the plant [`cutting`] inserts without a drawing.
pub(crate) const UNDRAWN: &str = "Plant without a drawing";

/// Inserts what a leaf is photographed on, cut with and cut from, and a plant
/// without a drawing.
pub(crate) fn cutting(tenant: &Tenant, connection: &mut SqliteConnection) -> QueryResult<()> {
    let views: [Views; 3] = [
        &[("front", asset!("plant")), ("detail-leaf", asset!("detail-leaf"))],
        &[("front", asset!("filter"))],
        &[("front", asset!("scissors"))],
    ];
    for ((_, name), views) in CUTTING.into_iter().zip(views) {
        insert_drawn(connection, tenant, name, None, views)?;
    }
    insert_model(connection, tenant, UNDRAWN, None, None, &[])?;
    Ok(())
}

/// The names of the models [`lab`] inserts for both samples, and
/// the drawings of their views. They fill the keys `balls`, `centrifuge`,
/// `dispenser`, `mill`, `rack`, `solvent` and `vial`.
const LAB: [(&str, Views); 7] = [
    ("Steel balls", &[("front", asset!("steel-ball"))]),
    ("Centrifuge", &[("front", asset!("centrifuge")), ("above", asset!("centrifuge-top"))]),
    ("Ethanol dispenser", &[("front", asset!("ethanol-dispenser"))]),
    ("Ball mill", &[("front", asset!("mill"))]),
    ("Pan rack", &[("front", asset!("pan-rack"))]),
    ("Ethanol", &[("front", asset!("ethanol-bottle"))]),
    (
        "Grinding vial",
        &[("front", asset!("grinding-vial")), ("above", asset!("grinding-vial-top"))],
    ),
];

/// The names and the views of the samples [`lab`] inserts, and the part of
/// their drawings that shows them.
const SAMPLES: [(&str, Option<&str>, Views); 2] = [
    (
        "Leaf",
        Some("leaf"),
        &[
            ("front", asset!("plant")),
            ("piece-0", asset!("sample-piece-0")),
            ("piece-1", asset!("sample-piece-1")),
            ("piece-2", asset!("sample-piece-2")),
        ],
    ),
    ("Insect", None, &[("front", asset!("insect"))]),
];

/// The name and the drawing of the balance, which weighs the vial in some
/// scenes of the lab.
const BALANCE: (&str, &str) = ("Balance", asset!("balance"));

/// Inserts what the scenes of the lab show and returns the models in the order
/// of [`LAB`], and then the leaf and the insect.
pub(crate) fn lab(
    tenant: &Tenant,
    connection: &mut SqliteConnection,
) -> QueryResult<([AssetModelKey; 7], [AssetModelKey; 2])> {
    let mut insert = |name: &str, part, views| insert_drawn(connection, tenant, name, part, views);
    let mut tools = Vec::with_capacity(LAB.len());
    for (name, views) in LAB {
        tools.push(insert(name, None, views)?);
    }
    let mut samples = Vec::with_capacity(SAMPLES.len());
    for (name, part, views) in SAMPLES {
        samples.push(insert(name, part, views)?);
    }
    insert(BALANCE.0, None, &[("front", BALANCE.1)])?;
    Ok((
        tools.try_into().expect("A model for each tool."),
        samples.try_into().expect("A model for each sample."),
    ))
}

/// Inserts a model and the drawings of `views`, whose part `part` shows it.
fn insert_drawn(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    name: &str,
    part: Option<&str>,
    views: Views,
) -> QueryResult<AssetModelKey> {
    let numbers: Vec<_> = views
        .iter()
        .map(|(view, svg)| {
            (*view, insert_drawing(connection, tenant, &format!("{name}, {view}"), svg))
        })
        .collect();
    insert_model(connection, tenant, name, None, part, &numbers)
}

/// Inserts a drawing named `name` and returns its number.
pub(crate) fn insert_drawing(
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

/// Inserts a model below `parent`, shown by the part `part` of `views`, each
/// the name of a view and a drawing.
pub(crate) fn insert_model(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    name: &str,
    parent: Option<AssetModelKey>,
    part: Option<&str>,
    views: &[(&str, Uuid)],
) -> QueryResult<AssetModelKey> {
    let model = tenant.asset_model(name, parent, connection);
    let key = GetModel::<asset_models::table>::get_model_ref(&model).key();
    update(asset_models::table.filter(asset_models::id.eq(key.id)))
        .set(asset_models::drawing_part.eq(part))
        .execute(connection)?;
    for (view, drawing) in views {
        show(connection, tenant, key, view, *drawing)?;
    }
    Ok(key)
}
