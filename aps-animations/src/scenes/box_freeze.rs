//! The scenes of a box put in its freezer.

use core::time::Duration;

use svgoat::{BuildError, Built, Params, Registry, SceneBuilder, StandardScene, Theme};

use super::{
    ARRIVE, GRAVITY, Sample, after,
    cold::{chilled_after, flurried},
    extract_store::WIDE,
    freezer::{AWAY, Freezer, OPEN, READING, SCANNER, STOWED, samples, shaken},
    housing::{JOLT, shut, slams, slid_in},
};
use crate::displays::Displays;

/// Second at which the box draws back.
const STOWING: f64 = 2.1;
/// Second at which the door swings back.
const SHUTTING: f64 = 3.1;
/// Where the snowflakes stand, in the order they appear.
const FLAKES: [[f64; 2]; 3] = [[192.0, 104.0], [216.0, 158.0], [186.0, 204.0]];
/// Seconds at which the camera starts to draw back from the box of vials,
/// turns to the freezer and holds the frame of the freezer.
const DRAWING: [f64; 3] = [0.4, 0.9, 1.3];
/// Size the camera shows the box at when it turns to the freezer, the side
/// of the freezer in its frame by then.
const WIDER: f64 = 1.8;
/// Seconds the beats of the box of vials come after those of the box of
/// tubes, the camera drawn back by the first of them.
const LATER: f64 = 0.95;

/// Returns the scene `name` of `length` of the box of `freezer` put in it,
/// its display reading the temperature from `displays`, each beat `later`
/// seconds after [`box_freeze`] has it. The scanner reads the display of the
/// freezer while the box waits beside it. The box draws
/// back, slides onto its shelf and drops level. The door swings back, comes
/// round and slams, and the freezer gives under it with the box. Three
/// snowflakes then appear one after the other and drift down, and the check
/// confirms.
fn frozen<'a>(
    name: &str,
    freezer: &Freezer,
    length: Duration,
    later: f64,
    displays: Displays,
    registry: &'a Registry,
    theme: &'a Theme,
) -> SceneBuilder<'a> {
    let [reads, read, stows, shuts] =
        [READING.0, READING.1, STOWING, SHUTTING].map(|beat| after(beat, later));
    let scene = freezer.staged(name, length, AWAY, OPEN.0, registry, theme);
    let scene = freezer.shows(scene, displays, registry);
    let scene = SCANNER.reads(flurried(scene, FLAKES), reads, read);
    let scene = slid_in(scene, ("box", ""), stows, AWAY);
    let scene = shut(scene, ("door", ""), shuts, OPEN);
    chilled_after(shaken(scene, slams(shuts), JOLT), later)
}

/// Composes the scene of the box with the tube of `sample` put in the freezer,
/// its display reading the temperature of the freezer from `displays`. The
/// scanner reads the display of the freezer while the box waits beside it. The
/// box draws back, slides onto its shelf and drops level. The door swings back,
/// comes round and slams, and the freezer gives under it with the box. Three
/// snowflakes then appear one after the other and drift down, and the check
/// confirms.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `freezer`, `packed-box`,
/// `freezer-door`, `reading`, the signs of the reading, `fine-bracket`,
/// `scan-bar`, `snowflake` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn box_freeze(
    registry: &Registry,
    theme: &Theme,
    sample: Sample,
    displays: Displays,
) -> Result<Built<StandardScene>, BuildError> {
    frozen(
        "box-freeze",
        &samples(sample),
        Duration::from_millis(5500),
        0.0,
        displays,
        registry,
        theme,
    )
    .build()
}

/// Composes the scene of the box of vials put in the deep freezer, its
/// display reading the temperature of the deep freezer from `displays`. The
/// camera opens close on the shut box as `extract-store` leaves it, and draws
/// back to the frame that holds the freezer, the box beside it. From there the
/// scene plays every beat of [`box_freeze`].
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `deep-freezer`, `packed-vial-box`,
/// `freezer-door`, `frame`, `reading`, the signs of the reading,
/// `fine-bracket`, `scan-bar`, `snowflake` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn vial_box_freeze(
    registry: &Registry,
    theme: &Theme,
    displays: Displays,
) -> Result<Built<StandardScene>, BuildError> {
    let [draws, turns, holds] = DRAWING;
    let length = Duration::from_millis(6450);
    frozen("vial-box-freeze", &STOWED, length, LATER, displays, registry, theme)
        .instance("frame", "frame", [0.0, 0.0])
        .camera("box", STOWED.close() * WIDE)
        .step(
            "camera",
            &["box"],
            draws,
            turns,
            Params::new().with("zoom", WIDER).with("easing", GRAVITY),
        )
        .step(
            "camera",
            &["frame"],
            turns,
            holds,
            Params::new().with("zoom", 1.0).with("easing", ARRIVE),
        )
        .build()
}
