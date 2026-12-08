//! The scene of the data pushed to the cloud.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
};

use super::{FRAME, GLIDE, SWAY, lcms, record::Holder, sized};

/// Where the middle of the baseline of the spectrum stands, over the mass
/// spectrometer.
const SPECTRUM: [f64; 2] = [176.0, 104.0];
/// Where the cloud stands.
const CLOUD: [f64; 2] = [166.0, 28.0];
/// Seconds between which the cloud pops.
const APPEARING: (f64, f64) = (0.4, 0.72);
/// Offset from its place at which the spectrum is behind the cloud.
const SENT: [f64; 2] = [-10.0, -70.0];
/// Seconds between which the spectrum goes to the cloud.
const SENDING: (f64, f64) = (0.9, 1.7);
/// The size of the spectrum as it reaches the cloud, against its drawing.
const KEPT: f64 = 0.3;
/// The size at which the spectrum shows nothing, against its drawing.
const GONE: f64 = 0.001;
/// Seconds at which the cloud, as it takes the spectrum in, is at its
/// largest and back at its size.
const TAKING: (f64, f64) = (1.85, 2.05);
/// The size of the cloud at its largest, against its drawing.
const SWELL: f64 = 1.14;
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 28.0], 0.75);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (2.4, 2.72);

/// Composes the scene of the data pushed to the cloud. The chromatograph
/// stands beside the mass spectrometer with the vials of `held` in its
/// sampler, and the fragment spectrum stands over the mass spectrometer. The
/// cloud pops. The spectrum leaves its place, rises behind the cloud while it
/// shrinks, and is gone. The cloud swells once as it takes the spectrum in,
/// and the check confirms.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `liquid-chromatograph-rows`, `solvent-bottle`, `mass-spectrometer`,
/// `fragment-spectrum`, `spectrum-base`, `cloud` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn data_push(
    registry: &Registry,
    theme: &Theme,
    held: &Holder,
) -> Result<Built<StandardScene>, BuildError> {
    let scene = SceneBuilder::new("data-push", FRAME, Duration::from_secs(4), registry, theme)
        .seam(Duration::ZERO, Duration::from_millis(200));
    let scene = lcms::paired(scene, lcms::chromatograph(held))
        .instance("fragments", "fragment-spectrum", SPECTRUM)
        .instance("baseline", "spectrum-base", SPECTRUM)
        .instance("cloud", "cloud", CLOUD)
        .instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1))
        .step("pop", &["cloud"], APPEARING.0, APPEARING.1, Params::new());
    let scene = ["fragments", "baseline"].into_iter().fold(scene, |scene, thing| {
        let scene = scene.step(
            "tween",
            &[thing],
            SENDING.0,
            SENDING.1,
            Params::new().with("translate", SENT).with("scale", [KEPT, KEPT]).with("easing", GLIDE),
        );
        sized(scene, thing, (SENDING.1, TAKING.0), [KEPT, GONE], GLIDE)
    });
    let scene = sized(scene, "cloud", (SENDING.1, TAKING.0), [1.0, SWELL], SWAY);
    sized(scene, "cloud", TAKING, [SWELL, 1.0], SWAY)
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
