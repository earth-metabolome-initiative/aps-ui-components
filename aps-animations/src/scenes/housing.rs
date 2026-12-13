//! What the scenes share in which a thing goes into what houses it and a door
//! shuts on it. A thing or a door is named by its instance and its part, the
//! whole instance when the part is empty.

use svgoat::{Params, SceneBuilder};

use super::{GLIDE, GRAVITY, SWAY, after};

/// Units a thing draws back by before it slides.
pub(super) const DRAW: f64 = 4.0;
/// Degrees a thing tilts by, back as it draws back and forward as it slides.
pub(super) const TILT: f64 = 2.0;
/// Units what houses a thing gives by, across, when its door is pulled or
/// slams.
pub(super) const JOLT: f64 = 2.0;
/// Seconds after a thing draws back at which it slides, drops onto its place,
/// is in and stands level.
const SLIDING: [f64; 4] = [0.2, 0.55, 0.75, 0.95];
/// Seconds after a door swings back at which it comes round.
const ROUND: f64 = 0.2;
/// Seconds after a door swings back at which it slams.
const SLAM: f64 = 0.65;

/// Returns the second at which a door slams that swings back at the second
/// `swings`.
pub(super) fn slams(swings: f64) -> f64 {
    after(swings, SLAM)
}

/// Adds the steps by which a thing goes in that waits at the offset `away`
/// to the right of its place. It draws back and tilts at the second `draws`,
/// slides onto its place, drops onto it and stands level.
pub(super) fn slid_in<'a>(
    scene: SceneBuilder<'a>,
    (thing, part): (&str, &str),
    draws: f64,
    away: [f64; 2],
) -> SceneBuilder<'a> {
    let [slides, drops, stands, level] = SLIDING.map(|beat| after(draws, beat));
    let moved = || Params::new().with("part", part);
    scene
        .step(
            "tween",
            &[thing],
            draws,
            slides,
            moved().with("translate", [DRAW, 0.0]).with("rotate", TILT).with("easing", SWAY),
        )
        .step(
            "tween",
            &[thing],
            slides,
            stands,
            moved()
                .with("translate", [-away[0] - DRAW, 0.0])
                .with("rotate", -2.0 * TILT)
                .with("easing", GLIDE),
        )
        .step(
            "tween",
            &[thing],
            drops,
            stands,
            moved().with("translate", [0.0, -away[1]]).with("easing", GRAVITY),
        )
        .step("tween", &[thing], stands, level, moved().with("rotate", TILT).with("easing", SWAY))
}

/// Adds the steps by which a door shuts that stands open at `open.0` of its
/// width, seen from behind. It swings back to `open.1` of its width at the
/// second `swings`, comes round and slams at the second [`slams`] returns.
pub(super) fn shut<'a>(
    scene: SceneBuilder<'a>,
    (thing, part): (&str, &str),
    swings: f64,
    open: (f64, f64),
) -> SceneBuilder<'a> {
    let (comes, shuts) = (after(swings, ROUND), slams(swings));
    let moved = || Params::new().with("part", part);
    scene
        .step(
            "tween",
            &[thing],
            swings,
            comes,
            moved().with("scale", [open.1 / open.0, 1.0]).with("easing", SWAY),
        )
        .step(
            "tween",
            &[thing],
            comes,
            shuts,
            moved().with("scale", [1.0 / open.1, 1.0]).with("easing", GRAVITY),
        )
}
