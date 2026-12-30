//! The scene of a tube taken out of the transport box.

use core::time::Duration;

use svgoat::{BuildError, Built, Params, Registry, StandardScene, Theme};

use super::{
    ARRIVE, GLIDE, SWAY, Sample, TUBE_SHARE,
    cold::jolted,
    dry_ice::{Bed, DIP, FALL, FLOOR, LEAN, LID_AWAY, LID_OVER, LYING, ROCK, TUBE, staged},
    scanner::Framing,
};

/// The frame the camera closes in on, around the tube that stands above the
/// box.
const CLOSE: Framing = Framing::on([TUBE[0], TUBE[1] - FALL], TUBE_SHARE);
/// Seconds at which the lid lifts, hovers, leaves and is gone.
const OPENING: [f64; 4] = [0.5, 0.7, 0.8, 1.2];
/// Seconds at which the tube rocks, rises, is at its highest and stands
/// upright.
const RISING: [f64; 4] = [1.2, 1.35, 1.9, 2.1];
/// Units the tube lifts by as it rocks, which keeps the edge of its cap on
/// the floor of the box.
const LIFT: f64 = 4.5;

/// Composes the scene of the tube of `sample` taken out of the transport box,
/// which holds no dry ice by then. The lid lifts off the mouth, hovers and
/// leaves by the top right, and the box comes up under the pull with what it
/// holds. The tube rocks on the edge of its cap on the floor of the box, rises
/// as it turns upright, a little past where it stands, and settles there. The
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
    sample: Sample,
) -> Result<Built<StandardScene>, BuildError> {
    let [lifts, hovers, leaves, gone] = OPENING;
    let [rocks, rises, highest, stands] = RISING;
    let scene = staged(
        "tube-retrieve",
        Duration::from_millis(5220),
        Bed::Floor,
        (0.0, LYING),
        sample,
        registry,
        theme,
    );
    let scene = CLOSE
        .placed(scene)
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
            Params::new().with("translate", [0.0, -LIFT]).with("rotate", ROCK).with("easing", SWAY),
        )
        .step(
            "tween",
            &["tube"],
            rises,
            highest,
            Params::new()
                .with("translate", [0.0, LIFT - FLOOR - FALL - LEAN.0])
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
        );
    CLOSE.closes(scene).build()
}
