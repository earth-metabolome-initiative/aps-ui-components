//! The scene of the box put in the freezer.

use core::time::Duration;

use svgoat::{BuildError, Built, Params, Registry, StandardScene, Theme};

use super::{
    GLIDE, GRAVITY, SWAY,
    cold::{chilled, flurried},
    freezer::{AWAY, DRAW, JOLT, OPEN, READING, SAMPLES, SCANNER, TILT, shaken},
};

/// Seconds at which the box draws back, slides, drops onto the shelf, is in
/// and stands level.
const SLIDING: [f64; 5] = [2.1, 2.3, 2.65, 2.85, 3.05];
/// Seconds at which the door swings back, comes round and slams.
const SHUTTING: [f64; 3] = [3.1, 3.3, 3.75];
/// Where the snowflakes stand, in the order they appear.
const FLAKES: [[f64; 2]; 3] = [[192.0, 104.0], [216.0, 158.0], [186.0, 204.0]];

/// Composes the scene of the box put in the freezer. The scanner reads the
/// display of the freezer while the box waits beside it. The box draws back,
/// slides onto its shelf and drops level. The door swings back, comes round
/// and slams, and the freezer gives under it with the box. Three snowflakes
/// then appear one after the other and drift down, and the check confirms.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `freezer`, `packed-box`,
/// `freezer-door`, `fine-bracket`, `scan-bar`, `snowflake` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn box_freeze(registry: &Registry, theme: &Theme) -> Result<Built<StandardScene>, BuildError> {
    let [draws, slides, drops, stands, level] = SLIDING;
    let [swings, comes, slams] = SHUTTING;
    let scene =
        SAMPLES.staged("box-freeze", Duration::from_millis(5500), AWAY, OPEN.0, registry, theme);
    let scene = SCANNER
        .reads(flurried(scene, FLAKES), READING.0, READING.1)
        .step(
            "tween",
            &["box"],
            draws,
            slides,
            Params::new().with("translate", [DRAW, 0.0]).with("rotate", TILT).with("easing", SWAY),
        )
        .step(
            "tween",
            &["box"],
            slides,
            stands,
            Params::new()
                .with("translate", [-AWAY[0] - DRAW, 0.0])
                .with("rotate", -2.0 * TILT)
                .with("easing", GLIDE),
        )
        .step(
            "tween",
            &["box"],
            drops,
            stands,
            Params::new().with("translate", [0.0, -AWAY[1]]).with("easing", GRAVITY),
        )
        .step(
            "tween",
            &["box"],
            stands,
            level,
            Params::new().with("rotate", TILT).with("easing", SWAY),
        )
        .step(
            "tween",
            &["door"],
            swings,
            comes,
            Params::new().with("scale", [OPEN.1 / OPEN.0, 1.0]).with("easing", SWAY),
        )
        .step(
            "tween",
            &["door"],
            comes,
            slams,
            Params::new().with("scale", [1.0 / OPEN.1, 1.0]).with("easing", GRAVITY),
        );
    chilled(shaken(scene, slams, JOLT)).build()
}
