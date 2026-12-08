//! The scenes of the injection sequence started, one for each polarity.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{
    ARRIVE, FRAME, GLIDE, GRAVITY, SWAY, after, lcms,
    record::{Holder, Seat},
};

/// How close the camera is on the sampler, against the whole frame.
const CLOSE: f64 = 2.5;
/// Seconds between which the arm goes over the vial.
const REACHING: (f64, f64) = (0.1, 0.45);
/// Seconds between which the needle goes into the vial.
const DIPPING: (f64, f64) = (0.5, 0.75);
/// Seconds between which the needle comes back.
const LEAVING: (f64, f64) = (0.95, 1.2);
/// Seconds between which the arm goes back to its rest and the camera draws
/// back to the whole system.
const DRAWING_BACK: (f64, f64) = (1.2, 1.6);
/// Where an ion leaves the source of the mass spectrometer.
const SOURCE: [f64; 2] = [154.0, 154.0];
/// How many ions fly.
const IONS: u32 = 4;
/// The second of the first flight, the seconds from a flight to the next and
/// how many flights there are, one ion after the other.
const FLIGHTS: (f64, f64, u32) = (1.3, 0.3, 10);
/// Seconds after it leaves at which an ion is at its size, has gathered its
/// speed, starts to shrink and is in the detector.
const FLIGHT: [f64; 4] = [0.12, 0.2, 0.7, 0.8];
/// Units an ion goes while it gathers its speed, and from the source to the
/// detector.
const WAY: (f64, f64) = (7.419_023, 52.0);
/// The size at which a thing shows nothing, against its drawing.
const GONE: f64 = 0.001;
/// Where the middle of the baseline of the spectrum stands, over the mass
/// spectrometer.
const SPECTRUM: [f64; 2] = [176.0, 104.0];
/// Seconds between which the baseline spreads.
const SPREADING: (f64, f64) = (1.8, 2.1);
/// Second at which the survey spectrum rises.
const SURVEYED: f64 = 2.1;
/// Seconds after it starts at which a spectrum that rises is past its height
/// and at it.
const RISING: (f64, f64) = (0.18, 0.32);
/// The height of a spectrum at its tallest as it rises, against its drawing.
const OVER: f64 = 1.18;
/// Seconds at which the stick of the precursor swells, is at its tallest and
/// back at its height.
const PICKING: [f64; 3] = [3.0, 3.15, 3.3];
/// The height of the stick of the precursor at its tallest, against its
/// drawing.
const TALLER: f64 = 1.15;
/// Seconds between which the survey spectrum drops.
const DROPPING: (f64, f64) = (3.5, 3.7);
/// Second at which the fragment spectrum rises.
const BROKEN: f64 = 3.75;
/// Seconds a spectrum takes to show, and to hide.
const SHOWING: f64 = 0.05;
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 30.0], 0.75);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (4.9, 5.22);

/// The polarity of the method of an injection sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polarity {
    /// Positive ions.
    Positive,
    /// Negative ions.
    Negative,
}

impl Polarity {
    /// Returns the name of the polarity in a scene and in a drawing.
    const fn name(self) -> &'static str {
        match self {
            Self::Positive => "positive",
            Self::Negative => "negative",
        }
    }
}

/// Adds the step that takes `thing` to `height` times its height between the
/// seconds `span.0` and `span.1`.
fn raised<'a>(
    scene: SceneBuilder<'a>,
    thing: &str,
    span: (f64, f64),
    height: f64,
    easing: &str,
) -> SceneBuilder<'a> {
    scene.step(
        "tween",
        &[thing],
        span.0,
        span.1,
        Params::new().with("scale", [1.0, height]).with("easing", easing),
    )
}

/// Adds the steps by which `thing`, flat on the baseline, rises past its
/// height at the second `start` and settles at it.
fn rises<'a>(scene: SceneBuilder<'a>, thing: &str, start: f64) -> SceneBuilder<'a> {
    let (past, settled) = (after(start, RISING.0), after(start, RISING.1));
    let scene = raised(scene, thing, (start, past), OVER / GONE, ARRIVE);
    raised(scene, thing, (past, settled), 1.0 / OVER, SWAY)
}

/// Adds the step by which `thing` goes from the opacity `opacities.0` to the
/// opacity `opacities.1` in [`SHOWING`] seconds that end at the second
/// `shown`.
fn lit<'a>(
    scene: SceneBuilder<'a>,
    thing: &str,
    shown: f64,
    opacities: (f64, f64),
) -> SceneBuilder<'a> {
    scene.step(
        "fade",
        &[thing],
        after(shown, -SHOWING),
        shown,
        Params::new().with("from", opacities.0).with("to", opacities.1).with("easing", "linear"),
    )
}

