//! The scene of a cut leaf wrapped in its filter.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{ARRIVE, FRAME, GRAVITY, SWAY, leaf_cut::LAID};

/// Where the mouth of the filter stands, and the scale of the filter.
const FILTER: ([f64; 2], f64) = ([120.0, 91.0], 1.12);
/// Where the leaf lies between the layers of the mouth, inside the drawing of
/// the filter, and its scale there.
const LEAF: ([f64; 2], f64) = ([-17.0, -43.0], 1.369_863);
/// Units the filter gives by under a tap.
const TAP: f64 = 5.0;
/// Seconds between which the filter gives under the tap, and the second at
/// which it is back.
const TAPPED: (f64, f64, f64) = (0.4, 0.5, 0.8);
/// Offset the leaf slides by down the pocket, inside the drawing of the
/// filter, and the seconds between which it slides.
const SLIDE: ([f64; 2], f64, f64) = ([13.0, 26.0], 0.45, 0.85);
/// The folds in the order they play. Each names the panels that fold flat, the
/// panels that unfold over them and the second at which it starts.
const FOLDS: [(&[&str], &[&str], f64); 4] = [
    (&["mouth", "mouth-back"], &["lid"], 1.0),
    (&["band"], &["seal", "seal-left", "seal-right"], 1.6),
    (&["left"], &["left-over"], 2.2),
    (&["right"], &["right-over"], 2.8),
];
/// Seconds a panel takes to fold flat.
const SHUT: f64 = 0.2;
/// Seconds a panel takes to unfold over the one that folded.
const OPEN: f64 = 0.3;
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 104.0], 0.75);

/// Composes the scene of a cut leaf wrapped in its filter. The leaf lies in
/// the mouth of the open filter the way the cut left it. A tap makes the
/// filter give and the leaf slides down the pocket. The top folds down twice,
/// the left side folds over, the right side folds over and the check
/// confirms.
///
/// Each fold shuts the panels that show before it and unfolds, over them, the
/// panels that show after it.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `folding-filter`, `plant` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn leaf_wrap(registry: &Registry, theme: &Theme) -> Result<Built<StandardScene>, BuildError> {
    let mut scene =
        SceneBuilder::new("leaf-wrap", FRAME, Duration::from_millis(4500), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .instance_spec(
                InstanceSpec::new("filter", "folding-filter", FILTER.0)
                    .scale(FILTER.1)
                    .role("accent"),
            )
            .instance_spec(
                InstanceSpec::new("leaf", "plant/leaf", LEAF.0)
                    .inside("filter")
                    .scale(LEAF.1)
                    .role("sample")
                    .pose(PartState { rotate: LAID, ..PartState::default() }),
            )
            .instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1))
            .step(
                "tween",
                &["filter"],
                TAPPED.0,
                TAPPED.1,
                Params::new().with("translate", [0.0, TAP]).with("easing", ARRIVE),
            )
            .step(
                "tween",
                &["filter"],
                TAPPED.1,
                TAPPED.2,
                Params::new().with("translate", [0.0, -TAP]).with("easing", SWAY),
            )
            .step(
                "tween",
                &["leaf"],
                SLIDE.1,
                SLIDE.2,
                Params::new().with("translate", SLIDE.0).with("easing", GRAVITY),
            );
    for (shutting, opening, start) in FOLDS {
        let shut = start + SHUT;
        for &panel in shutting {
            scene = scene.step("fold", &["filter"], start, shut, Params::new().with("part", panel));
        }
        for &panel in opening {
            scene = scene.step(
                "unfold",
                &["filter"],
                shut,
                shut + OPEN,
                Params::new().with("part", panel),
            );
        }
    }
    scene.step("pop", &["check"], 3.5, 3.82, Params::new()).build()
}
