//! The scene of the dried insect taken from the pan into the grinding vial.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{
    ARRIVE, FRAME, GLIDE, GRAVITY, SWAY, Sample, TUBE_MOUTH,
    balance::{self, CHECK, LOADED},
    fraction_weigh::{OPEN, SCANNER, TURNS, gripped, moved},
    packet_weigh::landed,
    vial::{self, INSECT, MOUTH, SHARE},
};

/// Where the tips of the tweezers wait outside the frame, and where they are
/// once they are back outside it with the insect.
const WAITS: [[f64; 2]; 2] = [[262.0, -8.0], [290.0, 24.0]];
/// Offset from the middle of the insect at which the tips hold it, in the
/// units of its drawing.
const GRIP: [f64; 2] = [7.8, -5.0];
/// Units the tweezers lift the insect off the pan by.
const LIFT: f64 = 40.0;
/// Where the middle of the insect hangs over the mouth of the vial.
const OVER: [f64; 2] = {
    let [across, down] = vial::stands(MOUTH);
    [across, down - 14.0]
};

/// Seconds at which the tweezers come, are on the insect, have closed on it,
/// have lifted it and are outside the frame with it.
const TAKING: [f64; 5] = [0.35, 0.95, 1.1, 1.45, 1.95];
/// Second at which the insect leaves the pan.
const FREED: f64 = 1.13;
/// Seconds between which the insect, outside the frame, goes from its size on
/// the pan to the one it has in the vial, which is drawn smaller than the tube.
const RESIZING: (f64, f64) = (2.0, 2.3);
/// Seconds between which the rack shows on the pan.
const RACKING: (f64, f64) = (1.95, 2.05);
/// Seconds between which the scanner reads the code of the vial.
const READING: (f64, f64) = (2.15, 3.6);
/// Seconds between which the insect comes back to over the vial.
const BRINGING: (f64, f64) = (3.4, 4.1);
/// Seconds at which the tweezers let go, are open, leave and are outside the
/// frame.
const PARTING: [f64; 4] = [4.2, 4.3, 4.35, 4.85];
/// Seconds between which the insect falls.
const FALLING: (f64, f64) = (4.23, 4.51);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (5.2, 5.52);

/// Returns the size of the insect in the vial, against its drawing.
fn small() -> f64 {
    INSECT.placed(INSECT.home).scale * SHARE
}

/// Returns where the tips are while they hold the insect with its middle at
/// `stands`, at `size` of its drawing.
const fn tips(stands: [f64; 2], size: f64) -> [f64; 2] {
    [stands[0] + size * GRIP[0], stands[1] + size * GRIP[1]]
}

/// Adds the loaded balance with the insect on its pan, the tube beside it, the
/// tweezers outside the frame, the rack with the vial, the scanner and the
/// check.
fn staged(scene: SceneBuilder<'_>, stands: [f64; 2]) -> SceneBuilder<'_> {
    let [steep, ..] = TURNS;
    let scene = balance::weighing(scene, LOADED)
        .instance_spec(balance::tube())
        .instance_spec(InstanceSpec::new("tweezers", "tweezers", WAITS[0]).pose(PartState {
            rotate: steep,
            scale_x: OPEN,
            ..PartState::default()
        }))
        .instance_spec(Sample::Insect.placed(stands));
    let scene = vial::hanging(scene, "grinding-vial");
    SCANNER.placed(scene).instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1))
}

