//! The drawings of a scene, read from the replica of the device.

use std::collections::{BTreeMap, BTreeSet};

use aps::{drawing_materials, drawings};
use aps_animations::{
    models::{self, DrawingId, ModelError, ModelView},
    scenes::Stage,
    theme,
};
use diesel::{
    BoolExpressionMethods, ExpressionMethods, QueryDsl, QueryResult, RunQueryDsl, SqliteConnection,
};
use rosetta_uuid::Uuid;
use svgoat::{BuildError, Built, Cast, Material, Registry, StandardScene};

use crate::keys::AssetModelKey;

diesel::table! {
    /// The drawing that shows each asset model in each of its views, those of
    /// the nearest model up its parent chain that has any. A view of the
    /// database, for which APS generates no model.
    asset_model_views (asset_model_namespace_id, asset_model_id, view_id) {
        /// The namespace of the asset model.
        asset_model_namespace_id -> rosetta_uuid::diesel_impls::Uuid,
        /// The asset model.
        asset_model_id -> rosetta_uuid::diesel_impls::Uuid,
        /// The name of the view.
        view_id -> Text,
        /// The namespace of the drawing.
        drawing_namespace_id -> rosetta_uuid::diesel_impls::Uuid,
        /// The drawing.
        drawing_id -> rosetta_uuid::diesel_impls::Uuid,
        /// The part of the drawing that shows the model.
        drawing_part -> Nullable<Text>,
    }
}

/// Why the replica gives no drawings for a scene.
#[derive(Debug, thiserror::Error)]
pub enum DrawingsError {
    /// The replica refused a query.
    #[error("the drawings cannot be read, {0}")]
    Query(#[from] diesel::result::Error),
    /// A view names a drawing the replica lacks. It checks no foreign key, so
    /// the drawing may still be on its way.
    #[error("the view `{view}` of what fills `{key}` names a drawing the device lacks")]
    Absent {
        /// The key the model fills.
        key: String,
        /// The view.
        view: String,
    },
    /// The views of a model show nothing.
    #[error(transparent)]
    Model(#[from] ModelError),
}

/// Why a scene cannot be shown.
#[derive(Debug, thiserror::Error)]
pub enum SceneError {
    /// The replica gives no drawings for it.
    #[error(transparent)]
    Drawings(#[from] DrawingsError),
    /// The drawings do not make the scene.
    #[error("the scene cannot be composed, {0}")]
    Build(#[from] BuildError),
}

/// A view of an asset model, without the text of its drawing.
struct ViewRow {
    /// The name of the view.
    view: String,
    /// The namespace and the number of the drawing.
    drawing: (Uuid, Uuid),
    /// The part of the drawing that shows the model.
    part: Option<String>,
}

/// Reads the views of `model`, in the order of their names.
///
/// # Errors
/// What the query fails with.
fn views(connection: &mut SqliteConnection, model: AssetModelKey) -> QueryResult<Vec<ViewRow>> {
    let rows = asset_model_views::table
        .filter(
            asset_model_views::asset_model_namespace_id
                .eq(model.namespace_id)
                .and(asset_model_views::asset_model_id.eq(model.id)),
        )
        .order(asset_model_views::view_id)
        .select((
            asset_model_views::view_id,
            (asset_model_views::drawing_namespace_id, asset_model_views::drawing_id),
            asset_model_views::drawing_part,
        ))
        .load::<(String, (Uuid, Uuid), Option<String>)>(connection)?;
    Ok(rows.into_iter().map(|(view, drawing, part)| ViewRow { view, drawing, part }).collect())
}

/// Returns the registry and the cast of a scene in which each model of `models`
/// fills the key it stands beside.
///
/// The registry holds the animations of `aps-animations`, the materials of the
/// replica and the drawings of the models. A model without drawings is shown by
/// those of its nearest ancestor that has any, and leaves its key open when
/// none has.
///
/// # Errors
/// [`DrawingsError`] when the replica refuses a query or lacks a drawing that a
/// view names, or a drawing cannot show its model.
pub fn load(
    connection: &mut SqliteConnection,
    models: &[(&str, AssetModelKey)],
) -> Result<(Registry, Cast), DrawingsError> {
    let mut shown: BTreeMap<AssetModelKey, Vec<ViewRow>> = BTreeMap::new();
    for (_, model) in models {
        if !shown.contains_key(model) {
            shown.insert(*model, views(connection, *model)?);
        }
    }

    let named: BTreeSet<Uuid> = shown.values().flatten().map(|row| row.drawing.1).collect();
    let texts: BTreeMap<(Uuid, Uuid), String> = drawings::table
        .filter(drawings::id.eq_any(named))
        .select(((drawings::namespace_id, drawings::id), drawings::svg))
        .load::<((Uuid, Uuid), String)>(connection)?
        .into_iter()
        .collect();

    let mut registry = Registry::standard();
    aps_animations::register(&mut registry);
    let materials = drawing_materials::table
        .select((
            drawing_materials::id,
            drawing_materials::toughness,
            drawing_materials::smallest,
            drawing_materials::uptake_s,
        ))
        .load::<(String, f64, f64, f64)>(connection)?;
    for (name, toughness, smallest, seconds) in materials {
        let material = Material {
            density: None,
            toughness: Some(toughness),
            smallest: Some(smallest),
            seconds: Some(seconds),
        };
        registry.register_material(name, material);
    }

    let mut filled = Vec::with_capacity(models.len());
    for (key, model) in models {
        let rows = shown.get(model).into_iter().flatten();
        let views = rows.map(|row| {
            let svg = texts.get(&row.drawing).ok_or_else(|| {
                DrawingsError::Absent { key: (*key).to_owned(), view: row.view.clone() }
            })?;
            Ok(ModelView {
                view: &row.view,
                drawing: DrawingId {
                    namespace: row.drawing.0.as_u128(),
                    id: row.drawing.1.as_u128(),
                },
                svg,
                part: row.part.as_deref(),
            })
        });
        filled.push((*key, views.collect::<Result<Vec<_>, DrawingsError>>()?));
    }
    let cast =
        models::cast(&mut registry, filled.iter().map(|(key, views)| (*key, views.as_slice())))?;
    Ok((registry, cast))
}

/// Returns the scene that `scene` composes, one of [`aps_animations::scenes`],
/// with each model of `models` in the place of the key it stands beside.
///
/// # Errors
/// [`SceneError`] when [`load`] fails, or the drawings do not make the scene.
pub fn compose(
    connection: &mut SqliteConnection,
    models: &[(&str, AssetModelKey)],
    scene: impl FnOnce(Stage<'_>) -> Result<Built<StandardScene>, BuildError>,
) -> Result<StandardScene, SceneError> {
    let (registry, cast) = load(connection, models)?;
    let built = scene(Stage { registry: &registry, theme: theme(), cast: &cast })?;
    Ok(built.output)
}
