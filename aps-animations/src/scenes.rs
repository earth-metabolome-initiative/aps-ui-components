//! The scenes of the procedures, each composed from the drawings and the
//! animations of a registry.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Rect, Registry, SceneBuilder, StandardScene, Theme,
};

/// The curve of a thing carried from one place to another, which speeds up and
/// slows down alike, the way the `easing` parameter of a step reads it.
const GLIDE: &str = "bezier(0.65,0,0.35,1)";

/// The frame of every scene.
const FRAME: Rect = Rect::new(0.0, 0.0, 240.0, 240.0);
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

/// Composes the scene of the tube and scan. The camera opens on the packet
/// above the tube and travels down with it, the packet drops in, the cap is
/// seated, the scanner reads the code and the check confirms it.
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
            .instance_spec(InstanceSpec::new("cap", "vented-cap", MOUTH).role("second"));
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
        .step(
            "seat",
            &["cap", "tube"],
            1.6,
            2.8,
            Params::new()
                .with("from", [95.0, -135.0])
                .with("hover", [7.0, -18.0])
                .with("turn", -14.0)
                .with("part", "body"),
        )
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
