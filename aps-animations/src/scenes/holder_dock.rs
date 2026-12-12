//! The scene of the holder set back in the chromatograph.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{
    FRAME,
    cold::jolted,
    housing::{JOLT, shut, slams, slid_in},
    lcms,
    record::{Holder, Solvents},
};

/// Offset from its place under the arm at which the holder waits.
const AWAY: [f64; 2] = [88.0, -4.0];
/// Width of the open door against its drawing, seen from behind, where it
/// waits and at the far end of its swing.
const OPEN: (f64, f64) = (-0.6, -0.7);
/// Second at which the holder draws back.
const DOCKING: f64 = 0.6;
/// Second at which the door swings back.
const SHUTTING: f64 = 1.6;
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([206.0, 40.0], 0.75);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (2.85, 3.17);

/// Composes the scene of the holder set back in the chromatograph. The
/// chromatograph stands alone, its door open and the holder beside it with
/// the vials of `held`, and its bottles as full as `solvents` says. The
/// holder draws back, slides onto its place under the arm and drops level.
/// The door swings back, comes round and slams, the chromatograph gives under
/// it with the solvent of its bottles, and the check confirms.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `liquid-chromatograph-rows`, `solvent-bottle` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn holder_dock(
    registry: &Registry,
    theme: &Theme,
    held: &Holder,
    solvents: Solvents,
) -> Result<Built<StandardScene>, BuildError> {
    let waiting = lcms::alone(held)
        .part(
            "holder",
            PartState { translate_x: AWAY[0], translate_y: AWAY[1], ..PartState::default() },
        )
        .part("door", PartState { scale_x: OPEN.0, ..PartState::default() });
    let scene = SceneBuilder::new("holder-dock", FRAME, Duration::from_secs(4), registry, theme)
        .seam(Duration::ZERO, Duration::from_millis(200));
    let scene = lcms::stood(scene, waiting, solvents)
        .instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1));
    let scene = slid_in(scene, ("chromatograph", "holder"), DOCKING, AWAY);
    let scene = shut(scene, ("chromatograph", "door"), SHUTTING, OPEN);
    jolted(scene, &["chromatograph"], slams(SHUTTING), [JOLT, 0.0])
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
