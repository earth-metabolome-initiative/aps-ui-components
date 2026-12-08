//! The scene of a tube put into the freeze dryer.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{ARRIVE, FRAME, GLIDE, GRAVITY, SWAY, cold::jolted, loaded_tube, scanner::Scanner};

/// Where the mouth of the freeze dryer stands, on which the rack and the
/// chamber sit.
const MOUTH: [f64; 2] = [106.0, 152.0];
/// Where the base of the freeze dryer stands.
const BASE: [f64; 2] = [26.0, 152.0];
/// The scanner on the code plate of the freeze dryer.
const SCANNER: Scanner = Scanner {
    code: [31.0, 163.0, 73.0, 205.0],
    bracket: ("fine-bracket", 1.0),
    line: ("scan-bar", 1.0),
    margin: 7.0,
};
/// Seconds between which the scanner reads the code.
const READING: (f64, f64) = (0.5, 1.95);
/// Units the chamber comes loose by, upwards.
const LOOSE: f64 = 12.0;
/// Units above its seat at which the chamber is outside the frame.
const GONE: f64 = 165.0;
/// Units above its seat at which the chamber hovers before it comes down.
const HOVER: f64 = 30.0;
/// Seconds at which the chamber comes loose, lifts off and is outside the
/// frame.
const LIFTING: [f64; 3] = [2.05, 2.2, 2.65];
/// Seconds at which the chamber comes back, hovers, comes down and is seated.
const SHUTTING: [f64; 4] = [3.65, 4.05, 4.15, 4.4];
/// Units the freeze dryer gives by under the chamber.
const DIP: f64 = 2.0;
/// Where the middle of the tube stands in its rack.
const TUBE: [f64; 2] = [106.0, 97.36];
/// Offset from its rack at which the tube waits beside the freeze dryer.
const AWAY: [f64; 2] = [102.0, -16.0];
/// Units the tube draws back by and degrees it tilts by before it is carried.
const BACK: (f64, f64) = (4.0, 3.0);
/// Units above where it stands in its rack that the tube is carried to.
const OVER: f64 = 50.0;
/// Seconds at which the tube draws back, is carried, is above its rack and is
/// level there.
const CARRYING: [f64; 4] = [2.5, 2.65, 3.15, 3.25];
/// Second at which the tube has dropped into its rack.
const RACKED: f64 = 3.55;
/// The readings of the time in the order the display counts through them, each
/// by its name, its drawing and where its middle stands across.
const TIMES: [(&str, &str, f64); 5] = [
    ("time-0", "time-0h", 121.31),
    ("time-1", "time-6h", 121.31),
    ("time-2", "time-12h", 125.44),
    ("time-3", "time-18h", 125.44),
    ("time-4", "time-24h", 127.4),
];
/// Where the middle of a reading of the time stands down the display.
const LINE: f64 = 195.0;
/// Seconds between which the display counts through the readings.
const COUNTING: (f64, f64) = (4.55, 5.87);
/// Where the vent of the cap stands, which the drops seep out of, and the
/// scale of a drop.
const VENT: ([f64; 2], f64) = ([106.0, 55.0], 0.85);
/// The drops in the order they seep, each by its name and the units across
/// from the vent to the wall of the chamber it goes to.
const DROPS: [(&str, f64); 3] = [("drop-0", -37.0), ("drop-1", 37.0), ("drop-2", -37.0)];
/// Units down from the vent at which a drop reaches the wall of the chamber,
/// and at which it is gone.
const LANE: (f64, f64) = (6.0, 110.0);
/// Second at which the first drop seeps, seconds from a drop to the next and
/// seconds a drop is on its way for.
const SEEPING: (f64, f64, f64) = (4.65, 0.32, 0.72);
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 40.0], 0.75);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (6.1, 6.42);

/// Returns the scene with the tube beside the freeze dryer, its rack, the
/// drops at the vent, the chamber, the base, the readings of the time, the
/// scanner and the check, in the order they are drawn.
fn staged<'a>(registry: &'a Registry, theme: &'a Theme) -> SceneBuilder<'a> {
    let mut scene =
        SceneBuilder::new("tube-dry", FRAME, Duration::from_millis(7100), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .instance_spec(loaded_tube(TUBE).pose(PartState {
                translate_x: AWAY[0],
                translate_y: AWAY[1],
                ..PartState::default()
            }))
            .instance("rack", "tube-rack", MOUTH);
    for (bead, _) in DROPS {
        scene = scene.instance_spec(InstanceSpec::new(bead, "drop", VENT.0).scale(VENT.1));
    }
    scene =
        scene.instance("chamber", "dryer-chamber", MOUTH).instance("dryer", "freeze-dryer", BASE);
    for (reading, drawing, across) in TIMES {
        scene = scene.instance(reading, drawing, [across, LINE]);
    }
    SCANNER.placed(scene).instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1))
}

/// Composes the scene of a tube put into the freeze dryer. The scanner reads
/// the code of the freeze dryer while the tube waits beside it. The chamber
/// comes loose, lifts off and leaves by the top. The tube draws back and tilts
/// a little, is carried above its rack and drops into it. The chamber comes
/// back, hovers and comes down, and the freeze dryer gives under it with the
/// tube. The display counts through the time, three drops seep out of the
/// vent of the cap one after the other and run down the wall of the chamber,
/// and the check confirms.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `loaded-tube`, `tube-rack`, `drop`,
/// `dryer-chamber`, `freeze-dryer`, `time-0h`, `time-6h`, `time-12h`,
/// `time-18h`, `time-24h`, `fine-bracket`, `scan-bar` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn tube_dry(registry: &Registry, theme: &Theme) -> Result<Built<StandardScene>, BuildError> {
    let [loosens, lifts, left] = LIFTING;
    let [returns, hovers, lowers, seated] = SHUTTING;
    let [draws, carried, above, level] = CARRYING;
    let scene = SCANNER
        .reads(staged(registry, theme), READING.0, READING.1)
        .step(
            "tween",
            &["chamber"],
            loosens,
            lifts,
            Params::new().with("translate", [0.0, -LOOSE]).with("easing", ARRIVE),
        )
        .step(
            "tween",
            &["chamber"],
            lifts,
            left,
            Params::new().with("translate", [0.0, LOOSE - GONE]).with("easing", GRAVITY),
        )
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
                .with("translate", [BACK.0, 0.0])
                .with("rotate", BACK.1)
                .with("easing", SWAY),
        )
        .step(
            "tween",
            &["tube"],
            carried,
            above,
            Params::new()
                .with("translate", [-AWAY[0] - BACK.0, 0.0])
                .with("rotate", -2.0 * BACK.1)
                .with("easing", GLIDE),
        )
        .step(
            "tween",
            &["tube"],
            above,
            level,
            Params::new().with("rotate", BACK.1).with("easing", SWAY),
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
            level,
            RACKED,
            Params::new().with("translate", [0.0, OVER]).with("easing", GRAVITY),
        );
    let mut scene = jolted(scene, &["rack", "chamber", "dryer", "tube"], seated, [0.0, DIP]).step(
        "count",
        &TIMES.map(|(reading, ..)| reading),
        COUNTING.0,
        COUNTING.1,
        Params::new(),
    );
    let (mut seeps, pace, lasting) = SEEPING;
    for (bead, side) in DROPS {
        scene = scene.step(
            "seep",
            &[bead],
            seeps,
            seeps + lasting,
            Params::new().with("via", [side, LANE.0]).with("to", [side, LANE.1]),
        );
        seeps += pace;
    }
    scene.step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new()).build()
}
