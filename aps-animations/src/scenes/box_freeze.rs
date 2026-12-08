//! The scene of the box put in the freezer.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{
    FRAME, GLIDE, GRAVITY, SWAY,
    cold::{chilled, flurried, jolted},
    scanner::Scanner,
};

/// Where the freezer stands.
const FREEZER: [f64; 2] = [26.0, 22.0];
/// The scanner on the display of the freezer.
const SCANNER: Scanner = Scanner {
    code: [29.0, 177.0, 71.0, 219.0],
    bracket: "fine-bracket",
    line: ("scan-bar", 1.0),
    margin: 7.0,
};
/// Seconds between which the scanner reads the display.
const READING: (f64, f64) = (0.5, 1.95);
/// Where the box stands in the freezer, and its size there against its
/// drawing.
const BOX: ([f64; 2], f64) = ([88.0, 82.5], 0.4167);
/// Offset from its place in the freezer at which the box waits.
const AWAY: [f64; 2] = [108.0, -4.0];
/// Units the box draws back by before it slides in.
const DRAW: f64 = 4.0;
/// Degrees the box tilts by, back as it draws back and forward as it slides.
const TILT: f64 = 2.0;
/// Seconds at which the box draws back, slides, drops onto the shelf, is in
/// and stands level.
const SLIDING: [f64; 5] = [2.1, 2.3, 2.65, 2.85, 3.05];
/// Where the hinge of the door stands.
const DOOR: [f64; 2] = [26.0, 50.0];
/// Width of the open door against its drawing, seen from behind, as it waits
/// and once it has swung back.
const OPEN: (f64, f64) = (-0.11, -0.2);
/// Seconds at which the door swings back, comes round and slams.
const SHUTTING: [f64; 3] = [3.1, 3.3, 3.75];
/// Units the freezer gives by, across, when the door slams.
const JOLT: f64 = 2.0;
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
        SceneBuilder::new("box-freeze", FRAME, Duration::from_millis(5500), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .instance("freezer", "freezer", FREEZER)
            .instance_spec(InstanceSpec::new("box", "packed-box", BOX.0).pose(PartState {
                translate_x: AWAY[0],
                translate_y: AWAY[1],
                scale_x: BOX.1,
                scale_y: BOX.1,
                ..PartState::default()
            }))
            .instance_spec(
                InstanceSpec::new("door", "freezer-door", DOOR)
                    .pose(PartState { scale_x: OPEN.0, ..PartState::default() }),
            );
    let mut scene = SCANNER
        .reads(flurried(SCANNER.placed(scene), FLAKES), READING.0, READING.1)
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
    for thing in ["freezer", "box", "door"] {
        scene = jolted(scene, thing, slams, [JOLT, 0.0]);
    }
    chilled(scene).build()
}
