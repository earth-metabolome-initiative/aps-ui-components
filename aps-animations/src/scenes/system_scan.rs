//! The scene of the code of the LC-MS system read.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{
    FRAME, lcms,
    record::{Holder, Solvents},
    scanner::Scanner,
};

/// The scanner on the code plate of the chromatograph.
const SCANNER: Scanner = Scanner {
    code: [17.0, 171.0, 59.0, 213.0],
    bracket: ("fine-bracket", 1.0),
    line: ("scan-bar", 1.0),
    margin: 7.0,
};
/// Seconds between which the scanner reads the code.
const READING: (f64, f64) = (0.7, 2.15);
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([176.0, 76.0], 0.75);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (2.4, 2.72);

/// Composes the scene of the code of the LC-MS system read. The chromatograph
/// stands beside the mass spectrometer, its sampler empty and its bottles as
/// full as `solvents` says. The scanner reads
/// the code plate of the chromatograph and the check confirms.
///
/// The part `holder` of the chromatograph is hidden.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `liquid-chromatograph-rows`, `solvent-bottle`, `mass-spectrometer`,
/// `fine-bracket`, `scan-bar` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn system_scan(
    registry: &Registry,
    theme: &Theme,
    solvents: Solvents,
) -> Result<Built<StandardScene>, BuildError> {
    let empty = lcms::chromatograph(&Holder::default())
        .part("holder", PartState { opacity: 0.0, ..PartState::default() });
    let scene = SceneBuilder::new("system-scan", FRAME, Duration::from_secs(4), registry, theme)
        .seam(Duration::ZERO, Duration::from_millis(200));
    let scene = SCANNER
        .placed(lcms::paired(scene, empty, solvents))
        .instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1));
    SCANNER
        .reads(scene, READING.0, READING.1)
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
