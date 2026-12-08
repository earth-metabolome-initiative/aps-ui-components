//! The scene of a tube taken out of the box of dry ice.

use core::time::Duration;

use svgoat::{BuildError, Built, InstanceSpec, Params, Registry, StandardScene, Theme};

use super::{
    ARRIVE, GLIDE, SWAY, TUBE_SHARE,
    cold::jolted,
    dry_ice::{DIP, FALL, LEAN, LID_AWAY, LID_OVER, LYING, ROCK, TUBE, staged},
    scanner::{Close, Scanner},
};

/// The frame the camera closes in on, around the tube that stands above the
/// box.
const CLOSE: Close = Close::on([TUBE[0], TUBE[1] - FALL], TUBE_SHARE);
/// The scanner on the code of the tube.
const SCANNER: Scanner = CLOSE.scanner();
/// Seconds at which the lid lifts, hovers, leaves and is gone.
const OPENING: [f64; 4] = [0.5, 0.7, 0.8, 1.2];
/// Seconds at which the tube rocks, rises, is at its highest and stands
/// upright.
const RISING: [f64; 4] = [1.2, 1.35, 1.9, 2.1];
/// Seconds between which the camera closes in on the tube.
const CLOSING: (f64, f64) = (2.15, 2.85);
/// Seconds between which the scanner reads the code.
const READING: (f64, f64) = (2.9, 4.35);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (4.4, 4.72);

/// Composes the scene of a tube taken out of the box of dry ice. The lid lifts
/// off the mouth, hovers and leaves by the top right, and the box comes up
/// under the pull with what it holds. The tube rocks on the dry ice, rises as
/// it turns upright, a little past where it stands, and settles there. The
/// camera closes in on the tube, the scanner reads its code and the check
/// confirms.
///
/// The scanner and the check stand in the scene at the share of their size
/// that the camera undoes.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `box`, `loaded-tube`, `code-plate`, `box-lid`, `scan-bracket`, `scan-line`
/// and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn tube_retrieve(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    let [lifts, hovers, leaves, gone] = OPENING;
    let [rocks, rises, highest, stands] = RISING;
    let (check, scale) = CLOSE.check();
    let scene = staged("tube-retrieve", Duration::from_millis(5400), 0.0, LYING, registry, theme);
    let scene = SCANNER
        .placed(scene)
        .instance_spec(InstanceSpec::new("check", "check", check).scale(scale))
        .step(
            "tween",
            &["lid"],
            lifts,
            hovers,
            Params::new()
                .with("translate", [LID_OVER[0], 0.0])
                .with("rotate", LID_AWAY.1)
                .with("easing", GLIDE),
        )
        .step(
            "tween",
            &["lid"],
            lifts,
            hovers,
            Params::new().with("translate", [0.0, LID_OVER[1]]).with("easing", ARRIVE),
        )
        .step(
            "tween",
            &["lid"],
            leaves,
            gone,
            Params::new()
                .with("translate", [LID_AWAY.0[0] - LID_OVER[0], LID_AWAY.0[1] - LID_OVER[1]])
                .with("easing", GLIDE),
        );
    let scene = jolted(scene, &["box", "plate", "tube"], lifts, [0.0, -DIP])
        .step(
            "tween",
            &["tube"],
            rocks,
            rises,
            Params::new().with("rotate", ROCK).with("easing", SWAY),
        )
        .step(
            "tween",
            &["tube"],
            rises,
            highest,
            Params::new()
                .with("translate", [0.0, -FALL - LEAN.0])
                .with("rotate", LEAN.1 - LYING - ROCK)
                .with("easing", GLIDE),
        )
        .step(
            "tween",
            &["tube"],
            highest,
            stands,
            Params::new()
                .with("translate", [0.0, LEAN.0])
                .with("rotate", -LEAN.1)
                .with("easing", SWAY),
        )
        .step(
            "camera",
            &["tube"],
            CLOSING.0,
            CLOSING.1,
            Params::new().with("zoom", CLOSE.zoom()).with("easing", GLIDE),
        );
    SCANNER
        .reads(scene, READING.0, READING.1)
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
