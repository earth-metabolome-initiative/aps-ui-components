//! The drawings of a scene from the asset models the database names.

use std::collections::BTreeSet;

use svgoat::{Cast, Fill, Registry, SvgAsset, asset::AssetError};

/// The view a scene shows an asset in when it asks for none.
const FRONT: &str = "front";

/// The identity of a drawing in the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DrawingId {
    /// The number of its namespace.
    pub namespace: u128,
    /// The number it has there.
    pub id: u128,
}

impl DrawingId {
    /// Returns the name of the drawing in a registry, which no drawing of the
    /// crate has.
    fn name(self) -> String {
        format!("{:032x}-{:032x}", self.namespace, self.id)
    }
}

/// A view of an asset model, as a row of `asset_model_views` and its drawing
/// state it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelView<'a> {
    /// The name of the view.
    pub view: &'a str,
    /// The drawing that shows it.
    pub drawing: DrawingId,
    /// The SVG text of that drawing.
    pub svg: &'a str,
    /// The part of the drawing that shows the model, all of it when absent.
    pub part: Option<&'a str>,
}

/// Why the views of a model show nothing.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ModelError {
    /// A drawing is no asset.
    #[error("the view `{view}` of what fills `{key}` cannot be drawn, {error}")]
    Drawing {
        /// The key the model fills.
        key: String,
        /// The view.
        view: String,
        /// Why.
        error: AssetError,
    },
    /// A drawing lacks the part that shows the model.
    #[error("the view `{view}` of what fills `{key}` has no part `{part}`")]
    NoPart {
        /// The key the model fills.
        key: String,
        /// The view.
        view: String,
        /// The part.
        part: String,
    },
    /// A model has views and none from the front. A replica can hold such a
    /// model, since it checks no foreign key.
    #[error("what fills `{0}` has no view `front`")]
    NoFront(String),
}

/// Registers the drawings of `models` in `registry` and returns the cast in
/// which each model fills the key it stands beside.
///
/// A drawing takes the place of an older one of the same identity. A model
/// without views leaves its key open. The service that computes
/// [`Poses`](crate::scenes::Poses) and the app both come here, so the same rows
/// give both the same digest, provided that `registry` holds the same
/// materials.
///
/// # Errors
/// [`ModelError`] when a drawing does not parse or lacks the part it is to
/// show, or a model has no view from the front. `registry` may hold some of the
/// drawings by then.
pub fn cast<'a>(
    registry: &mut Registry,
    models: impl IntoIterator<Item = (&'a str, &'a [ModelView<'a>])>,
) -> Result<Cast, ModelError> {
    let mut registered = BTreeSet::new();
    let mut cast = Cast::new();
    for (key, views) in models {
        let mut front = None;
        let mut others = Vec::new();
        for shown in views {
            let drawing = registered_as(registry, &mut registered, key, shown)?;
            if shown.view == FRONT {
                front = Some(drawing);
            } else {
                others.push((shown.view, drawing));
            }
        }
        match front {
            Some(front) => {
                let fill = others
                    .into_iter()
                    .fold(Fill::new(front), |fill, (view, drawing)| fill.view(view, drawing));
                cast = cast.fill(key, fill);
            }
            None if others.is_empty() => {}
            None => return Err(ModelError::NoFront(key.to_owned())),
        }
    }
    Ok(cast)
}

/// Registers the drawing of `shown`, a view of what fills `key`, unless it is
/// among `registered`, and returns the name its part goes by.
///
/// # Errors
/// [`ModelError`] when the drawing does not parse or lacks the part.
fn registered_as(
    registry: &mut Registry,
    registered: &mut BTreeSet<DrawingId>,
    key: &str,
    shown: &ModelView<'_>,
) -> Result<String, ModelError> {
    let name = shown.drawing.name();
    if !registered.contains(&shown.drawing) {
        let drawing = SvgAsset::parse(shown.svg).map_err(|error| {
            ModelError::Drawing { key: key.to_owned(), view: shown.view.to_owned(), error }
        })?;
        registry.register_asset(name.as_str(), drawing);
        registered.insert(shown.drawing);
    }
    let Some(part) = shown.part else {
        return Ok(name);
    };
    if registry.asset(&name).is_none_or(|drawing| drawing.info().part(part).is_none()) {
        return Err(ModelError::NoPart {
            key: key.to_owned(),
            view: shown.view.to_owned(),
            part: part.to_owned(),
        });
    }
    Ok(format!("{name}/{part}"))
}
