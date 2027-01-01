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

/// The names of the models [`cutting`] inserts, by the key of the scenes of a
/// cut each fills.
pub(crate) const CUTTING: [(&str, &str); 3] =
    [("source", "Oxeye daisy"), ("wrap", "Coffee filter"), ("scissors", "Scissors")];

/// The name of the plant [`cutting`] inserts without a drawing.
pub(crate) const UNDRAWN: &str = "Plant without a drawing";

/// Inserts what a leaf is cut with and from, and a plant without a drawing.
pub(crate) fn cutting(tenant: &Tenant, connection: &mut SqliteConnection) -> QueryResult<()> {
    let drawings = [
        include_str!("../../plans/animations/collection/assets/plant.svg"),
        include_str!("../../plans/animations/collection/assets/filter.svg"),
        include_str!("../../plans/animations/collection/assets/scissors.svg"),
    ];
    for ((_, name), svg) in CUTTING.into_iter().zip(drawings) {
        let drawing = insert_drawing(connection, tenant, name, svg);
        insert_model(connection, tenant, name, None, None, &[("front", drawing)])?;
    }
    insert_model(connection, tenant, UNDRAWN, None, None, &[])?;
    Ok(())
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
