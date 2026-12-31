//! What a scene is composed from, and the drawings of its own that stand for
//! assets of the procedure.

use core::time::Duration;
use std::collections::BTreeSet;

use svgoat::{Cast, Fits, InstanceSpec, Redraw, Registry, SceneBuilder, Theme};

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
