//! The scene of the grinding vial clamped in the mill.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{
    ARRIVE, FRAME, GLIDE, GRAVITY, SWAY, Sample,
    balance::{self, BESIDE, LOADED, PAN},
    balls_drop,
    cold::jolted,
    scanner::Scanner,
    vial::{self, FOOT, HINGE, SHARE, held},
};

/// Where the middle of the top of the plate of the mill stands, as far to the
/// left of the balance as a camera travels from it.
pub(super) const PLATE: [f64; 2] = [PAN[0] - BESIDE, PAN[1]];
/// Where the top left corner of the base of the mill stands.
pub(super) const BASE: [f64; 2] = [PLATE[0] - 76.0, PLATE[1] + 28.0];
/// The scanner on the code plate of the mill, as large as the one on the code
/// of the balance. Its brackets stand 9 units outside the plate.
const SCANNER: Scanner = Scanner {
    code: [BASE[0] + 35.0, BASE[1] + 3.0, BASE[0] + 79.0, BASE[1] + 47.0],
    bracket: ("fine-bracket", 1.0),
    line: ("scan-bar", 18.0 / 17.0),
    margin: 7.0,
};
/// Units above the plate that the lower edge of the bar lies at on the cap of
/// the vial, one unit into the cap.
pub(super) const CLAMPS: f64 = 105.24;
/// Units above where it lies on the cap that the bar waits at, outside the
/// frame.
pub(super) const RAISED: f64 = 56.0;
/// Units above the base at which the hood is outside the frame, and at which
/// it hovers before it comes down.
pub(super) const LIFTED: (f64, f64) = (180.0, 30.0);
/// Units the vial rises by out of the rack of the balance, which takes its
/// foot over the posts of the rack of the mill.
const LIFT: f64 = 108.0;
/// Units above its seat that the vial hovers at while the code is read.
const OVER: f64 = 24.0;
/// Units the plate gives by under the vial, the plate under the bar and the
/// mill under the hood.
const GIVES: [f64; 3] = [2.0, 1.0, 2.0];

/// Seconds between which the camera draws back to the balance.
const DRAWING_BACK: (f64, f64) = (0.4, 1.3);
/// Seconds between which the vial rises out of the rack of the balance.
const LIFTING: (f64, f64) = (0.8, 1.4);
/// Seconds at which the vial is above the mill and hovers over its seat.
const ARRIVING: (f64, f64) = (2.3, 2.75);
/// Seconds between which the scanner reads the code of the mill.
const READING: (f64, f64) = (2.85, 4.3);
/// Seconds between which the vial drops into its seat.
const SEATING: (f64, f64) = (4.35, 4.55);
/// Seconds between which the bar comes down onto the cap.
const BARRING: (f64, f64) = (5.0, 5.3);
/// Seconds at which the hood comes back, hovers, comes down and is seated.
const SHUTTING: [f64; 4] = [5.75, 6.15, 6.25, 6.5];
/// Seconds between which the camera closes in on the vial.
const CLOSING: (f64, f64) = (7.0, 7.9);

/// Returns `drawing` of the mill as `id` at `place`, `raised` units above it.
pub(super) fn raised(id: &str, drawing: &str, place: [f64; 2], raised: f64) -> InstanceSpec {
    InstanceSpec::new(id, drawing, place)
        .pose(PartState { translate_y: -raised, ..PartState::default() })
}

