//! The scene of a tube taken out of the freeze dryer.

use core::time::Duration;

use svgoat::{BuildError, Built, Params, Registry, StandardScene, Theme};

use super::{
    DRAW_BACK, GLIDE, SWAY, Sample, TUBE_SHARE,
    dryer::{AWAY, OVER, TUBE, housed, lifted, racked, timed},
    scanner::Framing,
};
use crate::displays::Displays;

/// The frame the camera closes in on, around the tube that waits beside the
/// freeze dryer.
const CLOSE: Framing = Framing::on([TUBE[0] + AWAY[0], TUBE[1] + AWAY[1]], TUBE_SHARE);
/// Second at which the chamber comes loose.
const LIFTS: f64 = 0.5;
/// Seconds between which the tube rises out of its rack.
const RISING: (f64, f64) = (0.95, 1.3);
/// Seconds at which the tube draws back, is carried, is beside the freeze
/// dryer and is level there.
const CARRYING: [f64; 4] = [1.3, 1.45, 1.95, 2.05];

/// Composes the scene of the tube of `sample` taken out of the freeze dryer.
/// The display reads the cold and the whole time of drying from `displays`. The
/// chamber comes loose, lifts off and leaves by the
/// top. The tube rises out of its rack, draws back and tilts a little, is
/// carried to where it waits beside the freeze dryer and levels there. The
/// camera closes in on the tube, the scanner reads its code and the check
/// confirms.
///
/// The scanner and the check stand in the scene at the share of their size
/// that the camera undoes.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `loaded-tube`, `tube-rack`, `dryer-chamber`, `freeze-dryer`, `reading`, the
/// signs of the readings, `scan-bracket`, `scan-line` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn tube_dried(
    registry: &Registry,
    theme: &Theme,
    sample: Sample,
    displays: Displays,
) -> Result<Built<StandardScene>, BuildError> {
    let [draws, carried, beside, level] = CARRYING;
    let scene = racked(
        "tube-dried",
        Duration::from_millis(5220),
        [0.0, 0.0],
        sample.dried(),
        registry,
        theme,
    );
    let scene = timed(housed(scene, displays, registry), "time", displays.drying, registry);
    let scene = lifted(CLOSE.placed(scene), LIFTS)
        .step(
            "tween",
            &["tube"],
            RISING.0,
            RISING.1,
            Params::new().with("translate", [0.0, -OVER]).with("easing", GLIDE),
        )
        .step(
            "tween",
            &["tube"],
            draws,
            carried,
            Params::new()
                .with("translate", [-DRAW_BACK.0, 0.0])
                .with("rotate", -DRAW_BACK.1)
                .with("easing", SWAY),
        )
        .step(
            "tween",
            &["tube"],
            carried,
            beside,
            Params::new()
                .with("translate", [AWAY[0] + DRAW_BACK.0, OVER + AWAY[1]])
                .with("rotate", 2.0 * DRAW_BACK.1)
                .with("easing", GLIDE),
        )
        .step(
            "tween",
            &["tube"],
            beside,
            level,
            Params::new().with("rotate", -DRAW_BACK.1).with("easing", SWAY),
        );
    CLOSE.closes(scene).build()
}
