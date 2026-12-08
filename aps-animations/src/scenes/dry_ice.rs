//! What the scenes of the box of dry ice share, the box with its code plate,
//! the tube that lies in it and the lid.

use core::time::Duration;

use svgoat::{InstanceSpec, Registry, SceneBuilder, Theme, state::PartState};

use super::FRAME;

/// Where the mouth of the box stands, and the scale of the box.
const BOX: ([f64; 2], f64) = ([102.3, 121.6], 1.2);
/// Where the code plate stands on the face of the box.
const PLATE: [f64; 2] = [42.3, 140.8];
/// Where the tube lies in the box, and its scale.
pub(super) const TUBE: ([f64; 2], f64) = ([120.0, 162.4], 0.48);
/// Units from where the tube stands upright above the box down to where it
/// lies.
pub(super) const FALL: f64 = 105.76;
/// Units above where it stands that the tube is at, and degrees it leans back
/// by, between standing and tipping over.
pub(super) const LEAN: (f64, f64) = (5.0, -6.0);
/// Degrees the tube is turned by where it lies.
pub(super) const LYING: f64 = 90.0;
/// Degrees the tube rocks by on the dry ice.
pub(super) const ROCK: f64 = 6.0;
/// Offset from its seat at which the lid stands outside the frame, and the
/// degrees it is turned by there.
pub(super) const LID_AWAY: ([f64; 2], f64) = ([170.0, -170.0], -12.0);
/// Offset from its seat at which the lid hovers.
pub(super) const LID_OVER: [f64; 2] = [14.4, -36.0];
/// Units the box gives by under what lands on it or pulls at it.
pub(super) const DIP: f64 = 2.0;

/// Returns the scene `name` of `length` with the box, the tube `above` units
/// over where it lies and turned by `turned` degrees, the code plate and the
/// lid.
///
/// The tube and the code plate stand beside the box, since the tube lies in
/// front of the dry ice and behind the plate, so each gives by steps of its
/// own.
pub(super) fn staged<'a>(
    name: &str,
    length: Duration,
    above: f64,
    turned: f64,
    registry: &'a Registry,
    theme: &'a Theme,
) -> SceneBuilder<'a> {
    SceneBuilder::new(name, FRAME, length, registry, theme)
        .seam(Duration::ZERO, Duration::from_millis(200))
        .instance_spec(
            InstanceSpec::new("box", "box", BOX.0).scale(BOX.1).part_role("wall", "accent"),
        )
        .instance_spec(
            InstanceSpec::new("tube", "loaded-tube", TUBE.0)
                .scale(TUBE.1)
                .role("second")
                .part_role("packet", "accent")
                .pose(PartState { translate_y: -above, rotate: turned, ..PartState::default() }),
        )
        .instance_spec(InstanceSpec::new("plate", "code-plate", PLATE).scale(BOX.1).role("accent"))
        .instance_spec(InstanceSpec::new("lid", "box-lid", BOX.0).scale(BOX.1).role("accent"))
}
