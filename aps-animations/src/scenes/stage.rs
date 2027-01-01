//! What a scene is composed from, and the drawings of its own that stand for
//! assets of the procedure.

use core::time::Duration;
use std::collections::BTreeSet;

use svgoat::{
    BuildError, Cast, Fit, Fits, InstanceSpec, Placeholder, Position, Redraw, Registry,
    SceneBuilder, Theme,
};

use super::{FRAME, poses::Poses};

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

/// What the scenes of the lab are composed from that show where the balls or
/// the powder lie.
#[derive(Clone, Copy)]
pub struct Lab<'a> {
    /// What every scene is composed from.
    pub stage: Stage<'a>,
    /// Where those scenes leave the sample of the cast, which the scenes after
    /// them open on.
    pub poses: &'a Poses,
}

impl<'a> Stage<'a> {
    /// Returns the builder of a scene `name` that lasts `length`.
    pub(super) fn scene(self, name: impl Into<String>, length: Duration) -> SceneBuilder<'a> {
        SceneBuilder::new(name, FRAME, length, self.registry, self.theme).cast(self.cast)
    }

    /// Returns where the anchor `to` of the drawing that fills `drawn` lies
    /// from its anchor `from` once the drawing is brought to its [`room`], for
    /// the scene `scene`.
    ///
    /// # Errors
    /// [`BuildError`] when no drawing fills `drawn`, or the drawing lacks an
    /// anchor.
    pub(super) fn reach(
        self,
        scene: &str,
        drawn: impl Into<Placeholder>,
        [from, to]: [&str; 2],
    ) -> Result<[f64; 2], BuildError> {
        let drawn = drawn.into();
        let room = room(&drawn);
        let Placeholder { key, view, .. } = drawn;
        let fill = self.cast.get(&key).and_then(|fill| fill.seen(view.as_deref()));
        let drawing = fill.ok_or_else(|| {
            BuildError::Unfilled {
                scene: scene.to_owned(),
                instance: key.clone(),
                key: key.clone(),
            }
        })?;
        let asset = self.registry.asset(drawing).ok_or_else(|| {
            BuildError::UnknownAsset { scene: scene.to_owned(), name: drawing.to_owned() }
        })?;
        let place = |anchor: &str| {
            asset.info().anchors.get(anchor).ok_or_else(|| {
                BuildError::MissingPart {
                    scene: scene.to_owned(),
                    animation: "at".to_owned(),
                    instance: key.clone(),
                    kind: "anchor",
                    name: anchor.to_owned(),
                }
            })
        };
        let (from, to) = (place(from)?, place(to)?);
        let size = room.map_or(Ok(1.0), |room| room.ratio(asset.info().view_box));
        let size = size.map_err(|error| {
            BuildError::Fit { scene: scene.to_owned(), instance: key.clone(), error }
        })?;
        Ok([size * (to.x - from.x), size * (to.y - from.y)])
    }

    /// Returns the top left and bottom right corners in the frame of the code
    /// plate of the drawing that fills `drawn`, whose anchor `from` stands at
    /// `stands` and which is shown at `size` of its [`room`], for the scene
    /// `scene`.
    ///
    /// # Errors
    /// [`BuildError`] when no drawing fills `drawn`, or the drawing lacks
    /// `from` or a corner of its plate.
    pub(super) fn plate(
        self,
        scene: &str,
        drawn: impl Into<Placeholder>,
        from: &str,
        (stands, size): ([f64; 2], f64),
    ) -> Result<[[f64; 2]; 2], BuildError> {
        let drawn = drawn.into();
        let corner = |anchor| {
            let [across, down] = self.reach(scene, drawn.clone(), [from, anchor])?;
            Ok([stands[0] + size * across, stands[1] + size * down])
        };
        Ok([corner("code-start")?, corner("code-end")?])
    }
}

