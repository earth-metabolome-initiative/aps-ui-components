//! What the scenes of the freezer share, the freezer with its door, the box
//! that goes on its shelf and the scanner on its display.

use core::time::Duration;

use svgoat::{InstanceSpec, Registry, SceneBuilder, Theme, state::PartState};

use super::{FRAME, cold::jolted, scanner::Scanner};

/// Where the freezer stands.
const FREEZER: [f64; 2] = [26.0, 22.0];
/// Where the box stands in the freezer, and its size there against its
/// drawing.
const BOX: ([f64; 2], f64) = ([88.0, 82.5], 0.4167);
/// Where the hinge of the door stands.
const DOOR: [f64; 2] = [26.0, 50.0];
/// The scanner on the display of the freezer.
pub(super) const SCANNER: Scanner = Scanner {
    code: [29.0, 177.0, 71.0, 219.0],
    bracket: "fine-bracket",
    line: ("scan-bar", 1.0),
    margin: 7.0,
};
/// Seconds between which the scanner reads the display.
pub(super) const READING: (f64, f64) = (0.5, 1.95);
/// Offset from its place in the freezer at which the box stands outside it.
pub(super) const AWAY: [f64; 2] = [108.0, -4.0];
/// Units the box draws back by before it slides.
pub(super) const DRAW: f64 = 4.0;
/// Degrees the box tilts by, back as it draws back and forward as it slides.
pub(super) const TILT: f64 = 2.0;
/// Width of the open door against its drawing, seen from behind, where it
/// rests and at the far end of its swing.
pub(super) const OPEN: (f64, f64) = (-0.11, -0.2);
/// Units the freezer gives by, across, when its door is pulled or slams.
pub(super) const JOLT: f64 = 2.0;

/// Returns the scene `name` of `length` with the freezer, the box at the
/// offset `waiting` from its place on the shelf, the door at `width` of its
/// drawing and the scanner.
pub(super) fn staged<'a>(
    name: &str,
    length: Duration,
    waiting: [f64; 2],
    width: f64,
    registry: &'a Registry,
    theme: &'a Theme,
) -> SceneBuilder<'a> {
    let scene = SceneBuilder::new(name, FRAME, length, registry, theme)
        .seam(Duration::ZERO, Duration::from_millis(200))
        .instance("freezer", "freezer", FREEZER)
        .instance_spec(InstanceSpec::new("box", "packed-box", BOX.0).pose(PartState {
            translate_x: waiting[0],
            translate_y: waiting[1],
            scale_x: BOX.1,
            scale_y: BOX.1,
            ..PartState::default()
        }))
        .instance_spec(
            InstanceSpec::new("door", "freezer-door", DOOR)
                .pose(PartState { scale_x: width, ..PartState::default() }),
        );
    SCANNER.placed(scene)
}

/// Adds the steps by which the freezer, the box and the door give by `by`
/// units across at the second `struck`, and come back.
pub(super) fn shaken(mut scene: SceneBuilder<'_>, struck: f64, by: f64) -> SceneBuilder<'_> {
    for thing in ["freezer", "box", "door"] {
        scene = jolted(scene, thing, struck, [by, 0.0]);
    }
    scene
}