/// Adds the step by which the tweezers turn by `by` degrees between the
/// seconds of `span`.
fn turned(scene: SceneBuilder<'_>, (start, end): (f64, f64), by: f64) -> SceneBuilder<'_> {
    scene.step(
        "tween",
        &["tweezers"],
        start,
        end,
        Params::new().with("rotate", by).with("easing", SWAY),
    )
}

/// Adds the steps by which the tweezers take the insect off the pan, which
/// springs up, and out of the frame. The rack with the vial then shows on the
/// pan, which takes its load.
fn taken(scene: SceneBuilder<'_>, stands: [f64; 2]) -> SceneBuilder<'_> {
    let [comes, meets, grips, lifted, gone] = TAKING;
    let [steep, _, leaning] = TURNS;
    let ([waits, away], pick, held) = (WAITS, tips(stands, 1.0), Some(INSECT.id));
    let reach = [pick[0] - waits[0], pick[1] - waits[1]];
    let scene = moved(scene, None, (comes, meets), reach, GLIDE);
    let scene = turned(scene, (comes, meets), leaning - steep);
    let scene = gripped(scene, (meets, grips), 1.0 / OPEN, SWAY);
    let scene = moved(scene, held, (grips, lifted), [0.0, -LIFT], SWAY);
    let leaves = [away[0] - pick[0], away[1] - pick[1] + LIFT];
    let scene = moved(scene, held, (lifted, gone), leaves, GLIDE);
    let (rests, size) = (tips([0.0, 0.0], 1.0), small());
    balance::freed(scene, FREED)
        .step(
            "tween",
            &[INSECT.id],
            RESIZING.0,
            RESIZING.1,
            Params::new()
                .with("scale", [size, size])
                .with("translate", [(1.0 - size) * rests[0], (1.0 - size) * rests[1]])
                .with("easing", "linear"),
        )
        .step(
            "fade",
            &["rack"],
            RACKING.0,
            RACKING.1,
            Params::new().with("to", 1.0).with("easing", "linear"),
        )
        .step(
            "tween",
            &["pan"],
            RACKING.0,
            RACKING.1,
            Params::new().with("translate", [0.0, LOADED]).with("easing", SWAY),
        )
}

/// Adds the steps by which the tweezers bring the insect to over the mouth of
/// the vial and open. The vial takes the insect, which falls to where it lies,
/// the pan and the rack give under it, and the tweezers leave.
fn placed(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [opens, open, leaves, gone] = PARTING;
    let (away, over) = (WAITS[1], tips(OVER, small()));
    let scene =
        moved(scene, Some(INSECT.id), BRINGING, [over[0] - away[0], over[1] - away[1]], GLIDE);
    let scene = gripped(scene, (opens, open), OPEN, ARRIVE).step(
        "contain",
        &[INSECT.id, "vial"],
        opens,
        opens,
        Params::new(),
    );
    let lies = vial::stands(INSECT.home);
    let fall = [(lies[0] - OVER[0]) / SHARE, (lies[1] - OVER[1]) / SHARE];
    let scene = scene.step(
        "tween",
        &[INSECT.id],
        FALLING.0,
        FALLING.1,
        Params::new().with("translate", fall).with("easing", GRAVITY),
    );
    let scene = balance::weighed(scene, &["rack"], LOADED, FALLING.1);
    moved(scene, None, (leaves, gone), [away[0] - over[0], away[1] - over[1]], GLIDE)
}

/// Composes the scene of the dried insect taken into the grinding vial. The
/// insect lies on the pan as `packet-weigh` leaves it. Tweezers take it and
/// carry it out of the frame, and the pan springs up. The rack with the vial
/// shows on the pan and the scanner reads the code of the vial. The tweezers
/// come back with the insect and drop it whole into the vial, the pan and the
/// rack give under it while the display swings and settles, and the check
/// confirms.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `balance-pan`, `balance`,
/// `balance-level`, `balance-wave`, `tube`, `dried-insect`, `tweezers`,
/// `pan-rack`, `grinding-vial`, `fine-bracket`, `scan-bar` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn insect_place(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    let sample = Sample::Insect;
    let [across, down] = Sample::rests(TUBE_MOUTH);
    let stands = [across, down - landed(sample) + LOADED];
    let scene =
        SceneBuilder::new("insect-place", FRAME, Duration::from_millis(6020), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200));
    let scene = SCANNER.reads(taken(staged(scene, stands), stands), READING.0, READING.1);
    placed(scene).step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new()).build()
}
