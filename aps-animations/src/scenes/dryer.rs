//! What the scenes of the freeze dryer share, the tube and its rack, the
//! chamber, the base and the readings on its display.

use core::time::Duration;

use svgoat::{
    AnchorPoint, BuildError, InstanceSpec, Params, Placeholder, SceneBuilder, state::PartState,
};

use super::{ARRIVE, GRAVITY, Stage, capped_tube, fitting, reading::read_out};
use crate::displays::{Displays, Hours};

/// Where the base of the freeze dryer stands.
pub(super) const BASE: [f64; 2] = [26.0, 152.0];
/// Units above the mouth of the chamber that the middle of the tube stands at
/// in its rack.
const HELD: f64 = 54.64;
/// Offset from its rack at which the tube waits beside the freeze dryer.
pub(super) const AWAY: [f64; 2] = [102.0, -16.0];
/// Units above where it stands in its rack that the tube clears the rack at.
pub(super) const OVER: f64 = 50.0;
/// Units the chamber comes loose by, upwards.
const LOOSE: f64 = 12.0;
/// Units above its seat at which the chamber is outside the frame.
pub(super) const GONE: f64 = 165.0;
/// Seconds the chamber takes to come loose, and to be outside the frame.
const LIFTING: (f64, f64) = (0.15, 0.6);

/// Returns where the middle of the mouth of the chamber lies from the top left
/// corner of the base, for the scene `scene`.
///
/// # Errors
/// [`BuildError`] when no drawing fills the freeze dryer, or the drawing lacks
/// its mouth.
pub(super) fn mouth(stage: Stage<'_>, scene: &str) -> Result<[f64; 2], BuildError> {
    stage.reach(scene, "dryer", ["origin", "mouth"])
}

/// Returns where the middle of the tube stands in its rack, for the scene
/// `scene`.
///
/// # Errors
/// [`BuildError`] when no drawing fills the freeze dryer, or the drawing lacks
/// its mouth.
pub(super) fn seat(stage: Stage<'_>, scene: &str) -> Result<[f64; 2], BuildError> {
    let [across, down] = mouth(stage, scene)?;
    Ok([BASE[0] + across, BASE[1] + down - HELD])
}

/// Returns the scene `name` of `length` with the tube at the offset `away`
/// from where it stands in its rack, `held` in it, and the rack.
///
/// # Errors
/// [`BuildError`] when no drawing fills the freeze dryer, or the drawing lacks
/// its mouth.
pub(super) fn racked<'a>(
    name: &str,
    length: Duration,
    away: [f64; 2],
    held: impl IntoIterator<Item = InstanceSpec>,
    stage: Stage<'a>,
) -> Result<SceneBuilder<'a>, BuildError> {
    let scene = stage
        .scene(name, length)
        .seam(Duration::ZERO, Duration::from_millis(200))
        .instance_spec(capped_tube(seat(stage, name)?).pose(PartState {
            translate_x: away[0],
            translate_y: away[1],
            ..PartState::default()
        }));
    Ok(held.into_iter().fold(scene, SceneBuilder::instance_spec).instance_spec(fitting(
        "rack",
        Placeholder::new("dryer").part("rack"),
        AnchorPoint::new("dryer", "mouth"),
    )))
}

/// Adds the chamber and the base of the freeze dryer over what the scene
/// holds, its display reading the cold from `displays`. The tube keeps its
/// size, so a drawing whose chamber is lower than the tube does not cover it.
pub(super) fn housed<'a>(
    scene: SceneBuilder<'a>,
    displays: Displays,
    stage: Stage<'_>,
) -> SceneBuilder<'a> {
    let scene = scene
        .instance_spec(fitting(
            "chamber",
            Placeholder::new("dryer").part("chamber"),
            AnchorPoint::new("dryer", "mouth"),
        ))
        .instance_spec(fitting("dryer", Placeholder::new("dryer").part("body"), BASE));
    read_out(scene, "cold", displays.dryer_cold, ("dryer", "cold"), stage)
}

/// Adds the reading `id` of the time `hours` under the cold on the display
/// of the freeze dryer.
pub(super) fn timed<'a>(
    scene: SceneBuilder<'a>,
    id: &str,
    hours: Hours,
    stage: Stage<'_>,
) -> SceneBuilder<'a> {
    read_out(scene, id, hours, ("dryer", "time"), stage)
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
