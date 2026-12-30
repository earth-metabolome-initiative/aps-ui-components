//! The scene of the extract weighed in its vial.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
};

use super::{
    FRAME, GLIDE, SWAY, Sample,
    balance::{self, CHECK, LOADED, PAN, SCANNER},
    extract_take::{self, EXTRACT, RACK},
};

/// Units across from the frame that shows the bench to the close shot of the
/// balance, far enough for neither frame to show the rack of the other.
const APART: f64 = 220.0;
/// Where the middle of the foot of the rack stands on the bench, beside the
/// balance.
const BENCH: [f64; 2] = [RACK[0] - APART, RACK[1]];
/// Where the foot of the vial hangs in its seat on the bench.
const SEATED: [f64; 2] = [EXTRACT[0] - APART, EXTRACT[1]];
/// Where the middle of the foot of the rack stands on the loaded pan.
pub(super) const PANNED: [f64; 2] = [PAN[0], PAN[1] + LOADED];
/// Where the foot of the vial hangs in the rack on the pan, as high over the
/// foot of that rack as it hangs over the foot of the rack on the bench.
pub(super) const WEIGHED: [f64; 2] = [PANNED[0], PANNED[1] + EXTRACT[1] - RACK[1]];
/// Share of its depth the vial is full to as `extract-take` ends.
pub(super) const GIVEN: f64 = 0.3667;
/// Units above where it hangs in the rack on the pan that the vial waits at,
/// the tip of its foot over the upper plate of the rack and its cap under
/// the top of the frame.
pub(super) const OVER: f64 = 57.5;
/// Units the vial rises by while it is carried, the camera with it, which
/// shows the balance that much above its close shot while the vial waits.
pub(super) const RAISED: f64 = 20.0;

/// Seconds between which the vial rises out of its seat.
const RISING: (f64, f64) = (0.4, 0.85);
/// Seconds between which the rising vial comes to the middle of the frame,
/// the tip of its foot out of the rack by then.
const CENTRING: (f64, f64) = (0.6, 0.85);
/// Seconds between which the vial is carried to above the rack on the pan,
/// the camera with it.
const CARRYING: (f64, f64) = (0.85, 1.95);
/// Seconds between which the carried vial rises to the height it waits at,
/// which it reaches before it is over the rack on the pan.
const LIFTING: (f64, f64) = (0.85, 1.5);
/// Seconds between which the scanner reads the code of the balance.
const READING: (f64, f64) = (2.1, 3.55);
/// Seconds between which the vial comes down into the rack, the camera with
/// it.
const LOWERING: (f64, f64) = (3.6, 4.1);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (4.8, 5.12);

/// Adds the step by which the vial moves by `way` between the seconds of
/// `span` on the curve `easing`.
fn moved<'a>(
    scene: SceneBuilder<'a>,
    way: [f64; 2],
    span: (f64, f64),
    easing: &str,
) -> SceneBuilder<'a> {
    scene.step(
        "tween",
        &["extract-vial"],
        span.0,
        span.1,
        Params::new().with("translate", way).with("easing", easing),
    )
}

/// Adds the steps by which the vial rises out of its seat on the bench until
/// its cap stands under the top of the frame, comes to the middle of the
/// frame on the way, and is carried to above the rack on the pan, rising to
/// where it waits. The camera follows it from the bench, which keeps the
/// vial where it is in the frame.
fn carried(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [across, up] = [WEIGHED[0] - SEATED[0], WEIGHED[1] - OVER - SEATED[1]];
    let scene = moved(scene, [0.0, up + RAISED], RISING, GLIDE);
    let scene = moved(scene, [across - APART, 0.0], CENTRING, SWAY);
    let scene = moved(scene, [APART, 0.0], CARRYING, GLIDE);
    moved(scene, [0.0, -RAISED], LIFTING, GLIDE).step(
        "camera",
        &["extract-vial"],
        CARRYING.0,
        CARRYING.1,
        Params::new().with("follow", true),
    )
}

/// Composes the scene of the extract weighed in its vial. The camera opens on
/// the bench as `extract-take` leaves it, the shut extract vial in the left
/// seat of its rack. The vial rises out of its seat and is carried to the
/// balance, the camera with it, to wait above the rack that stands on the
/// pan. The scanner reads the code of the balance. The vial comes down into
/// the rack while the camera comes down to the close shot of the balance. The
/// pan gives under the vial while the display swings and settles, and the
/// check confirms.
///
/// The vial is drawn under both racks, whose upper plates show over it.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `balance-pan`, `balance`,
/// `balance-level`, `balance-wave`, `extract-vial`, `extract-cap`,
/// `extract-strap`, `pair-rack`, `pan-rack`, `fine-bracket`, `scan-bar` and
/// `check`. The theme holds the role `bloom`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn extract_weigh(
    registry: &Registry,
    theme: &Theme,
    sample: Sample,
) -> Result<Built<StandardScene>, BuildError> {
    let scene =
        SceneBuilder::new("extract-weigh", FRAME, Duration::from_millis(5620), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .camera("bench-rack", 1.0);
    let scene = extract_take::capped(balance::weighing(scene, LOADED), sample, SEATED, GIVEN, true)
        .instance("bench-rack", "pair-rack", BENCH)
        .instance("rack", "pan-rack", PANNED);
    let scene = SCANNER
        .placed(scene)
        .instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1));
    let scene = SCANNER.reads(carried(scene), READING.0, READING.1);
    let scene = moved(scene, [0.0, OVER], LOWERING, SWAY).step(
        "camera",
        &["balance"],
        LOWERING.0,
        LOWERING.1,
        Params::new().with("easing", GLIDE),
    );
    balance::weighed(scene, &["rack", "extract-vial"], LOADED, LOWERING.1)
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
