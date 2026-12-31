//! What the scenes of the folding filter share, the folds that wrap it and
//! the open filter beside the tube with the rest of the dried sample.

use svgoat::{Params, SceneBuilder};

use super::{Stage, vial::SHARE};

/// The folds that wrap the filter, in the order they wrap it. Each names the
/// panels of the open filter that fold flat and the panels that unfold over
/// them.
pub(super) const FOLDS: [(&[&str], &[&str]); 4] = [
    (&["mouth", "mouth-back"], &["lid"]),
    (&["band"], &["seal", "seal-left", "seal-right"]),
    (&["left"], &["left-over"]),
    (&["right"], &["right-over"]),
];
/// Seconds a panel takes to fold flat.
const SHUT: f64 = 0.2;
/// Seconds a panel takes to unfold over the one that folded.
const OPEN: f64 = 0.3;
/// Size of the filter folded into a packet against its drawing.
pub(super) const PACKET: f64 = 0.6375;
/// Where the mouth of the filter stands while it stands open beside the
/// balance, left of the open tube.
pub(super) const UNFOLDS: [f64; 2] = [243.0, 96.125];
/// Units under its mouth, in the drawing of the filter, that the filter
/// holds its contents from.
const HOLLOW: f64 = 57.0;
/// Where the drawing `frame` stands whose middle a camera centres on to show
/// the open filter and the tube beside it.
const BETWEEN: [f64; 2] = [154.0, 8.0];
/// The pieces of the rest of the dried sample, by their names and where they
/// lie in the open filter, under its mouth and behind its front wall, in the
/// units of the drawing of the filter.
const RESTS: [(&str, [f64; 2]); 3] =
    [("rest-0", [-12.0, 13.0]), ("rest-1", [9.0, 13.5]), ("rest-2", [31.0, 9.0])];

/// Returns the seconds between which panels unfold in a fold that starts at
/// the second `start`.
pub(super) const fn unfolding(start: f64) -> (f64, f64) {
    (start + SHUT, start + SHUT + OPEN)
}

/// Returns where a place of the open filter, given from its mouth in the
/// units of its drawing, lies among what the filter holds.
pub(super) const fn hollowed([across, down]: [f64; 2]) -> [f64; 2] {
    [across, down - HOLLOW]
}

/// Adds the steps of a fold of the filter `filter` that starts at the second
/// `start`. The panels `shutting` fold flat and the panels `opening` unfold
/// over them.
pub(super) fn folded<'a>(
    mut scene: SceneBuilder<'a>,
    shutting: &[&str],
    opening: &[&str],
    start: f64,
) -> SceneBuilder<'a> {
    let (shut, open) = unfolding(start);
    for &panel in shutting {
        scene = scene.step("fold", &["filter"], start, shut, Params::new().with("part", panel));
    }
    for &panel in opening {
        scene = scene.step("unfold", &["filter"], shut, open, Params::new().with("part", panel));
    }
    scene
}

/// Adds the pieces of the rest of the dried sample inside the filter
/// `filter`, each drawn as a piece of the fraction, and `between`, the frame
/// a camera centres on to show the open filter and the tube.
pub(super) fn rested<'a>(mut scene: SceneBuilder<'a>, stage: Stage<'_>) -> SceneBuilder<'a> {
    for (piece, (id, lies)) in stage.pieces().iter().zip(RESTS) {
        scene = scene.instance_spec(piece.renamed(id).held_by(
            "filter",
            hollowed(lies),
            SHARE / PACKET,
        ));
    }
    scene.scene("between", "frame", BETWEEN)
}
