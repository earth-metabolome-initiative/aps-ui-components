//! What a scene is composed from, and the drawings of its own that stand for
//! assets of the procedure.

use core::time::Duration;
use std::collections::BTreeSet;

use svgoat::{BuildError, Cast, Fits, InstanceSpec, Redraw, Registry, SceneBuilder, Theme};

use super::FRAME;

/// What the scenes are composed from.
#[derive(Clone, Copy)]
pub struct Stage<'a> {
    /// The standard animations of `svgoat`, those of [`crate::register`], and
    /// every drawing that a scene or the cast names.
    pub registry: &'a Registry,
    /// The colors of the roles.
    pub theme: &'a Theme,
    /// The drawings of the assets of the procedure, by the keys the scenes
    /// name them by.
    pub cast: &'a Cast,
}

impl<'a> Stage<'a> {
    /// Returns the builder of a scene `name` that lasts `length`.
    pub(super) fn scene(self, name: impl Into<String>, length: Duration) -> SceneBuilder<'a> {
        SceneBuilder::new(name, FRAME, length, self.registry, self.theme).cast(self.cast)
    }

    /// Returns where `anchor` of the drawing that fills `key` lies from the
    /// point its part `part` is placed and turned by, for the scene `scene`.
    ///
    /// # Errors
    /// [`BuildError`] when no drawing fills `key`, or the drawing lacks the
    /// part or the anchor.
    pub(super) fn reach(
        self,
        scene: &str,
        (key, part): (&str, &str),
        anchor: &str,
    ) -> Result<[f64; 2], BuildError> {
        let lacks = |kind, name: &str| {
            BuildError::MissingPart {
                scene: scene.to_owned(),
                animation: "at".to_owned(),
                instance: key.to_owned(),
                kind,
                name: name.to_owned(),
            }
        };
        let drawing = self.cast.get(key).and_then(|fill| fill.seen(None)).ok_or_else(|| {
            BuildError::Unfilled {
                scene: scene.to_owned(),
                instance: key.to_owned(),
                key: key.to_owned(),
            }
        })?;
        let asset = self.registry.asset(drawing).ok_or_else(|| {
            BuildError::UnknownAsset { scene: scene.to_owned(), name: drawing.to_owned() }
        })?;
        let pivot = asset.info().part(part).ok_or_else(|| lacks("part", part))?.pivot;
        let point = asset.info().anchors.get(anchor).ok_or_else(|| lacks("anchor", anchor))?;
        Ok([point.x - pivot.x, point.y - pivot.y])
    }
}

/// Returns `drawing` in place of the assets `of`, true of any drawing of them.
pub(super) fn schematic(of: &[&str], drawing: &str, reason: &str) -> Redraw {
    redrawn(of, drawing, Fits::Any, reason)
}

/// Returns `drawing` in place of the assets `of`, true of the drawings `fits`
/// of them alone.
pub(super) fn fitted(of: &[&str], drawing: &str, fits: &[&str], reason: &str) -> Redraw {
    let fits: BTreeSet<String> = fits.iter().map(|&fit| fit.to_owned()).collect();
    redrawn(of, drawing, Fits::Drawings(fits), reason)
}

/// Returns `drawing` in place of the assets `of`, true of what `fits` says.
fn redrawn(of: &[&str], drawing: &str, fits: Fits, reason: &str) -> Redraw {
    Redraw {
        of: of.iter().map(|&key| key.to_owned()).collect(),
        drawing: drawing.to_owned(),
        fits,
        reason: reason.to_owned(),
    }
}

/// Returns the code plate `plate` on the face of the box of tubes, its corner
/// at `corner`.
pub(super) fn box_plate(corner: [f64; 2]) -> InstanceSpec {
    let code = schematic(
        &["transport-box"],
        "code-plate",
        "The code on the label of the box is not the recorded one.",
    );
    InstanceSpec::redraw("plate", code, corner).role("accent")
}
