//! The scene of the box put in the freezer.

use core::time::Duration;

use svgoat::{BuildError, Built, Registry, StandardScene, Theme};

use super::{
    cold::{chilled, flurried},
    freezer::{AWAY, OPEN, READING, SAMPLES, SCANNER, shaken},
    housing::{JOLT, shut, slams, slid_in},
};

/// Second at which the box draws back.
const STOWING: f64 = 2.1;
/// Second at which the door swings back.
const SHUTTING: f64 = 3.1;
/// Where the snowflakes stand, in the order they appear.
const FLAKES: [[f64; 2]; 3] = [[192.0, 104.0], [216.0, 158.0], [186.0, 204.0]];

/// Composes the scene of the box put in the freezer. The scanner reads the
/// display of the freezer while the box waits beside it. The box draws back,
/// slides onto its shelf and drops level. The door swings back, comes round
/// and slams, and the freezer gives under it with the box. Three snowflakes
/// then appear one after the other and drift down, and the check confirms.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `freezer`, `packed-box`,
/// `freezer-door`, `fine-bracket`, `scan-bar`, `snowflake` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn box_freeze(registry: &Registry, theme: &Theme) -> Result<Built<StandardScene>, BuildError> {
    let scene =
        SAMPLES.staged("box-freeze", Duration::from_millis(5500), AWAY, OPEN.0, registry, theme);
    let scene = SCANNER.reads(flurried(scene, FLAKES), READING.0, READING.1);
    let scene = slid_in(scene, ("box", ""), STOWING, AWAY);
    let scene = shut(scene, ("door", ""), SHUTTING, OPEN);
    chilled(shaken(scene, slams(SHUTTING), JOLT)).build()
}
