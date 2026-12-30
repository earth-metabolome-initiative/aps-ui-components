//! The scenes of a box taken out of its freezer.

use core::time::Duration;

use svgoat::{BuildError, Built, InstanceSpec, Params, Registry, StandardScene, Theme};

use super::{
    GLIDE, SWAY, Sample,
    freezer::{AWAY, EXTRACTS, Freezer, OPEN, READING, SCANNER, samples, shaken},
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
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    let [pulled, swung, rests] = OPENING;
    let [draws, slides, out, level] = SLIDING;
    let scene = freezer.staged(name, length, [0.0, 0.0], 1.0, registry, theme);
    let scene = freezer
        .shows(scene, displays, registry)
        .instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1));
    let scene = SCANNER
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
/// The registry holds the standard animations of `svgoat` and the drawings
/// `freezer`, `packed-box`, `freezer-door`, `reading`, the signs of the
/// reading, `fine-bracket`, `scan-bar` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn box_retrieve(
    registry: &Registry,
    theme: &Theme,
    sample: Sample,
    displays: Displays,
) -> Result<Built<StandardScene>, BuildError> {
    retrieved(
        "box-retrieve",
        &samples(sample),
        Duration::from_millis(4820),
        displays,
        registry,
        theme,
    )
}

/// Composes the scene of the box of vials taken out of the deep freezer, its
/// display reading the temperature of the deep freezer from `displays`, on
/// every beat of [`box_retrieve`] and with a longer rest on its check.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `deep-freezer`, `shut-vial-box`, `freezer-door`, `reading`, the signs of
/// the reading, `fine-bracket`, `scan-bar` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn vial_box_retrieve(
    registry: &Registry,
    theme: &Theme,
    displays: Displays,
) -> Result<Built<StandardScene>, BuildError> {
    let length = Duration::from_millis(5000);
    retrieved("vial-box-retrieve", &EXTRACTS, length, displays, registry, theme)
}
