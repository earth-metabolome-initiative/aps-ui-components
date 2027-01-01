//! The scene of the dried insect taken from the pan into the grinding vial.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, SceneBuilder, StandardScene, state::PartState,
};

use super::{
    ARRIVE, GLIDE, GRAVITY, Lab, SWAY, Stage, TUBE_MOUTH,
    balance::{self, CHECK, LOADED},
    fitting,
    fraction_weigh::{OPEN, TURNS, gripped, moved},
    packet_weigh::landed,
    sample::WHOLE,
    scanner::Scanner,
    vial::{self, SHARE},
};

/// Where the tips of the tweezers wait outside the frame, and where they are
/// once they are back outside it with the insect.
const WAITS: [[f64; 2]; 2] = [[262.0, -8.0], [290.0, 24.0]];
/// Units the tweezers lift the insect off the pan by.
const LIFT: f64 = 40.0;
/// Units over the mouth of the vial at which the middle of the insect hangs.
const HANGS: f64 = 12.76;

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

/// Returns where the tips are while they hold the insect with its middle at
/// `stands`, at `size` of its drawing, in which they hold it at `grip` from its
/// middle.
const fn tips(grip: [f64; 2], stands: [f64; 2], size: f64) -> [f64; 2] {
    [stands[0] + size * grip[0], stands[1] + size * grip[1]]
}

/// Adds the loaded balance with the insect on its pan, the tube beside it, the
/// tweezers outside the frame, the rack with the vial, the scanner and the
/// check.
fn staged<'a>(
    scene: SceneBuilder<'a>,
    stage: Stage<'_>,
    stands: [f64; 2],
    scanner: &Scanner,
) -> SceneBuilder<'a> {
    let [steep, ..] = TURNS;
    let scene = balance::weighing(scene, LOADED)
        .instance_spec(balance::tube())
        .instance_spec(fitting("tweezers", "tweezers", WAITS[0]).pose(PartState {
            rotate: steep,
            scale_x: OPEN,
            ..PartState::default()
        }))
        .instance_spec(stage.placed(stands));
    let scene = vial::open(scene);
    scanner
        .placed(scene)
        .instance_spec(InstanceSpec::scene("check", "check", CHECK.0).scale(CHECK.1))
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
/// pan, which takes its load. The insect stands at `stands` and the tweezers
/// hold it at `grip` from its middle, in the units of its drawing.
fn taken(scene: SceneBuilder<'_>, stands: [f64; 2], grip: [f64; 2], size: f64) -> SceneBuilder<'_> {
    let [comes, meets, grips, lifted, gone] = TAKING;
    let [steep, _, leaning] = TURNS;
    let ([waits, away], pick, held) = (WAITS, tips(grip, stands, 1.0), Some(WHOLE));
    let reach = [pick[0] - waits[0], pick[1] - waits[1]];
    let scene = moved(scene, None, (comes, meets), reach, GLIDE);
    let scene = turned(scene, (comes, meets), leaning - steep);
    let scene = gripped(scene, (meets, grips), 1.0 / OPEN, SWAY);
    let scene = moved(scene, held, (grips, lifted), [0.0, -LIFT], SWAY);
    let leaves = [away[0] - pick[0], away[1] - pick[1] + LIFT];
    let scene = moved(scene, held, (lifted, gone), leaves, GLIDE);
    balance::freed(scene, FREED)
        .step(
            "tween",
            &[WHOLE],
            RESIZING.0,
            RESIZING.1,
            Params::new()
                .with("scale", [size, size])
                .with("translate", [(1.0 - size) * grip[0], (1.0 - size) * grip[1]])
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
/// the pan and the rack give under it, and the tweezers leave. The middle of
/// the insect hangs at `over_mouth` in the frame and comes to lie at `lies`,
/// turned by `turn` degrees,
/// and the tweezers hold it at `grip` from there, in the units of its drawing.
fn placed(
    scene: SceneBuilder<'_>,
    ([over_mouth, lies], turn): ([[f64; 2]; 2], f64),
    grip: [f64; 2],
    size: f64,
) -> SceneBuilder<'_> {
    let [opens, open, leaves, gone] = PARTING;
    let (away, over) = (WAITS[1], tips(grip, over_mouth, size));
    let scene = moved(scene, Some(WHOLE), BRINGING, [over[0] - away[0], over[1] - away[1]], GLIDE);
    let scene = gripped(scene, (opens, open), OPEN, ARRIVE).step(
        "contain",
        &[WHOLE, "vial"],
        opens,
        opens,
        Params::new(),
    );
    let fall = [(lies[0] - over_mouth[0]) / SHARE, (lies[1] - over_mouth[1]) / SHARE];
    let scene = scene.step(
        "tween",
        &[WHOLE],
        FALLING.0,
        FALLING.1,
        Params::new().with("translate", fall).with("rotate", turn).with("easing", GRAVITY),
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
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn insect_place(Lab { stage, poses }: Lab<'_>) -> Result<Built<StandardScene>, BuildError> {
    let whole = stage.pieces().into_iter().next();
    let size = whole.map_or(SHARE, |piece| piece.shown());
    let [across_vial, down_vial, turn] = poses.dropped.pieces.first().copied().unwrap_or_default();
    let [across, down] = stage.rests("insect-place", TUBE_MOUTH)?;
    let grip = stage.reach("insect-place", stage.content(), ["origin", "grip"])?;
    let stands = [across, down - landed(stage, "insect-place")? + LOADED];
    let mouth = vial::mouth(stage, "insect-place")?;
    let hangs = vial::hangs(stage, "insect-place")?;
    let lies = vial::stands(hangs, [across_vial, down_vial]);
    let scanner = vial::scanner(stage, "insect-place", hangs)?;
    let scene = stage
        .scene("insect-place", Duration::from_millis(6020))
        .seam(Duration::ZERO, Duration::from_millis(200));
    let scene = scanner.reads(
        taken(staged(scene, stage, stands, &scanner), stands, grip, size),
        READING.0,
        READING.1,
    );
    placed(scene, ([[mouth[0], mouth[1] - HANGS], lies], turn), grip, size)
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
