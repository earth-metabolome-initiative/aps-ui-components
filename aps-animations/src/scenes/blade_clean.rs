//! The scene of the blade cleaned before a cut.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
};

use super::{FRAME, GLIDE};

/// Where the tip of the blade lies, and the scale of the scalpel.
const SCALPEL: ([f64; 2], f64) = ([20.0, 172.0], 1.7);
/// Where the sheet of paper waits open above the blade.
const SHEET: [f64; 2] = [64.0, 125.0];
/// Offset from where it waits at which the sheet lies on the back of the
/// blade.
const ONTO: [f64; 2] = [16.0, 58.0];
/// Where the wash bottle stands as it pours, which puts the mouth of its
/// tilted spout over the sheet.
const BOTTLE: [f64; 2] = [129.249_325, 102.280_451];
/// Offset from there at which the bottle waits outside the frame.
const AWAY: [f64; 2] = [150.0, -150.0];
/// Degrees the bottle is tilted by as it pours.
const TILT: f64 = -18.0;
/// Where a drop grows, under the mouth of the spout.
const DROP: [f64; 2] = [72.0, 71.5];
/// Units a drop falls by, down to the sheet.
const FALL: f64 = 36.0;
/// Offset of a stroke of the paper, from the handle to the tip of the blade.
const STROKE: [f64; 2] = [-52.0, 0.0];
/// Offset the paper draws back by before it is thrown, and the degrees it
/// turns by there.
const BACK: ([f64; 2], f64) = ([6.0, -12.0], -10.0);
/// Offset from the end of its last stroke at which the thrown paper ends,
/// below the frame, and the degrees it is turned by there.
const THROWN: ([f64; 2], f64) = ([-24.0, 110.0], -150.0);
/// Radius of the glint in its drawing.
const GLINT: f64 = 13.0;
/// Where each sparkle stands around the blade, and its radius.
const SPARKLES: [([f64; 2], f64); 3] =
    [([52.0, 150.0], 9.0), ([80.0, 140.0], 6.0), ([30.0, 198.0], 5.0)];
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 40.0], 0.75);

/// Composes the scene of the blade cleaned before a cut. The scalpel lies
/// across the frame under a sheet of paper. A wash bottle tilts in and wets
/// the sheet with two drops. The sheet comes down onto the back of the blade,
/// folds in two over it, wipes it twice from the handle to the tip and is
/// thrown out of the frame. Three sparkles twinkle around the blade and the
/// check confirms it.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `scalpel`, `wipe`, `drop`,
/// `wash-bottle`, `glint` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn blade_clean(registry: &Registry, theme: &Theme) -> Result<Built<StandardScene>, BuildError> {
    let sparkles = ["sparkle-0", "sparkle-1", "sparkle-2"];
    let mut scene =
        SceneBuilder::new("blade-clean", FRAME, Duration::from_millis(5450), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .instance_spec(InstanceSpec::new("scalpel", "scalpel", SCALPEL.0).scale(SCALPEL.1))
            .instance("sheet", "wipe", SHEET)
            .instance("drop-0", "drop", DROP)
            .instance("drop-1", "drop", DROP)
            .instance("bottle", "wash-bottle", BOTTLE);
    for (sparkle, (place, radius)) in sparkles.into_iter().zip(SPARKLES) {
        scene =
            scene.instance_spec(InstanceSpec::new(sparkle, "glint", place).scale(radius / GLINT));
    }
    scene
        .instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1))
        .step(
            "wet",
            &["bottle", "sheet", "drop-0", "drop-1"],
            0.5,
            2.1,
            Params::new().with("from", AWAY).with("tilt", TILT).with("fall", FALL),
        )
        .step(
            "tween",
            &["sheet"],
            2.0,
            2.3,
            Params::new().with("translate", ONTO).with("easing", GLIDE),
        )
        .step("fold", &["sheet"], 2.35, 2.55, Params::new().with("part", "flap"))
        .step("wipe", &["sheet", "scalpel"], 2.65, 3.85, Params::new().with("stroke", STROKE))
        .step(
            "toss",
            &["sheet"],
            3.7,
            4.25,
            Params::new()
                .with("back", BACK.0)
                .with("cock", BACK.1)
                .with("to", THROWN.0)
                .with("turn", THROWN.1),
        )
        .step("twinkle", &sparkles, 3.95, 5.03, Params::new())
        .step("pop", &["check"], 4.45, 4.77, Params::new())
        .build()
}