/// Returns the room the scenes give the whole drawing that fills `drawn`, in
/// the units they place it in before they scale it. A part takes the size of
/// the drawing it belongs to, so every part of one asset shares its room.
fn room(drawn: &Placeholder) -> Option<Fit> {
    let [width, height] = match (drawn.key.as_str(), drawn.view.as_deref()) {
        ("aliquot-vial", None) => [76.0, 167.0],
        ("aliquot-vial", Some("above")) => [20.0, 20.0],
        ("balance", None) => [152.0, 107.0],
        ("balls", None) => [14.0, 14.0],
        ("bead-jar", None) => [48.0, 72.0],
        ("bead-tray", None) => [112.0, 20.0],
        ("centrifuge", None) => [400.0, 210.0],
        ("centrifuge", Some("above")) => [400.0, 400.0],
        ("chromatograph", None) => [103.0, 208.0],
        ("chromatograph", Some("without-places")) => [96.0, 201.0],
        ("container", None) => [76.0, 189.0],
        ("coolant", None) => [8.0, 8.0],
        ("deep-freezer" | "freezer", None) => [130.0, 202.0],
        ("dispenser", None) => [131.0, 115.0],
        ("dryer", None) => [160.0, 188.0],
        ("eluent", None) => [24.0, 46.0],
        ("extract-vial", None) => [83.0, 124.0],
        ("extract-vial", Some("above")) => [23.0, 20.0],
        ("gouge", None) => [94.0, 24.0],
        ("mill", None) => [156.0, 216.0],
        ("pair-rack", None) => [182.0, 87.0],
        ("pipette", None) => [66.0, 212.0],
        ("rack", None) => [114.0, 87.0],
        ("reagent", None) => [44.0, 72.0],
        ("sample", None) => [46.0, 60.0],
        ("sample", Some("piece-0")) => [21.0, 23.0],
        ("sample", Some("piece-1")) => [26.0, 23.0],
        ("sample", Some("piece-2")) => [21.0, 20.0],
        ("scalpel", None) => [124.0, 17.0],
        ("scissors", None) => [120.0, 66.0],
        ("solvent", None) => [86.0, 115.0],
        ("sonicator", None) => [176.0, 122.0],
        ("source", None) => [147.0, 158.0],
        ("source", Some("fruiting")) => [141.0, 158.0],
        ("source", Some("habitat")) => [63.0, 65.0],
        ("source", Some("lifted")) => [147.0, 197.0],
        ("spectrometer", None) => [122.0, 100.0],
        ("transport-box", None) => [154.0, 113.0],
        ("tweezers", None) => [22.0, 80.0],
        ("vial", None) => [93.0, 159.0],
        ("vial", Some("above")) => [55.0, 50.0],
        ("vial-box", None) => [194.0, 94.0],
        ("vial-box", Some("above")) => [228.0, 230.0],
        ("vial-holder", None) => [228.0, 180.0],
        ("wash-beaker", None) => [67.0, 78.0],
        ("wash-bottle", None) => [72.0, 109.0],
        ("waste", None) => [103.0, 62.0],
        ("wipe", None) => [58.0, 58.0],
        ("wrap", None) => [140.0, 134.0],
        ("wrap", Some("folding")) => [136.0, 131.0],
        ("wrap", Some("shut")) => [40.0, 56.0],
        _ => return None,
    };
    Some(Fit::within(width, height))
}

/// Returns the instance `id` at `at`, drawn by what fills `drawn` and brought
/// to its [`room`].
pub(super) fn fitting(
    id: impl Into<String>,
    drawn: impl Into<Placeholder>,
    at: impl Into<Position>,
) -> InstanceSpec {
    let drawn = drawn.into();
    let fit = room(&drawn);
    InstanceSpec { fit, ..InstanceSpec::placeholder(id, drawn, at) }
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
pub(super) fn box_plate(corner: impl Into<Position>) -> InstanceSpec {
    let code = schematic(
        &["transport-box"],
        "code-plate",
        "The code on the label of the box is not the recorded one.",
    );
    InstanceSpec::redraw("plate", code, corner).role("accent")
}
