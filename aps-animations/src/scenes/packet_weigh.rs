//! The scene of the packet taken out of its tube and weighed.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
};

use super::{
    ARRIVE, CAP_AWAY, CAP_OVER, DRAW_BACK, FRAME, GLIDE, GRAVITY, SWAY, TUBE_MOUTH,
    cold::jolted_part, scanner::Scanner,
};

/// Where the top of the empty pan stands.
const PAN: [f64; 2] = [120.0, 144.0];
/// Where the base of the balance stands.
const BASE: [f64; 2] = [44.0, 166.0];
/// Where the lines of the display start.
const DISPLAY: [f64; 2] = [60.0, 193.0];
/// The scanner on the code of the balance. Its line reaches to 4 units from
/// the brackets, as the one of the freezer does around a code 2 units
/// narrower.
const SCANNER: Scanner = Scanner {
    code: [155.0, 171.0, 199.0, 215.0],
    bracket: ("fine-bracket", 1.0),
    line: ("scan-bar", 18.0 / 17.0),
    margin: 7.0,
};
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 40.0], 0.75);
/// Units the camera travels by from the tube to the balance, and the packet
/// with it.
const TRAVEL: f64 = 200.0;
/// Where the mouth of the tube stands, beside the balance.
const TUBE: [f64; 2] = [TUBE_MOUTH[0] + TRAVEL, TUBE_MOUTH[1]];
/// Units the tube gives by, upwards, under the pull of its cap.
const PULL: f64 = 3.0;
/// Units the packet rises by until its foot clears the mouth of the tube.
const CLEAR: f64 = 131.5;
/// Units above where it rests in the tube that the packet stands at on the
/// empty pan.
const LANDED: f64 = 39.5;
/// Units above the pan that the packet drops from.
const HOVER: f64 = 14.0;
/// Degrees the packet leans forward by as it comes down over the pan.
const LEAN: f64 = 10.0;
/// Units down from where it stands empty that the pan gives by under the
/// packet, is at once it has come back the most and rests at.
const GIVING: [f64; 3] = [6.0, 1.0, 3.0];

/// Seconds at which the cap lifts off, hovers, leaves and is outside the
/// frame.
const UNCAPPING: [f64; 4] = [0.5, 0.7, 0.8, 1.2];
/// Seconds between which the packet rises out of the tube.
const RISING: (f64, f64) = (0.95, 1.4);
/// Seconds at which the packet draws back, is carried, starts down, leans the
/// most and hovers over the pan.
const CARRYING: [f64; 5] = [1.4, 1.55, 1.91, 2.18, 2.45];
/// Seconds between which the scanner reads the code of the balance.
const READING: (f64, f64) = (2.6, 4.05);
/// Seconds at which the packet drops, lands on the pan and rests on it.
const WEIGHING: [f64; 3] = [4.1, 4.25, 4.8];
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (4.95, 5.27);

/// Adds the steps by which the cap lifts off the tube, which gives under the
/// pull, hovers and leaves by the top right.
fn uncapped(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [lifts, hovers, leaves, gone] = UNCAPPING;
    let (away, turned) = CAP_AWAY;
    jolted_part(scene, "tube", "body", lifts, [0.0, -PULL])
        .step(
            "tween",
            &["cap"],
            lifts,
            hovers,
            Params::new()
                .with("translate", [CAP_OVER[0], 0.0])
                .with("rotate", turned)
                .with("easing", GLIDE),
        )
        .step(
            "tween",
            &["cap"],
            lifts,
            hovers,
            Params::new().with("translate", [0.0, CAP_OVER[1]]).with("easing", ARRIVE),
        )
        .step(
            "tween",
            &["cap"],
            leaves,
            gone,
            Params::new()
                .with("translate", [away[0] - CAP_OVER[0], away[1] - CAP_OVER[1]])
                .with("easing", GLIDE),
        )
}

/// Adds the steps by which the packet rises out of the tube, draws back and
/// tilts, travels to the balance with the camera, leaning forward as it comes
/// down, and hovers upright over the pan.
fn carried(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [draws, leaves, lowers, leans, hovers] = CARRYING;
    let (back, tilt) = DRAW_BACK;
    let mut scene = scene
        .step(
            "tween",
            &["packet"],
            RISING.0,
            RISING.1,
            Params::new().with("translate", [0.0, -CLEAR]).with("easing", GLIDE),
        )
        .step(
            "tween",
            &["packet"],
            draws,
            leaves,
            Params::new().with("translate", [back, 0.0]).with("rotate", tilt).with("easing", SWAY),
        )
        .step(
            "tween",
            &["packet"],
            leaves,
            hovers,
            Params::new().with("translate", [-TRAVEL - back, 0.0]).with("easing", GLIDE),
        )
        .step("camera", &["balance"], leaves, hovers, Params::new().with("easing", GLIDE))
        .step(
            "tween",
            &["packet"],
            lowers,
            hovers,
            Params::new().with("translate", [0.0, CLEAR - LANDED - HOVER]).with("easing", SWAY),
        );
    for (start, end, by) in
        [(leaves, lowers, -2.0 * tilt), (lowers, leans, tilt - LEAN), (leans, hovers, LEAN)]
    {
        scene = scene.step(
            "tween",
            &["packet"],
            start,
            end,
            Params::new().with("rotate", by).with("easing", SWAY),
        );
    }
    scene
}

/// Composes the scene of the packet taken out of its tube and weighed. The
/// camera opens on the capped tube, which stands beside the balance. The cap
/// lifts off and leaves by the top right. The packet rises out of the tube and
/// travels to the balance, the camera with it, to hover over the pan. The
/// scanner reads the code of the balance. The packet drops on the pan, which
/// gives under it while the display swings and settles, and the check
/// confirms.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `balance-pan`, `balance`,
/// `balance-level`, `balance-wave`, `tube`, `packet`, `vented-cap`,
/// `fine-bracket`, `scan-bar` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn packet_weigh(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    let [drops, lands, rests] = WEIGHING;
    let [gives, back, settled] = GIVING;
    let scene =
        SceneBuilder::new("packet-weigh", FRAME, Duration::from_millis(5950), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .camera("tube", 1.0)
            .instance("pan", "balance-pan", PAN)
            .instance("balance", "balance", BASE)
            .instance("level", "balance-level", DISPLAY)
            .instance("wave", "balance-wave", DISPLAY)
            .instance_spec(InstanceSpec::new("tube", "tube", TUBE).role("second"))
            .instance_spec(
                InstanceSpec::new("packet", "packet", [0.0, 0.0]).inside("tube").role("accent"),
            )
            .instance_spec(InstanceSpec::new("cap", "vented-cap", TUBE).role("second"));
    let scene = SCANNER
        .placed(scene)
        .instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1));
    SCANNER
        .reads(carried(uncapped(scene)), READING.0, READING.1)
        .step(
            "tween",
            &["packet"],
            drops,
            lands,
            Params::new().with("translate", [0.0, HOVER]).with("easing", GRAVITY),
        )
        .step(
            "weigh",
            &["level", "wave", "pan", "packet"],
            lands,
            rests,
            Params::new().with("gives", gives).with("back", back).with("rests", settled),
        )
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
