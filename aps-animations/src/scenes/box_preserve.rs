//! The scene of a tube laid in the box of dry ice.

use core::time::Duration;

use svgoat::{BuildError, Built, Params, StandardScene};

use super::{
    ARRIVE, GLIDE, GRAVITY, SWAY, Sample, Stage,
    cold::{chilled, flurried, jolted},
    dry_ice::{BOX, Bed, DIP, FALL, LEAN, LID_AWAY, LID_OVER, LYING, ROCK, staged},
    scanner::Scanner,
};

/// Units outside the code plate that the brackets of the scanner stand at.
const AROUND: f64 = 9.0;
/// Seconds between which the scanner reads the code.
const READING: (f64, f64) = (0.5, 1.95);
/// Seconds at which the tube leans back, falls, lands, has rocked and lies
/// still.
const TIPPING: [f64; 5] = [2.1, 2.3, 2.8, 2.9, 3.1];
/// Seconds at which the lid shows, is seated and has come back from the give
/// of the box.
const SEATING: [f64; 3] = [3.1, 3.9, 4.3];
/// Where the snowflakes stand, in the order they appear.
const FLAKES: [[f64; 2]; 3] = [[52.0, 62.0], [124.0, 54.0], [210.0, 162.0]];

/// Returns the scanner on the code plate of the box.
fn scanner(stage: Stage<'_>) -> Result<Scanner, BuildError> {
    let plate = stage.plate("box-preserve", "transport-box", "mouth", BOX)?;
    let scanner = Scanner {
        code: [0.0; 4],
        bracket: ("fine-bracket", 1.0),
        line: ("scan-line", 0.404_167),
        margin: 7.0,
    };
    Ok(scanner.around(plate, AROUND))
}

/// Composes the scene of the tube of `sample` laid in the box of dry ice. The
/// scanner reads the code of the box while the tube waits upright above it. The
/// tube leans back and lifts a little, tips over as it falls and rocks once on
/// the dry ice, whose grains give way under it. The lid comes in from the top
/// right and comes down level onto the mouth. The box gives under the tube and
/// under the lid, with what it holds. Three snowflakes then appear one after
/// the other and drift down, and the check confirms.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn box_preserve(stage: Stage<'_>, sample: Sample) -> Result<Built<StandardScene>, BuildError> {
    let [leans, falls, lands, rocked, lies] = TIPPING;
    let [shows, seated, settled] = SEATING;
    let scene = staged(
        "box-preserve",
        Duration::from_millis(5500),
        Bed::DryIce,
        (FALL, 0.0),
        sample,
        stage,
    );
    let scanner = scanner(stage)?;
    let scene = scanner
        .reads(flurried(scanner.placed(scene), FLAKES), READING.0, READING.1)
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
            shows,
            settled,
            Params::new()
                .with("from", LID_AWAY.0)
                .with("hover", LID_OVER)
                .with("turn", LID_AWAY.1)
                .with("give", DIP),
        );
    let scene = jolted(scene, &["box", "plate", "tube"], lands, [0.0, DIP]);
    chilled(jolted(scene, &["plate", "tube"], seated, [0.0, DIP])).build()
}
