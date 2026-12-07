//! The scene of the tube and scan.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::FRAME;

/// The curve of a thing that leaves fast and lands softly, the way the `easing`
/// parameter of a step reads it.
const ARRIVE: &str = "bezier(0.22,1,0.36,1)";

/// The curve of a thing carried from one place to another, which speeds up and
/// slows down alike, the way the `easing` parameter of a step reads it.
const GLIDE: &str = "bezier(0.65,0,0.35,1)";

/// Where the mouth of the tube stands.
const MOUTH: [f64; 2] = [120.0, 58.0];
/// Units from where the packet waits above the tube down to where it rests in
/// it.
const FALL: f64 = 160.0;
/// Left, top, right and bottom of the brackets of the scanner around the code
/// of the tube.
const CODE: [f64; 4] = [62.0, 66.0, 178.0, 112.0];
/// Units between the brackets and the two ends of the way of the line of the
/// scanner.
const MARGIN: f64 = 6.0;
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([186.0, 44.0], 0.75);

/// Offset from its seat at which the cap waits hidden, and the degrees it is
/// turned by there.
const CAP_AWAY: ([f64; 2], f64) = ([95.0, -135.0], -14.0);
/// Offset from its seat at which the cap ends its swing.
const CAP_OVER: [f64; 2] = [7.0, -18.0];

/// Composes the scene of the tube and scan. The camera opens on the packet
/// above the tube and travels down with it, the packet drops in, the cap
/// swings over the mouth and is screwed on, the scanner reads the code and the
/// check confirms it.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `tube`, `packet`, `vented-cap`, `scan-bracket`, `scan-line` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn tube_scan(registry: &Registry, theme: &Theme) -> Result<Built<StandardScene>, BuildError> {
    let [left, top, right, bottom] = CODE;
    let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
    let brackets = ["bracket-0", "bracket-1", "bracket-2", "bracket-3"];
    let (check, scale) = CHECK;
    let mut scene =
        SceneBuilder::new("tube-scan", FRAME, Duration::from_millis(5400), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .camera("packet", 1.0)
            .instance_spec(InstanceSpec::new("tube", "tube", MOUTH).role("second"))
            .instance_spec(
                InstanceSpec::new("packet", "packet", [0.0, -FALL]).inside("tube").role("accent"),
            )
            .instance_spec(InstanceSpec::new("cap", "vented-cap", MOUTH).role("second").pose(
                PartState {
                    translate_x: CAP_AWAY.0[0],
                    translate_y: CAP_AWAY.0[1],
                    rotate: CAP_AWAY.1,
                    ..PartState::default()
                },
            ));
    for (bracket, corner) in brackets.into_iter().zip(corners) {
        scene = scene.instance(bracket, "scan-bracket", corner);
    }
    scene
        .instance("beam", "scan-line", [f64::midpoint(left, right), top + MARGIN])
        .instance_spec(InstanceSpec::new("check", "check", check).scale(scale))
        .step(
            "drop-in",
            &["packet", "tube"],
            0.5,
            1.65,
            Params::new().with("fall", FALL).with("part", "body"),
        )
        .step("camera", &["tube"], 0.75, 1.35, Params::new().with("easing", GLIDE))
        .step("fade", &["cap"], 1.6, 1.7, Params::new().with("to", 1.0).with("easing", "linear"))
        .step(
            "tween",
            &["cap"],
            1.7,
            2.1,
            Params::new()
                .with("translate", [CAP_OVER[0] - CAP_AWAY.0[0], 0.0])
                .with("easing", GLIDE),
        )
        .step(
            "tween",
            &["cap"],
            1.7,
            2.1,
            Params::new()
                .with("translate", [0.0, CAP_OVER[1] - CAP_AWAY.0[1]])
                .with("easing", ARRIVE),
        )
        .step(
            "tween",
            &["cap"],
            2.1,
            2.35,
            Params::new().with("rotate", -CAP_AWAY.1).with("easing", GLIDE),
        )
        .step("cap-on", &["cap"], 2.1, 2.8, Params::new())
        .step(
            "read-code",
            &["beam", "bracket-0", "bracket-1", "bracket-2", "bracket-3"],
            2.9,
            4.35,
            Params::new().with("travel", bottom - top - 2.0 * MARGIN),
        )
        .step("pop", &["check"], 4.4, 4.72, Params::new())
        .build()
}
