//! The scene of a cut leaf wrapped in its filter.

use core::time::Duration;

use svgoat::{
    BuildError, Built, Fit, InstanceSpec, Params, Placeholder, StandardScene, state::PartState,
};

use super::{
    ARRIVE, GRAVITY, SWAY, Stage,
    filter::{self, FOLDS},
    fitting,
    sample::{POWDER, WRAP},
};

/// Where the mouth of the filter stands, and the scale of the filter.
const FILTER: ([f64; 2], f64) = ([120.0, 91.0], 1.12);
/// Where the leaf lies between the layers of the mouth, inside the drawing of
/// the filter, and its scale there.
const LEAF: ([f64; 2], f64) = ([-17.0, -43.0], 1.369_863);
/// Greatest width of the leaf before it is scaled. The insect, which fills the
/// same key, has a room of its own.
const WIDE: f64 = 62.85;
/// Degrees the leaf lies turned by in the mouth of the filter.
const LAID: f64 = 27.886_267;
/// Units the filter gives by under a tap.
const TAP: f64 = 5.0;
/// Seconds between which the filter gives under the tap, and the second at
/// which it is back.
const TAPPED: (f64, f64, f64) = (0.4, 0.5, 0.8);
/// Offset the leaf slides by down the pocket, inside the drawing of the
/// filter, and the seconds between which it slides.
const SLIDE: ([f64; 2], f64, f64) = ([13.0, 26.0], 0.45, 0.85);
/// Seconds at which the folds start.
const FOLDING: [f64; 4] = [1.0, 1.6, 2.2, 2.8];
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
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn leaf_wrap(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    let mut scene = stage
        .scene("leaf-wrap", Duration::from_millis(4320))
        .seam(Duration::ZERO, Duration::from_millis(200))
        .instance_spec(
            fitting("filter", Placeholder::new("wrap").view("folding"), FILTER.0)
                .scale(FILTER.1)
                .role(WRAP),
        )
        .instance_spec(
            InstanceSpec::placeholder("leaf", "sample", LEAF.0)
                .fit(Fit::width(WIDE))
                .inside("filter")
                .scale(LEAF.1)
                .role(POWDER)
                .pose(PartState { rotate: LAID, ..PartState::default() }),
        )
        .instance_spec(InstanceSpec::scene("check", "check", CHECK.0).scale(CHECK.1))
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
    for ((shutting, opening), start) in FOLDS.into_iter().zip(FOLDING) {
        scene = filter::folded(scene, shutting, opening, start);
    }
    scene.step("pop", &["check"], 3.5, 3.82, Params::new()).build()
}