/// Adds the steps of the flights of the ion `ion`, the first at the second
/// `starts[0]`. On each it swells and gathers speed as it leaves the source,
/// flies steadily to the detector and shrinks into it, then comes back unseen
/// for the flight that follows.
fn flies<'a>(scene: SceneBuilder<'a>, ion: &str, starts: &[f64]) -> SceneBuilder<'a> {
    let [swollen, gathered, shrinks, lands] = FLIGHT;
    let goes = |scene: SceneBuilder<'a>, span: (f64, f64), across: f64, easing: &str| {
        scene.step(
            "tween",
            &[ion],
            span.0,
            span.1,
            Params::new().with("translate", [across, 0.0]).with("easing", easing),
        )
    };
    let grows = |scene: SceneBuilder<'a>, span: (f64, f64), size: f64, easing: &str| {
        scene.step(
            "tween",
            &[ion],
            span.0,
            span.1,
            Params::new().with("scale", [size, size]).with("easing", easing),
        )
    };
    starts.iter().enumerate().fold(scene, |scene, (flight, &start)| {
        let [swollen, gathered, shrinks, lands] =
            [swollen, gathered, shrinks, lands].map(|beat| after(start, beat));
        let scene = goes(scene, (start, gathered), WAY.0, GRAVITY);
        let scene = goes(scene, (gathered, lands), WAY.1 - WAY.0, "linear");
        let scene = grows(scene, (start, swollen), 1.0 / GONE, ARRIVE);
        let scene = grows(scene, (shrinks, lands), GONE, GLIDE);
        match starts.get(flight + 1) {
            Some(&following) => goes(scene, (lands, following), -WAY.1, "linear"),
            None => scene,
        }
    })
}

/// Composes the scene of the injection sequence started in `polarity`. The
/// camera opens close on the sampler of the chromatograph, with the vials of
/// `held`. The bar comes down over the row of `injected` and the arm slides
/// over its column, the needle goes into the vial there and comes back. The
/// arm goes back to its rest while the camera draws back to the whole system.
/// Ions leave the source of the mass spectrometer one after the other, each
/// swelling and gathering speed as it leaves, flying steadily to the detector
/// and shrinking into it. The baseline of the spectrum spreads over the mass
/// spectrometer and the survey spectrum rises as the first ion lands. The
/// stick of the precursor swells once, the survey spectrum drops, the
/// fragment spectrum rises and the check confirms.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `liquid-chromatograph-rows`, `solvent-bottle`, `mass-spectrometer`,
/// `frame`, the ion of the polarity, `ion-positive` or `ion-negative`,
/// `survey-spectrum`, `precursor-stick`, `fragment-spectrum`, `spectrum-base`
/// and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn sequence_start(
    registry: &Registry,
    theme: &Theme,
    polarity: Polarity,
    held: &Holder,
    injected: Seat,
) -> Result<Built<StandardScene>, BuildError> {
    let (first, gap, flights) = FLIGHTS;
    let ions: Vec<(String, Vec<f64>)> = (0..IONS)
        .map(|ion| {
            let starts = (0..flights)
                .filter(|flight| flight % IONS == ion)
                .map(|flight| after(first, gap * f64::from(flight)))
                .collect();
            (format!("ion-{ion}"), starts)
        })
        .collect();
    let flat = PartState { scale_y: GONE, ..PartState::default() };
    let scene = SceneBuilder::new(
        format!("sequence-start-{}", polarity.name()),
        FRAME,
        Duration::from_millis(5900),
        registry,
        theme,
    )
    .seam(Duration::ZERO, Duration::from_millis(200))
    .camera("chromatograph", CLOSE)
    .instance("frame", "frame", [0.0, 0.0]);
    let scene =
        ions.iter().fold(lcms::paired(scene, lcms::chromatograph(held)), |scene, (ion, _)| {
            scene.instance_spec(
                InstanceSpec::new(ion, format!("ion-{}", polarity.name()), SOURCE)
                    .role("sample")
                    .pose(PartState { scale_x: GONE, scale_y: GONE, ..PartState::default() }),
            )
        });
    let scene = scene
        .instance_spec(InstanceSpec::new("survey", "survey-spectrum", SPECTRUM).pose(flat))
        .instance_spec(InstanceSpec::new("precursor", "precursor-stick", SPECTRUM).pose(flat))
        .instance_spec(InstanceSpec::new("fragments", "fragment-spectrum", SPECTRUM).pose(flat))
        .instance_spec(
            InstanceSpec::new("baseline", "spectrum-base", SPECTRUM)
                .pose(PartState { scale_x: GONE, ..PartState::default() }),
        )
        .instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1));
    let scene = lcms::reaches(scene, REACHING, Seat::FIRST, injected);
    let scene = lcms::dips(scene, DIPPING, LEAVING);
    let scene = lcms::reaches(scene, DRAWING_BACK, injected, Seat::FIRST).step(
        "camera",
        &["frame"],
        DRAWING_BACK.0,
        DRAWING_BACK.1,
        Params::new().with("zoom", 1.0).with("easing", GLIDE),
    );
    let scene = ions.iter().fold(scene, |scene, (ion, starts)| flies(scene, ion, starts));
    let scene = lit(scene, "baseline", after(SPREADING.0, SHOWING), (0.0, 1.0)).step(
        "tween",
        &["baseline"],
        SPREADING.0,
        SPREADING.1,
        Params::new().with("scale", [1.0 / GONE, 1.0]).with("easing", ARRIVE),
    );
    let scene = ["survey", "precursor"].into_iter().fold(scene, |scene, thing| {
        let scene = rises(lit(scene, thing, SURVEYED, (0.0, 1.0)), thing, SURVEYED);
        let scene = raised(scene, thing, DROPPING, GONE, GLIDE);
        lit(scene, thing, after(DROPPING.1, SHOWING), (1.0, 0.0))
    });
    let scene = raised(scene, "precursor", (PICKING[0], PICKING[1]), TALLER, SWAY);
    let scene = raised(scene, "precursor", (PICKING[1], PICKING[2]), 1.0 / TALLER, SWAY);
    rises(lit(scene, "fragments", BROKEN, (0.0, 1.0)), "fragments", BROKEN)
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
