//! The scenes of a box taken out of its freezer.

use core::time::Duration;

use svgoat::{BuildError, Built, InstanceSpec, Params, StandardScene};

use super::{
    GLIDE, SWAY, Sample, Stage,
    freezer::{AWAY, EXTRACTS, Freezer, OPEN, READING, samples, shaken},
    housing::{DRAW, JOLT, TILT},
};
use crate::displays::Displays;

/// Seconds at which the door is pulled, is at the far end of its swing and
/// rests open.
const OPENING: [f64; 3] = [2.1, 2.55, 2.75];
/// Seconds at which the box lifts and draws back, slides, is out and stands
/// level.
const SLIDING: [f64; 4] = [2.8, 3.0, 3.55, 3.75];
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([196.0, 138.0], 0.75);

/// Composes the scene `name` of `length` of the box of `freezer` taken out of
/// it, its display reading the temperature from `displays`. The scanner reads
/// the display of the freezer. The door is pulled, swings round past where it
/// rests and comes back to it, and the freezer gives under the pull with the
/// box. The box lifts off its shelf as it draws back, slides out and stands
/// level beside the freezer, and the check confirms.
fn retrieved(
    name: &str,
    freezer: &Freezer,
    length: Duration,
    displays: Displays,
    stage: Stage<'_>,
) -> Result<Built<StandardScene>, BuildError> {
    let [pulled, swung, rests] = OPENING;
    let [draws, slides, out, level] = SLIDING;
    let scanner = freezer.scanner(name, stage)?;
    let scene = scanner.placed(freezer.staged(name, length, [0.0, 0.0], 1.0, stage));
    let scene = freezer
        .shows(scene, displays, stage)
        .instance_spec(InstanceSpec::scene("check", "check", CHECK.0).scale(CHECK.1));
    let scene = scanner
        .reads(scene, READING.0, READING.1)
        .step(
            "tween",
            &["door"],
            pulled,
            swung,
            Params::new().with("scale", [OPEN.1, 1.0]).with("easing", GLIDE),
        )
        .step(
            "tween",
            &["door"],
            swung,
            rests,
            Params::new().with("scale", [OPEN.0 / OPEN.1, 1.0]).with("easing", SWAY),
        );
    shaken(scene, pulled, -JOLT)
        .step(
            "tween",
            &["box"],
            draws,
            slides,
            Params::new()
                .with("translate", [-DRAW, AWAY[1]])
                .with("rotate", -TILT)
                .with("easing", SWAY),
        )
        .step(
            "tween",
            &["box"],
            slides,
            out,
            Params::new()
                .with("translate", [AWAY[0] + DRAW, 0.0])
                .with("rotate", 2.0 * TILT)
                .with("easing", GLIDE),
        )
        .step(
            "tween",
            &["box"],
            out,
            level,
            Params::new().with("rotate", -TILT).with("easing", SWAY),
        )
        .step("pop", &["check"], 4.0, 4.32, Params::new())
        .build()
}

/// Composes the scene of the box with the tube of `sample` taken out of the
/// freezer, its display reading the temperature of the freezer from `displays`.
/// The scanner reads the display of the freezer. The door is pulled, swings
/// round past where it rests and comes back to it, and the freezer gives under
/// the pull with the box. The box lifts off its shelf as it draws back, slides
/// out and stands level beside the freezer, and the check confirms.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn box_retrieve(
    stage: Stage<'_>,
    sample: Sample,
    displays: Displays,
) -> Result<Built<StandardScene>, BuildError> {
    retrieved("box-retrieve", &samples(sample), Duration::from_millis(4820), displays, stage)
}

/// Composes the scene of the box of vials taken out of the deep freezer, its
/// display reading the temperature of the deep freezer from `displays`, on
/// every beat of [`box_retrieve`] and with a longer rest on its check.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn vial_box_retrieve(
    stage: Stage<'_>,
    displays: Displays,
) -> Result<Built<StandardScene>, BuildError> {
    let length = Duration::from_millis(5000);
    retrieved("vial-box-retrieve", &EXTRACTS, length, displays, stage)
}
