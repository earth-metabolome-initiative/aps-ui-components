//! The scene of a tube laid in the box of dry ice.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{ARRIVE, FRAME, GLIDE, GRAVITY, SWAY, scanner::Scanner};

/// Where the mouth of the box stands, and the scale of the box.
const BOX: ([f64; 2], f64) = ([102.3, 121.6], 1.2);
/// Where the code plate stands on the face of the box.
const PLATE: [f64; 2] = [42.3, 140.8];
/// The scanner on the code plate.
const SCANNER: Scanner =
    Scanner { code: [33.3, 131.8, 80.1, 178.6], bracket: "fine-bracket", margin: 7.0, inset: 4.0 };
/// Seconds between which the scanner reads the code.
const READING: (f64, f64) = (0.5, 1.95);
/// Where the tube lies in the box, and its scale.
const TUBE: ([f64; 2], f64) = ([120.0, 162.4], 0.48);
/// Units from where the tube waits upright above the box down to where it
/// lies.
const FALL: f64 = 105.76;
/// Units the tube lifts by and degrees it leans back by before it falls.
const LEAN: (f64, f64) = (5.0, -6.0);
/// Degrees the tube is turned by where it lies.
const LYING: f64 = 90.0;
/// Degrees the tube rocks by on the dry ice.
const ROCK: f64 = 6.0;
/// Seconds at which the tube leans back, falls, lands, has rocked and lies
/// still.
const TIPPING: [f64; 5] = [2.1, 2.3, 2.8, 2.9, 3.1];
/// Offset from its seat at which the lid waits, and the degrees it is turned
/// by there.
const LID_AWAY: ([f64; 2], f64) = ([170.0, -170.0], -12.0);
/// Offset from its seat at which the lid hovers.
const LID_OVER: [f64; 2] = [14.4, -36.0];
/// Seconds between which the lid is seated.
const SEATING: (f64, f64) = (3.1, 4.3);
/// Units the box gives by under what lands on it.
const DIP: f64 = 2.0;
/// Seconds the box takes to give under what lands on it, and to be back.
const GIVING: (f64, f64) = (0.08, 0.4);

/// A snowflake, by where it stands and by how it drifts.
struct Flake {
    /// Its name in the scene.
    id: &'static str,
    /// Where it stands.
    at: [f64; 2],
    /// Offset it sways to first, and the degrees it is turned by there.
    via: ([f64; 2], f64),
    /// Offset it ends at, and the degrees it is turned by there.
    to: ([f64; 2], f64),
}

/// The snowflakes in the order they appear.
const FLAKES: [Flake; 3] = [
    Flake { id: "flake-0", at: [52.0, 62.0], via: ([3.0, 5.0], 14.0), to: ([-2.0, 11.0], 30.0) },
    Flake { id: "flake-1", at: [124.0, 54.0], via: ([-3.0, 4.0], -12.0), to: ([2.0, 10.0], -28.0) },
    Flake { id: "flake-2", at: [210.0, 162.0], via: ([2.0, 5.0], 12.0), to: ([0.0, 10.0], 26.0) },
];
/// Second at which the first snowflake appears, seconds from a snowflake to
/// the next and seconds a snowflake drifts for.
const COLD: (f64, f64, f64) = (4.0, 0.15, 1.15);
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 40.0], 0.75);

/// Adds the steps by which `thing` gives with the box under what lands on it
/// at the second `landing`.
fn given<'a>(scene: SceneBuilder<'a>, thing: &str, landing: f64) -> SceneBuilder<'a> {
    let (sunk, back) = (landing + GIVING.0, landing + GIVING.1);
    scene
        .step(
            "tween",
            &[thing],
            landing,
            sunk,
            Params::new().with("translate", [0.0, DIP]).with("easing", ARRIVE),
        )
        .step(
            "tween",
            &[thing],
            sunk,
            back,
            Params::new().with("translate", [0.0, -DIP]).with("easing", SWAY),
        )
}

/// Composes the scene of a tube laid in the box of dry ice. The scanner reads
/// the code of the box while the tube waits upright above it. The tube leans
/// back and lifts a little, tips over as it falls and rocks once on the dry
/// ice. The lid comes in from the top right and comes down level onto the
/// mouth. The box gives under the tube and under the lid, with what it holds.
/// Three snowflakes then appear one after the other and drift down, and the
/// check confirms.
///
/// The tube and the code plate stand beside the box, since the tube lies in
/// front of the dry ice and behind the plate, so each gives by steps of its
/// own.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `box`, `loaded-tube`, `code-plate`,
/// `box-lid`, `fine-bracket`, `scan-line`, `snowflake` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn box_preserve(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    let [leans, falls, lands, rocked, lies] = TIPPING;
    let seated = SEATING.1 - GIVING.1;
    let scene =
        SceneBuilder::new("box-preserve", FRAME, Duration::from_millis(5500), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .instance_spec(
                InstanceSpec::new("box", "box", BOX.0).scale(BOX.1).part_role("wall", "accent"),
            )
            .instance_spec(
                InstanceSpec::new("tube", "loaded-tube", TUBE.0)
                    .scale(TUBE.1)
                    .role("second")
                    .part_role("packet", "accent")
                    .pose(PartState { translate_y: -FALL, ..PartState::default() }),
            )
            .instance_spec(
                InstanceSpec::new("plate", "code-plate", PLATE).scale(BOX.1).role("accent"),
            )
            .instance_spec(InstanceSpec::new("lid", "box-lid", BOX.0).scale(BOX.1).role("accent"));
    let mut scene = SCANNER.placed(scene);
    for flake in &FLAKES {
        scene = scene.instance(flake.id, "snowflake", flake.at);
    }
    scene = SCANNER
        .reads(
            scene.instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1)),
            READING.0,
            READING.1,
        )
        .step(
            "tween",
            &["tube"],
            leans,
            falls,
            Params::new()
                .with("translate", [0.0, -LEAN.0])
                .with("rotate", LEAN.1)
                .with("easing", SWAY),
        )
        .step(
            "tween",
            &["tube"],
            falls,
            lands,
            Params::new().with("translate", [0.0, FALL + LEAN.0]).with("easing", GRAVITY),
        )
        .step(
            "tween",
            &["tube"],
            falls,
            lands,
            Params::new().with("rotate", LYING - LEAN.1).with("easing", GLIDE),
        )
        .step(
            "tween",
            &["tube"],
            lands,
            rocked,
            Params::new().with("rotate", ROCK).with("easing", ARRIVE),
        )
        .step(
            "tween",
            &["tube"],
            rocked,
            lies,
            Params::new().with("rotate", -ROCK).with("easing", SWAY),
        )
        .step(
            "seat",
            &["lid", "box"],
            SEATING.0,
            SEATING.1,
            Params::new()
                .with("from", LID_AWAY.0)
                .with("hover", LID_OVER)
                .with("turn", LID_AWAY.1)
                .with("give", DIP),
        );
    for (landing, things) in [(lands, &["box", "plate", "tube"][..]), (seated, &["plate", "tube"])]
    {
        for &thing in things {
            scene = given(scene, thing, landing);
        }
    }
    let mut start = COLD.0;
    for Flake { id, via: (via, swirl), to: (to, turn), .. } in FLAKES {
        scene = scene.step(
            "drift",
            &[id],
            start,
            start + COLD.2,
            Params::new().with("via", via).with("to", to).with("swirl", swirl).with("turn", turn),
        );
        start += COLD.1;
    }
    scene.step("pop", &["check"], 4.5, 4.82, Params::new()).build()
}
