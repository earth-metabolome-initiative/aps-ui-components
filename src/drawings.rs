//! The drawings of a scene, read from the replica of the device.

use std::collections::{BTreeMap, BTreeSet};

use aps::{drawing_materials, drawings};
use aps_animations::models::{self, DrawingId, ModelError, ModelView};
use diesel::{
    BoolExpressionMethods, ExpressionMethods, QueryDsl, QueryResult, RunQueryDsl, SqliteConnection,
};
use rosetta_uuid::Uuid;
use serde::{Deserialize, Serialize};
use svgoat::{BuildError, Cast, Material, Registry};

use crate::{keys::AssetModelKey, worker::JobError};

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
    /// The drawings do not fill the lab.
    #[error("the drawings do not fill the lab, {0}")]
    Build(#[from] BuildError),
    /// Where the balls and the powder lie when it opens is being computed.
    #[error("where the balls and the powder lie is still being computed")]
    Computing,
    /// Where the balls and the powder lie when it opens cannot be computed.
    #[error("where the balls and the powder lie cannot be computed, {0}")]
    Poses(JobError),
    /// The scene is being composed.
    #[error("the scene is still being composed")]
    Composing,
    /// The scene cannot be composed.
    #[error("the scene cannot be composed, {0}")]
    Scene(JobError),
}

impl SceneError {
    /// Returns whether the scene is on its way.
    #[must_use]
    pub const fn is_pending(&self) -> bool {
        matches!(self, Self::Computing | Self::Composing)
    }
}

/// A view of an asset model, without the text of its drawing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

/// A material a drawing can name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct MaterialRow {
    /// Its name.
    name: String,
    /// The share of a grain that stays after a blow.
    toughness: f64,
    /// The smallest a grain gets.
    smallest: f64,
    /// The seconds a liquid takes to take it up.
    uptake_s: f64,
}

/// All that the replica tells about the models of a scene, which can be sent
/// to where the replica is out of reach.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rows {
    /// The views of the model that fills each key.
    filled: Vec<(String, Vec<ViewRow>)>,
    /// The text of each drawing the views name, by the namespace and the
    /// number of the drawing.
    texts: Vec<((Uuid, Uuid), String)>,
    /// Every material.
    materials: Vec<MaterialRow>,
}

impl Rows {
    /// Reads the rows of a scene in which each model of `models` fills the key
    /// it stands beside.
    ///
    /// # Errors
    /// What a query fails with.
    pub fn read(
        connection: &mut SqliteConnection,
        models: &[(&str, AssetModelKey)],
    ) -> QueryResult<Self> {
        let filled = models
            .iter()
            .map(|(key, model)| Ok(((*key).to_owned(), views(connection, *model)?)))
            .collect::<QueryResult<Vec<_>>>()?;
        let named: BTreeSet<Uuid> =
            filled.iter().flat_map(|(_, views)| views).map(|row| row.drawing.1).collect();
        let texts = drawings::table
            .filter(drawings::id.eq_any(named))
            .order((drawings::namespace_id, drawings::id))
            .select(((drawings::namespace_id, drawings::id), drawings::svg))
            .load(connection)?;
        let materials = drawing_materials::table
            .order(drawing_materials::id)
            .select((
                drawing_materials::id,
                drawing_materials::toughness,
                drawing_materials::smallest,
                drawing_materials::uptake_s,
            ))
            .load::<(String, f64, f64, f64)>(connection)?
            .into_iter()
            .map(|(name, toughness, smallest, uptake_s)| {
                MaterialRow { name, toughness, smallest, uptake_s }
            })
            .collect();
        Ok(Self { filled, texts, materials })
    }

    /// Returns what these rows tell about the models that fill `keys`.
    pub(crate) fn only(&self, keys: &[&str]) -> impl Serialize + '_ {
        let filled: Vec<_> =
            self.filled.iter().filter(|(key, _)| keys.contains(&key.as_str())).collect();
        let named: BTreeSet<_> =
            filled.iter().flat_map(|(_, views)| views).map(|row| row.drawing).collect();
        let texts: Vec<_> =
            self.texts.iter().filter(|(drawing, _)| named.contains(drawing)).collect();
        (filled, texts, &self.materials)
    }

    /// Returns the registry and the cast these rows make.
    ///
    /// The registry holds the animations of `aps-animations`, the materials of
    /// the replica and the drawings of the models. A model without drawings is
    /// shown by those of its nearest ancestor that has any, and leaves its key
    /// open when none has.
    ///
    /// # Errors
    /// [`DrawingsError`] when a drawing that a view names is missing or cannot
    /// show its model.
    pub fn cast(&self) -> Result<(Registry, Cast), DrawingsError> {
        let mut registry = Registry::standard();
        aps_animations::register(&mut registry);
        for row in &self.materials {
            let material = Material {
                density: None,
                toughness: Some(row.toughness),
                smallest: Some(row.smallest),
                seconds: Some(row.uptake_s),
            };
            registry.register_material(row.name.clone(), material);
        }
        let texts: BTreeMap<(Uuid, Uuid), &str> =
            self.texts.iter().map(|(drawing, svg)| (*drawing, svg.as_str())).collect();
        let mut filled = Vec::with_capacity(self.filled.len());
        for (key, rows) in &self.filled {
            let views = rows.iter().map(|row| {
                let svg = texts.get(&row.drawing).ok_or_else(|| {
                    DrawingsError::Absent { key: key.clone(), view: row.view.clone() }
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
            filled.push((key.as_str(), views.collect::<Result<Vec<_>, DrawingsError>>()?));
        }
        let cast = models::cast(
            &mut registry,
            filled.iter().map(|(key, views)| (*key, views.as_slice())),
        )?;
        Ok((registry, cast))
    }
}

/// Returns the registry and the cast of a scene in which each model of `models`
/// fills the key it stands beside, as [`Rows::cast`] makes them.
///
/// # Errors
/// [`DrawingsError`] when the replica refuses a query, or as [`Rows::cast`]
/// says.
pub fn load(
    connection: &mut SqliteConnection,
    models: &[(&str, AssetModelKey)],
) -> Result<(Registry, Cast), DrawingsError> {
    Rows::read(connection, models)?.cast()
}
