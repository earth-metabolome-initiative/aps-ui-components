//! The scene of a tube put into the freeze dryer.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, SceneBuilder, StandardScene, state::PartState,
};

use super::{
    ARRIVE, DRAW_BACK, GLIDE, GRAVITY, SWAY, Sample, Stage,
    cold::jolted,
    dryer::{AWAY, BASE, GONE, OVER, housed, lifted, mouth, racked, seat, timed},
    scanner::Scanner,
};
use crate::displays::Displays;

/// Units outside the code plate that the brackets of the scanner stand at.
const AROUND: f64 = 9.0;
/// Seconds between which the scanner reads the code.
const READING: (f64, f64) = (0.5, 1.95);
/// Second at which the chamber comes loose.
const LIFTS: f64 = 2.05;
/// Units above its seat at which the chamber hovers before it comes down.
const HOVER: f64 = 30.0;
/// Seconds at which the chamber comes back, hovers, comes down and is seated.
const SHUTTING: [f64; 4] = [3.55, 3.95, 4.05, 4.3];
/// Units the freeze dryer gives by under the chamber.
const DIP: f64 = 2.0;
/// Seconds at which the tube draws back, is carried, is above its rack and is
/// level there.
const CARRYING: [f64; 4] = [2.5, 2.65, 3.15, 3.25];
/// Second at which the tube has dropped into its rack.
const RACKED: f64 = 3.45;
/// The readings of the time in the order the display counts through them, the
/// first at no time and each after it a quarter of the time of drying later.
const READINGS: [&str; 5] = ["time-0", "time-1", "time-2", "time-3", "time-4"];
/// Seconds between which the display counts through the readings.
const COUNTING: (f64, f64) = (4.45, 5.77);
/// Units above the middle of the tube that the vent of its cap stands at,
/// which the drops seep out of, and the scale of a drop.
const VENT: (f64, f64) = (42.36, 0.85);
/// The drops in the order they seep, each by its name and the way across from
/// the vent to the wall of the chamber it goes to, against the way from the
/// side of the base to the middle of the chamber.
const DROPS: [(&str, f64); 3] = [("drop-0", -0.4625), ("drop-1", 0.4625), ("drop-2", -0.4625)];
/// Units down from the vent at which a drop reaches the wall of the chamber,
/// and at which it is gone.
const LANE: (f64, f64) = (6.0, 110.0);
/// Second at which the first drop seeps, seconds from a drop to the next and
/// seconds a drop is on its way for.
const SEEPING: (f64, f64, f64) = (4.55, 0.32, 0.72);
/// The sample once it is dried, where it no longer looks as it was collected.
const DRIED: &str = "dried";
/// Seconds between which the sample dries.
const DRYING: (f64, f64) = (5.0, 5.4);
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 40.0], 0.75);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (6.0, 6.32);

/// Returns the scanner on the code plate of the freeze dryer.
fn scanner(stage: Stage<'_>) -> Result<Scanner, BuildError> {
    let plate = stage.plate("tube-dry", "dryer", "origin", (BASE, 1.0))?;
    let scanner = Scanner {
        code: [0.0; 4],
        bracket: ("fine-bracket", 1.0),
        line: ("scan-bar", 1.0),
        margin: 7.0,
    };
    Ok(scanner.around(plate, AROUND))
}

/// Returns the scene with the tube of `sample` beside the freeze dryer, its
/// rack, the drops at the vent, the chamber, the base and the readings of the
/// time, in the order they are drawn.
fn staged(
    stage: Stage<'_>,
    sample: Sample,
    displays: Displays,
) -> Result<SceneBuilder<'_>, BuildError> {
    let mut held = vec![sample.held(sample.collected())];
    if sample.shrinks() {
        let unseen = PartState { opacity: 0.0, ..PartState::default() };
        held.push(
            InstanceSpec { id: DRIED.to_owned(), ..sample.held(sample.drawn()) }.pose(unseen),
        );
    }
    let mut scene = racked("tube-dry", Duration::from_millis(6820), AWAY, held, stage)?;
    let [across, down] = seat(stage, "tube-dry")?;
    let vent = [across, down - VENT.0];
    for (bead, _) in DROPS {
        scene = scene.instance_spec(InstanceSpec::scene(bead, "drop", vent).scale(VENT.1));
    }
    scene = housed(scene, displays, stage);
    for (quarters, reading) in (0..).zip(READINGS) {
        scene = timed(scene, reading, displays.drying.quarters(quarters), stage);
    }
    Ok(scene)
}

