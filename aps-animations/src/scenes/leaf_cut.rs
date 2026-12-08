//! The scene of a leaf cut off the plant with a scalpel.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState, stdlib::timed::SLICE_CUT,
};

use super::{
    ARRIVE, FRAME, GLIDE, SWAY,
    plant::{PLANT, SCALE},
};

/// Where the mouth of the open filter stands under the leaf, and the scale of
/// the filter.
const FILTER: ([f64; 2], f64) = ([137.94, 129.958], 0.62);
/// Offset from there at which the filter waits before it comes under the leaf.
const ASIDE: [f64; 2] = [46.0, 18.0];
/// Offset the filter carries the leaf away by after the cut.
const CARRIED: [f64; 2] = [26.0, 8.0];
/// Where the leaf stands inside the drawing of the filter as the cut frees it,
/// which is where it hangs on the plant.
const FREED: [f64; 2] = [-38.370_968, -80.682_258];
/// Offset the leaf falls by inside the drawing of the filter.
const FALL: [f64; 2] = [21.454_032, 37.761_29];
/// Degrees the leaf turns by as it falls, which it lies turned by in the
/// filter from then on.
pub(super) const LAID: f64 = 27.886_267;
/// Units the filter gives by under the leaf.
const GIVE: f64 = 5.0;
/// Where the tip of the blade waits outside the frame, and the degrees the
/// scalpel is turned by there.
const SCALPEL: ([f64; 2], f64) = ([199.705_136, -1.0], -34.0);
/// Offset the scalpel goes by to the stalk of the leaf, and the degrees it
/// turns by on its way.
const REACH: ([f64; 2], f64) = ([-120.762_442, 93.499_277], -9.0);
/// Offset the blade presses into the stalk by, and the degrees it turns by.
const PRESS: ([f64; 2], f64) = ([-6.867_897, 13.595_293], 3.0);
/// Offset the blade draws through the stalk by.
const DRAW: [f64; 2] = [10.156_715, -6.564_385];
/// Offset the blade lifts off by after the cut, and the degrees it turns by.
const LIFT: ([f64; 2], f64) = ([41.538_033, -40.728_881], 2.0);
/// Seconds between which the scalpel plays.
const SLICE: (f64, f64) = (1.1, 3.09);
/// Degrees the top of the plant kicks by as the leaf leaves it.
const KICK: f64 = -5.0;
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 104.0], 0.75);
/// Degrees the top of the plant leans by in the breath the scene ends in.
const BREATH: f64 = -1.0;
/// Degrees the top of the plant has come back by when the scene ends, 0.4 s
/// into the 0.5 s of its way back, and the curve of that much of the way.
const BACK: (f64, &str) = (0.751_935, "bezier(0.37469,0,0.674175,0.606146)");

/// Composes the scene of a leaf cut off the plant with a scalpel. The plant
/// sways, the open filter comes under its leaf and the scalpel reaches the
/// stalk, presses in and draws through it. The leaf falls into the filter,
/// which gives under it, while the top of the plant springs back and the
/// scalpel leaves. The filter carries the leaf aside, the check confirms and
/// the plant sways again.
///
/// The plant has its leaf released from the start. One leaf rides the plant
/// until the cut and one lies inside the filter from the cut on.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `plant`, `filter`, `scalpel` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn leaf_cut_scalpel(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    let cut = SLICE.0 + SLICE_CUT;
    SceneBuilder::new("leaf-cut-scalpel", FRAME, Duration::from_millis(4600), registry, theme)
        .seam(Duration::ZERO, Duration::from_millis(200))
        .instance_spec(
            InstanceSpec::new("filter", "filter", FILTER.0).scale(FILTER.1).role("accent").pose(
                PartState { translate_x: ASIDE[0], translate_y: ASIDE[1], ..PartState::default() },
            ),
        )
        .instance_spec(InstanceSpec {
            released: ["leaf".to_owned()].into(),
            ..InstanceSpec::new("plant", "plant", PLANT).scale(SCALE)
        })
        .instance_spec(
            InstanceSpec::new("leaf-held", "plant/leaf", [0.0, 0.0])
                .attach("plant", "leaf")
                .role("sample"),
        )
        .instance_spec(
            InstanceSpec::new("leaf", "plant/leaf", FREED)
                .inside("filter")
                .scale(SCALE / FILTER.1)
                .role("sample"),
        )
        .instance_spec(
            InstanceSpec::new("scalpel", "scalpel", SCALPEL.0)
                .pose(PartState { rotate: SCALPEL.1, ..PartState::default() }),
        )
        .instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1))
        .step("sway", &["plant"], 0.0, 1.1, Params::new().with("part", "top").with("lean", 1.2))
        .step(
            "tween",
            &["filter"],
            0.5,
            1.1,
            Params::new().with("translate", [-ASIDE[0], -ASIDE[1]]).with("easing", ARRIVE),
        )
        .step(
            "slice",
            &["scalpel"],
            SLICE.0,
            SLICE.1,
            Params::new()
                .with("reach", REACH.0)
                .with("lean", REACH.1)
                .with("press", PRESS.0)
                .with("dig", PRESS.1)
                .with("draw", DRAW)
                .with("lift", LIFT.0)
                .with("roll", LIFT.1),
        )
        .step(
            "cross-fade",
            &["leaf-held", "leaf"],
            0.0,
            cut,
            Params::new().with("easing", "steps-1"),
        )
        .step(
            "recoil",
            &["plant"],
            cut,
            cut + 1.0,
            Params::new().with("part", "top").with("kick", KICK),
        )
        .step(
            "catch",
            &["leaf", "filter"],
            cut,
            cut + 0.7,
            Params::new().with("by", FALL).with("turn", LAID).with("give", GIVE),
        )
        .step(
            "tween",
            &["filter"],
            3.1,
            3.55,
            Params::new().with("translate", CARRIED).with("easing", GLIDE),
        )
        .step("pop", &["check"], 3.65, 3.97, Params::new())
        .step(
            "tween",
            &["plant"],
            3.7,
            4.2,
            Params::new().with("part", "top").with("rotate", BREATH).with("easing", SWAY),
        )
        .step(
            "tween",
            &["plant"],
            4.2,
            4.6,
            Params::new().with("part", "top").with("rotate", BACK.0).with("easing", BACK.1),
        )
        .build()
}
