//! What the scenes of the freeze dryer share, the tube and its rack, the
//! chamber, the base and the readings of the time on its display.

use core::time::Duration;

use svgoat::{Params, Registry, SceneBuilder, Theme, state::PartState};

use super::{ARRIVE, FRAME, GRAVITY, loaded_tube};

/// Where the mouth of the freeze dryer stands, on which the rack and the
/// chamber sit.
const MOUTH: [f64; 2] = [106.0, 152.0];
/// Where the base of the freeze dryer stands.
const BASE: [f64; 2] = [26.0, 152.0];
/// Where the middle of the tube stands in its rack.
pub(super) const TUBE: [f64; 2] = [106.0, 97.36];
/// Offset from its rack at which the tube waits beside the freeze dryer.
pub(super) const AWAY: [f64; 2] = [102.0, -16.0];
/// Units the tube draws back by and degrees it tilts by before it is carried.
pub(super) const BACK: (f64, f64) = (4.0, 3.0);
/// Units above where it stands in its rack that the tube clears the rack at.
pub(super) const OVER: f64 = 50.0;
/// Units the chamber comes loose by, upwards.
const LOOSE: f64 = 12.0;
/// Units above its seat at which the chamber is outside the frame.
pub(super) const GONE: f64 = 165.0;
/// Seconds the chamber takes to come loose, and to be outside the frame.
const LIFTING: (f64, f64) = (0.15, 0.6);
/// The readings of the time in the order the display counts through them, each
/// by its drawing and where its middle stands.
pub(super) const TIMES: [(&str, [f64; 2]); 5] = [
    ("time-0h", [121.31, 195.0]),
    ("time-6h", [121.31, 195.0]),
    ("time-12h", [125.44, 195.0]),
    ("time-18h", [125.44, 195.0]),
    ("time-24h", [127.4, 195.0]),
];

/// Returns the scene `name` of `length` with the tube at the offset `away`
/// from where it stands in its rack, and the rack.
pub(super) fn racked<'a>(
    name: &str,
    length: Duration,
    away: [f64; 2],
    registry: &'a Registry,
    theme: &'a Theme,
) -> SceneBuilder<'a> {
    SceneBuilder::new(name, FRAME, length, registry, theme)
        .seam(Duration::ZERO, Duration::from_millis(200))
        .instance_spec(loaded_tube(TUBE).pose(PartState {
            translate_x: away[0],
            translate_y: away[1],
            ..PartState::default()
        }))
        .instance("rack", "tube-rack", MOUTH)
}

/// Adds the chamber and the base of the freeze dryer over what the scene
/// holds.
pub(super) fn housed(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    scene.instance("chamber", "dryer-chamber", MOUTH).instance("dryer", "freeze-dryer", BASE)
}

/// Adds the steps by which the chamber comes loose at the second `start`,
/// lifts off and leaves by the top.
pub(super) fn lifted(scene: SceneBuilder<'_>, start: f64) -> SceneBuilder<'_> {
    let (loose, left) = (start + LIFTING.0, start + LIFTING.1);
    scene
        .step(
            "tween",
            &["chamber"],
            start,
            loose,
            Params::new().with("translate", [0.0, -LOOSE]).with("easing", ARRIVE),
        )
        .step(
            "tween",
            &["chamber"],
            loose,
            left,
            Params::new().with("translate", [0.0, LOOSE - GONE]).with("easing", GRAVITY),
        )
}