/// Composes the scene of the tube of `sample` put into the freeze dryer. The
/// scanner reads the code of the freeze dryer while the tube waits beside it.
/// The chamber comes loose, lifts off and leaves by the top. The tube draws
/// back and tilts a little, is carried above its rack and levels as it drops
/// into it. The chamber comes back, hovers and comes down, and the freeze dryer
/// gives under it with the tube. The display reads the cold from `displays` and
/// counts up to the time of drying from `displays`, a quarter of it at a time.
/// Three drops seep out
/// of the vent of the cap one after the other and run down the wall of the
/// chamber while an insect in the tube shrinks and folds its legs, and the
/// check confirms.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn tube_dry(
    stage: Stage<'_>,
    sample: Sample,
    displays: Displays,
) -> Result<Built<StandardScene>, BuildError> {
    let [returns, hovers, lowers, seated] = SHUTTING;
    let [draws, carried, above, level] = CARRYING;
    let scanner = scanner(stage)?;
    let [half, _] = mouth(stage, "tube-dry")?;
    let scene = scanner
        .placed(staged(stage, sample, displays)?)
        .instance_spec(InstanceSpec::scene("check", "check", CHECK.0).scale(CHECK.1));
    let scene = lifted(scanner.reads(scene, READING.0, READING.1), LIFTS)
        .step(
            "tween",
            &["chamber"],
            returns,
            hovers,
            Params::new().with("translate", [0.0, GONE - HOVER]).with("easing", ARRIVE),
        )
        .step(
            "tween",
            &["chamber"],
            lowers,
            seated,
            Params::new().with("translate", [0.0, HOVER]).with("easing", GRAVITY),
        )
        .step(
            "tween",
            &["tube"],
            draws,
            carried,
            Params::new()
                .with("translate", [DRAW_BACK.0, 0.0])
                .with("rotate", DRAW_BACK.1)
                .with("easing", SWAY),
        )
        .step(
            "tween",
            &["tube"],
            carried,
            above,
            Params::new()
                .with("translate", [-AWAY[0] - DRAW_BACK.0, 0.0])
                .with("rotate", -2.0 * DRAW_BACK.1)
                .with("easing", GLIDE),
        )
        .step(
            "tween",
            &["tube"],
            above,
            level,
            Params::new().with("rotate", DRAW_BACK.1).with("easing", SWAY),
        )
        .step(
            "tween",
            &["tube"],
            draws,
            above,
            Params::new().with("translate", [0.0, -OVER - AWAY[1]]).with("easing", ARRIVE),
        )
        .step(
            "tween",
            &["tube"],
            above,
            RACKED,
            Params::new().with("translate", [0.0, OVER]).with("easing", GRAVITY),
        );
    let mut scene = jolted(scene, &["rack", "chamber", "dryer", "tube"], seated, [0.0, DIP]).step(
        "count",
        &READINGS,
        COUNTING.0,
        COUNTING.1,
        Params::new(),
    );
    let (mut seeps, pace, lasting) = SEEPING;
    for (bead, side) in DROPS {
        let side = side * half;
        scene = scene.step(
            "seep",
            &[bead],
            seeps,
            seeps + lasting,
            Params::new().with("via", [side, LANE.0]).with("to", [side, LANE.1]),
        );
        seeps += pace;
    }
    if sample.shrinks() {
        scene = scene
            .step("fade", &[sample.thing()], DRYING.0, DRYING.1, Params::new().with("to", 0.0))
            .step("fade", &[DRIED], DRYING.0, DRYING.1, Params::new().with("to", 1.0));
    }
    scene.step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new()).build()
}
