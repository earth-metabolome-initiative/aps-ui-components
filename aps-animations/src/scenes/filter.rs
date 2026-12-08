//! What the scenes of the folding filter share, the folds that wrap it.

use svgoat::{Params, SceneBuilder};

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

/// Returns the seconds between which panels unfold in a fold that starts at
/// the second `start`.
pub(super) const fn unfolding(start: f64) -> (f64, f64) {
    (start + SHUT, start + SHUT + OPEN)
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