/// Adds the balance, the open mill with its hood outside the frame, the rack
/// on the pan with the shut vial and what it holds, the bar outside the frame
/// and the scanner. The strap and the cap ride the vial.
fn staged(scene: SceneBuilder<'_>, sample: Sample) -> SceneBuilder<'_> {
    let scene = balance::level(scene, LOADED)
        .instance_spec(raised("hood", "mill-hood", [PLATE[0], BASE[1]], LIFTED.0))
        .instance("mill", "mill", BASE)
        .instance("plate", "mill-plate", PLATE)
        .instance("mill-rack", "mill-rack", PLATE);
    let scene = balls_drop::settled(vial::hanging(scene, "vial-body"), sample)
        .instance_spec(
            InstanceSpec::new("strap-shut", "vial-strap-shut", held(FOOT))
                .attach("vial", "origin")
                .strokes_follow_size(),
        )
        .instance_spec(
            InstanceSpec::new("cap", "vial-cap", held(HINGE))
                .attach("vial", "origin")
                .strokes_follow_size(),
        )
        .instance_spec(raised("bar", "mill-bar", [PLATE[0], PLATE[1] - CLAMPS], RAISED));
    SCANNER.placed(scene)
}

/// Adds the steps by which the camera draws back to the balance while the
/// vial rises out of its rack, which springs up with the pan, and the vial
/// travels to above the mill, the camera with it, and comes down between the
/// posts to hover over its seat. The vial leaves the rack of the balance once
/// it is clear of it and is in the rack of the mill before it comes down.
fn carried(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let ((lifts, clear), (above, hovers)) = (LIFTING, ARRIVING);
    let scene = scene
        .step(
            "camera",
            &["balance"],
            DRAWING_BACK.0,
            DRAWING_BACK.1,
            Params::new().with("zoom", 1.0).with("easing", GLIDE),
        )
        .step(
            "tween",
            &["vial"],
            lifts,
            clear,
            Params::new().with("translate", [0.0, -LIFT]).with("easing", GLIDE),
        );
    balance::given(scene, &["pan", "rack"], lifts, -1.0)
        .step("release", &["vial"], clear, clear, Params::new())
        .step(
            "tween",
            &["vial"],
            clear,
            above,
            Params::new().with("translate", [-BESIDE, 0.0]).with("easing", GLIDE),
        )
        .step("camera", &["mill"], clear, above, Params::new().with("easing", GLIDE))
        .step("contain", &["vial", "mill-rack"], above, above, Params::new())
        .step(
            "tween",
            &["vial"],
            above,
            hovers,
            Params::new().with("translate", [0.0, LIFT - LOADED - OVER]).with("easing", SWAY),
        )
}

/// Adds the steps by which the vial drops into its seat, the bar comes down
/// onto its cap and the hood comes back, hovers and comes down onto the base.
fn clamped(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let scene = scene.step(
        "tween",
        &["vial"],
        SEATING.0,
        SEATING.1,
        Params::new().with("translate", [0.0, OVER]).with("easing", GRAVITY),
    );
    shut(seated(scene, &[], SEATING.1), &[], BARRING, SHUTTING)
}

/// Adds the steps by which the plate gives under the vial that lands in its
/// seat at the second `lands`. Each of `free`, which stands on the plate and
/// rides nothing, gives with it.
pub(super) fn seated<'a>(scene: SceneBuilder<'a>, free: &[&str], lands: f64) -> SceneBuilder<'a> {
    jolted(scene, &[["plate", "mill-rack"].as_slice(), free].concat(), lands, [0.0, GIVES[0]])
}

/// Adds the steps by which the bar comes down onto the cap of the vial
/// between the seconds `barring`, and the hood comes back, hovers, comes down
/// and is on the base at the seconds `shutting`. The plate gives under the
/// bar and the mill under the hood, and each of `free`, which stands on the
/// plate and rides nothing, gives with them.
pub(super) fn shut<'a>(
    scene: SceneBuilder<'a>,
    free: &[&str],
    barring: (f64, f64),
    shutting: [f64; 4],
) -> SceneBuilder<'a> {
    let [returns, hovers, lowers, lands] = shutting;
    let [_, under_bar, under_hood] = GIVES;
    let scene = scene.step(
        "tween",
        &["bar"],
        barring.0,
        barring.1,
        Params::new().with("translate", [0.0, RAISED]).with("easing", GRAVITY),
    );
    let barred = [["plate", "mill-rack", "bar"].as_slice(), free].concat();
    let scene = jolted(scene, &barred, barring.1, [0.0, under_bar])
        .step(
            "tween",
            &["hood"],
            returns,
            hovers,
            Params::new().with("translate", [0.0, LIFTED.0 - LIFTED.1]).with("easing", ARRIVE),
        )
        .step(
            "tween",
            &["hood"],
            lowers,
            lands,
            Params::new().with("translate", [0.0, LIFTED.1]).with("easing", GRAVITY),
        );
    let covered = [["hood", "mill", "plate", "mill-rack", "bar"].as_slice(), free].concat();
    jolted(scene, &covered, lands, [0.0, under_hood])
}

/// Composes the scene of the grinding vial with `sample` clamped in the mill.
/// The camera opens close on the shut vial, which hangs in its rack on the pan
/// of the balance, and draws back while the vial rises out of the rack. The
/// vial travels to the mill, the camera with it, and comes down between the
/// posts of the rack of the mill to hover over its seat. The scanner reads the
/// code of the mill. The vial drops into its seat, the bar comes down onto its
/// cap, the hood comes down onto the base, and the camera closes in on the
/// vial.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `balance-pan`, `balance`,
/// `balance-level`, `balance-wave`, `mill-hood`, `mill`, `mill-plate`,
/// `mill-rack`, `pan-rack`, `vial-body`, `steel-ball`, `sample-piece-0`,
/// `sample-piece-1`, `sample-piece-2`, `dried-insect`, `vial-strap-shut`,
/// `vial-cap`, `mill-bar`, `fine-bracket` and `scan-bar`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn vial_clamp(
    registry: &Registry,
    theme: &Theme,
    sample: Sample,
) -> Result<Built<StandardScene>, BuildError> {
    let scene =
        SceneBuilder::new("vial-clamp", FRAME, Duration::from_millis(8300), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .light(super::daylight())
            .camera("vial", 1.0 / SHARE);
    clamped(SCANNER.reads(carried(staged(scene, sample)), READING.0, READING.1))
        .step(
            "camera",
            &["vial"],
            CLOSING.0,
            CLOSING.1,
            Params::new().with("zoom", 1.0 / SHARE).with("easing", GLIDE),
        )
        .build()
}
