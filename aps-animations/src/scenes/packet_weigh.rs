//! The scene of the sample taken out of its tube and weighed.

use core::time::Duration;

use svgoat::{BuildError, Built, InstanceSpec, Params, SceneBuilder, StandardScene};

use super::{
    ARRIVE, CAP_AWAY, CAP_TWIST, DRAW_BACK, GLIDE, GRAVITY, SWAY, Stage,
    balance::{self, BESIDE, CHECK, HOVER, LEAN},
};

/// Units above its seat that `cap-off` leaves the cap at, one and a half
/// times the height of its drawing.
pub(super) const UNSCREWED: f64 = 55.5;
/// Units the packet rises by until its foot clears the mouth of the tube.
pub(super) const CLEAR: f64 = 131.5;
/// Units from where the middle of a sample rests in the tube down to the empty
/// pan, once the tube and the pan stand side by side.
const PAN_UNDER: f64 = 65.0;

/// Returns the units above where it rests in the tube that the sample of
/// `stage` stands at on the empty pan, for the scene `scene`.
///
/// # Errors
/// [`BuildError`] when the drawing of the dried sample lacks its foot.
pub(super) fn landed(stage: Stage<'_>, scene: &str) -> Result<f64, BuildError> {
    let [_, foot] = stage.reach(scene, stage.content(), ["origin", "foot"])?;
    Ok(PAN_UNDER - foot)
}

/// Seconds at which the cap starts to turn on its thread, starts aside, ends
/// its lift and is outside the frame.
const UNCAPPING: [f64; 4] = [0.5, 1.05, 1.2, 1.4];
/// Seconds between which the packet rises out of the tube.
const RISING: (f64, f64) = (0.95, 1.4);
/// Seconds at which the packet draws back, is carried, starts down, leans the
/// most and hovers over the pan.
const CARRYING: [f64; 5] = [1.4, 1.55, 1.91, 2.18, 2.45];
/// Seconds between which the scanner reads the code of the balance.
const READING: (f64, f64) = (2.6, 4.05);
/// Seconds at which the packet drops and lands on the pan.
const WEIGHING: (f64, f64) = (4.1, 4.25);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (4.95, 5.27);

/// Adds the steps by which the cap is unscrewed, its ribs going round its
/// grip while it rises on its thread, lifts straight off the tube and leaves
/// by the top. It goes aside and tilts from the middle of its lift on, and
/// goes on up once the lift ends.
fn uncapped(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [turns, aside, lifted, gone] = UNCAPPING;
    let (away, turned) = CAP_AWAY;
    scene
        .step("cap-off", &["cap"], turns, lifted, Params::new().with("turns", CAP_TWIST))
        .step(
            "tween",
            &["cap"],
            aside,
            gone,
            Params::new()
                .with("translate", [away[0], 0.0])
                .with("rotate", turned)
                .with("easing", GLIDE),
        )
        .step(
            "tween",
            &["cap"],
            lifted,
            gone,
            Params::new().with("translate", [0.0, away[1] + UNSCREWED]).with("easing", ARRIVE),
        )
}

/// Adds the steps by which `sample` rises out of the tube, draws back and
/// tilts, travels to the balance with the camera, leaning forward as it comes
/// down, and hovers upright over the pan.
fn carried<'a>(scene: SceneBuilder<'a>, thing: &str, landed: f64) -> SceneBuilder<'a> {
    let [draws, leaves, lowers, leans, hovers] = CARRYING;
    let (back, tilt) = DRAW_BACK;
    let mut scene = scene
        .step(
            "tween",
            &[thing],
            RISING.0,
            RISING.1,
            Params::new().with("translate", [0.0, -CLEAR]).with("easing", GLIDE),
        )
        .step(
            "tween",
            &[thing],
            draws,
            leaves,
            Params::new().with("translate", [back, 0.0]).with("rotate", tilt).with("easing", SWAY),
        )
        .step(
            "tween",
            &[thing],
            leaves,
            hovers,
            Params::new().with("translate", [-BESIDE - back, 0.0]).with("easing", GLIDE),
        )
        .step("camera", &["balance"], leaves, hovers, Params::new().with("easing", GLIDE))
        .step(
            "tween",
            &[thing],
            lowers,
            hovers,
            Params::new().with("translate", [0.0, CLEAR - landed - HOVER]).with("easing", SWAY),
        );
    for (start, end, by) in
        [(leaves, lowers, -2.0 * tilt), (lowers, leans, tilt - LEAN), (leans, hovers, LEAN)]
    {
        scene = scene.step(
            "tween",
            &[thing],
            start,
            end,
            Params::new().with("rotate", by).with("easing", SWAY),
        );
    }
    scene
}

/// Composes the scene of `sample` taken out of its tube and weighed. The
/// camera opens on the capped tube, which stands beside the balance. The cap
/// is unscrewed and leaves by the top. The sample rises out of the tube and
/// travels to the balance, the camera with it, to hover over the pan. The
/// scanner reads the code of the balance. The sample drops on the pan, which
/// gives under it while the display swings and settles, and the check
/// confirms.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn packet_weigh(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    let scanner = balance::scanner(stage, "packet-weigh")?;
    let (drops, lands) = WEIGHING;
    let thing = stage.thing();
    let landed = landed(stage, "packet-weigh")?;
    let scene = stage
        .scene("packet-weigh", Duration::from_millis(5770))
        .seam(Duration::ZERO, Duration::from_millis(200))
        .camera("tube", 1.0);
    let scene = balance::weighing(scene, 0.0)
        .instance_spec(balance::tube())
        .instance_spec(stage.placed([0.0, 0.0]).inside("tube"))
        .instance_spec(balance::cap());
    let scene = scanner
        .placed(scene)
        .instance_spec(InstanceSpec::scene("check", "check", CHECK.0).scale(CHECK.1));
    let scene = scanner.reads(carried(uncapped(scene), thing, landed), READING.0, READING.1).step(
        "tween",
        &[thing],
        drops,
        lands,
        Params::new().with("translate", [0.0, HOVER]).with("easing", GRAVITY),
    );
    balance::weighed(scene, &[thing], 0.0, lands)
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
