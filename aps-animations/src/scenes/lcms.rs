//! What the scenes of the LC-MS system share, the chromatograph beside the
//! mass spectrometer.

use svgoat::{InstanceSpec, SceneBuilder};

/// Where the chromatograph stands beside the mass spectrometer.
const CHROMATOGRAPH: [f64; 2] = [16.0, 58.0];
/// Where the mass spectrometer stands.
const SPECTROMETER: [f64; 2] = [122.0, 120.0];

/// Returns the chromatograph `chromatograph` where it stands beside the mass
/// spectrometer.
pub(super) fn chromatograph() -> InstanceSpec {
    InstanceSpec::new("chromatograph", "liquid-chromatograph", CHROMATOGRAPH)
}

/// Adds `chromatograph` and the mass spectrometer `spectrometer` beside it.
pub(super) fn paired(scene: SceneBuilder<'_>, chromatograph: InstanceSpec) -> SceneBuilder<'_> {
    scene.instance_spec(chromatograph).instance("spectrometer", "mass-spectrometer", SPECTROMETER)
}
