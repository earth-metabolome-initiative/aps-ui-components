//! The scenes of a part cut off the plant or the tree, with a scalpel, with
//! scissors and with a gouge.

use core::time::Duration;

use svgoat::{
    BuildError, Built, Hinge, Hold, InstanceSpec, Mechanics, Params, Registry, SceneBuilder,
    StandardScene, Theme, state::PartState, stdlib::timed::SLICE_CUT,
};

use super::{
    ARRIVE, FRAME, GLIDE, GRAVITY, SWAY, after,
    plant::{self, PLANT, SCALE},
};
use crate::motions::{GOUGE_CUT, GOUGE_SET, SNIP_CUT};

/// Where the mouth of the open filter stands under the part, and the scale of
/// the filter.
const FILTER: ([f64; 2], f64) = ([137.94, 129.958], 0.62);
/// Offset from there at which the filter waits before it comes under the part.
const ASIDE: [f64; 2] = [46.0, 18.0];
/// Offset the filter carries the part away by after the cut.
const CARRIED: [f64; 2] = [26.0, 8.0];
/// Swings a second of the filter on the hand that holds it, and the share of
/// the damping that would stop a swing without overshoot.
const HELD: (f64, f64) = (5.0, 0.3);
/// Second at which a lifted plant leaves for the cut, and the time its way
/// takes, which every later beat of its scene comes later by.
const LIFTING: (f64, Duration) = (0.5, Duration::from_millis(600));
/// Seconds between which a lifted plant slides on its way to the cut, and the
/// curve of the slide.
const SLIDING: (f64, f64, &str) = (0.56, 0.92, "bezier(0.528,0,0.607,0.95)");
/// Swings a second of the roots of a lifted plant on its foot, and the
/// degrees past its set at which their hinge takes a new set, which lets them
/// hang by their weight however the plant is turned.
const ROOTS: (f64, f64) = (7.0, 1.0);
/// Stiffness of the material of the stem of a lifted plant, which is carried
/// by its foot.
const STEM: f64 = 6.0e10;
/// The two halves of the bend of the top of the plant for the cut, each with
/// the seconds between which it plays and its curve. The two curves are the
/// halves of the curve the plant sways by.
const BENDING: [(f64, f64, &str); 2] =
    [(1.1, 1.375, "bezier(0.37,0,0.685,0.5)"), (1.375, 1.65, "bezier(0.315,0.5,0.63,1)")];
/// Share of the damping that would stop a swing without overshoot of a plant
/// that is bent over for its cut, which stills it by the end of the scene
/// after the cut lets it spring back, and the strain at the outer edge of its
/// stem up to which the stem takes no set, so that it springs back whole.
const SPRUNG: (f64, f64) = (0.3, 0.15);
/// Seconds after the cut for which a plant that is bent over is still held
/// there, which lets the part fall clear before the stem springs back.
const CLEARING: f64 = 0.26;
/// Seconds between which the tool plays.
const CUTTING: (f64, f64) = (1.1, 3.09);
/// Where the pivot of the scissors waits outside the frame, the degrees the
/// scissors are turned by there and the degrees each blade stands open by.
const SCISSORS: ([f64; 2], f64, f64) = ([312.0, -84.0], -30.0, 4.0);
/// Degrees each blade opens by on the way to the stalk, opens further by as
/// the scissors poise, shuts by on the stalk and springs open by as the
/// scissors draw off.
const BLADES: [f64; 4] = [13.0, 4.0, 20.0, 11.0];
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 104.0], 0.75);
/// Share of the damping that would stop a swing of the tree without
/// overshoot.
const TRUNK: f64 = 0.12;
/// Swings a second of the strip of bark on the far end of its cut.
const BARK_RING: f64 = 12.0;

/// A part of the plant that a cut takes.
struct Taken {
    /// Name of the drawing of the plant the part grows on.
    plant: &'static str,
    /// How that plant answers the wind and what it bears.
    answers: fn() -> Mechanics,
    /// Name of the part in the drawing of the plant.
    part: &'static str,
    /// Parts of it that stand in a role of their own, each with that role.
    /// The rest of it stands in the role of the sample.
    roles: &'static [(&'static str, &'static str)],
    /// Where the foot of the plant stands as the scene opens.
    stands: [f64; 2],
    /// Named point of the plant that is pulled aside for the cut, which bends
    /// the plant over, and the offset it is pulled by in each half of the
    /// bend, when it is. The two offsets follow the arc the tip of a bending
    /// stem goes by, which keeps the stem at its length.
    pulled: Option<(&'static str, [[f64; 2]; 2])>,
    /// Where the filter stands against the plant.
    depth: Depth,
    /// Units below its place under a leaf at which the filter stands under
    /// the part, which it rises by as it carries the part away.
    lowered: f64,
    /// The way the plant is carried to the cut, when it is lifted out of the
    /// ground.
    lifted: Option<Lifted>,
    /// Swings a second of the part on the cut of its stalk, when it swings
    /// there.
    swings: Option<f64>,
    /// Stiffness of the material of the stalk that bears the part, when it
    /// is softer than the plant.
    stalk: Option<f64>,
}

/// Where the filter stands against the plant and the part the plant bears.
enum Depth {
    /// Behind the plant.
    Behind,
    /// Behind the plant and in front of the ground it stands in, which is a
    /// part of the drawing of the plant.
    BeforeGround,
    /// In front of the plant.
    InFront,
}

/// A plant lifted out of the ground, which opens upright and is carried to
/// the cut.
struct Lifted {
    /// Offset the plant slides by on its way to the cut.
    slides: [f64; 2],
    /// Degrees the plant turns by about its flower on that way.
    tilts: f64,
}

/// The right leaf of the plant.
const LEAF: Taken = Taken {
    plant: "plant",
    answers: plant::mechanics,
    part: "leaf",
    roles: &[],
    stands: PLANT,
    pulled: None,
    depth: Depth::Behind,
    lowered: 0.0,
    lifted: None,
    swings: None,
    stalk: Some(6.0e9),
};

/// The flower of the plant, with the stem above the cut.
const FLOWER: Taken = Taken {
    plant: "plant",
    answers: plant::mechanics,
    part: "flower",
    roles: &[("halo", "bloom"), ("head", "bloom")],
    stands: PLANT,
    pulled: Some(("flower", [[23.8475, 2.75], [23.8475, 10.25]])),
    depth: Depth::InFront,
    lowered: 12.0,
    lifted: None,
    swings: None,
    stalk: None,
};

/// The root that hangs to the right of the lifted plant, beyond its cut.
const ROOT: Taken = Taken {
    plant: "lifted-plant",
    answers: plant::mechanics,
    part: "root",
    roles: &[],
    stands: [57.0, 135.0],
    pulled: None,
    depth: Depth::Behind,
    lowered: 0.0,
    lifted: Some(Lifted { slides: [-31.223_564, -0.6], tilts: -60.0 }),
    swings: None,
    stalk: None,
};

/// The cluster of berries that hangs from the right stalk of the plant that
/// bears them, with the stalk beyond the cut.
const FRUIT: Taken = Taken {
    plant: "fruiting-plant",
    answers: plant::mechanics,
    part: "fruit",
    roles: &[("berries", "berry")],
    stands: [72.0, 148.4],
    pulled: None,
    depth: Depth::BeforeGround,
    lowered: 15.0,
    lifted: None,
    swings: Some(1.5),
    stalk: Some(6.0e9),
};

/// The strip of bark on the flank of the tree, which turns on the far end of
/// its cut.
const BARK: Taken = Taken {
    plant: "tree",
    answers: tree,
    part: "bark",
    roles: &[("bark", "bark")],
    stands: [79.425, 153.1],
    pulled: None,
    depth: Depth::Behind,
    lowered: 0.0,
    lifted: None,
    swings: Some(BARK_RING),
    stalk: None,
};

/// Returns how the tree answers the wind and the gouge. Its trunk bends, far
/// less than a stem by its width.
fn tree() -> Mechanics {
    Mechanics::default().damping(TRUNK)
}

impl Taken {
    /// Returns the filter and the plant as bodies, in the order they are
    /// drawn in. The plant bears the part, which stands in the role of the
    /// sample. The ground is released from the plant when the filter stands
    /// in front of the ground alone, and then stands as an instance of its
    /// own.
    fn grown(&self, filter: InstanceSpec) -> Vec<InstanceSpec> {
        let mut mechanics = (self.answers)();
        if let Some(stiffness) = self.stalk {
            mechanics = mechanics.part_modulus("stalk", stiffness);
        }
        if let Some(ring) = self.swings {
            mechanics = mechanics.hinge(self.part, Hinge::new(ring));
        }
        if self.lifted.is_some() {
            mechanics = mechanics
                .part_modulus("top", STEM)
                .hinge("roots", Hinge::new(ROOTS.0).yielding(ROOTS.1));
        }
        if self.pulled.is_some() {
            mechanics = mechanics.damping(SPRUNG.0).part_yield_strain("top", SPRUNG.1);
        }
        let ground = matches!(self.depth, Depth::BeforeGround).then(|| {
            InstanceSpec::new("ground", format!("{}/ground", self.plant), self.stands).scale(SCALE)
        });
        let plant = InstanceSpec {
            released: ground.iter().map(|_| "ground".to_owned()).collect(),
            ..InstanceSpec::new("plant", self.plant, self.stands)
                .scale(SCALE)
                .part_role(self.part, "sample")
                .mechanics(mechanics)
        };
        let plant =
            self.roles.iter().fold(plant, |plant, &(part, role)| plant.part_role(part, role));
        if matches!(self.depth, Depth::InFront) {
            vec![plant, filter]
        } else {
            ground.into_iter().chain([filter, plant]).collect()
        }
    }
}

impl Lifted {
    /// Adds the steps that carry the plant to the cut in `wait` seconds. The
    /// plant turns about its flower and slides, and its roots follow by their
    /// weight.
    fn carried<'a>(&self, scene: SceneBuilder<'a>, wait: f64) -> SceneBuilder<'a> {
        scene
            .step(
                "tween",
                &["plant"],
                LIFTING.0,
                after(LIFTING.0, wait),
                Params::new().with("rotate", self.tilts).with("easing", SWAY),
            )
            .step(
                "tween",
                &["plant"],
                SLIDING.0,
                SLIDING.1,
                Params::new().with("translate", self.slides).with("easing", SLIDING.2),
            )
    }
}

/// The way a scalpel goes through a stalk.
struct Stroke {
    /// Where the tip of the blade waits outside the frame, and the degrees
    /// the scalpel is turned by there.
    waits: ([f64; 2], f64),
    /// Offset the scalpel goes by to the stalk, and the degrees it turns by
    /// on its way.
    reach: ([f64; 2], f64),
    /// Offset the blade presses into the stalk by, and the degrees it turns
    /// by.
    press: ([f64; 2], f64),
    /// Offset the blade draws through the stalk by.
    draw: [f64; 2],
    /// Offset the blade lifts off by after the cut, and the degrees it turns
    /// by.
    lift: ([f64; 2], f64),
}

/// The way the scalpel goes through the stalk of the leaf.
const LEAF_STROKE: Stroke = Stroke {
    waits: ([199.705_136, -1.0], -34.0),
    reach: ([-120.762_442, 93.499_277], -9.0),
    press: ([-6.867_897, 13.595_293], 3.0),
    draw: [10.156_715, -6.564_385],
    lift: ([41.538_033, -40.728_881], 2.0),
};

/// The way the scalpel goes through the stem under the flower, which is bent
/// over.
const FLOWER_STROKE: Stroke = Stroke {
    waits: ([241.760_292, 54.038_64], -4.0),
    reach: ([-172.398_438, 24.305_936], -9.0),
    press: ([1.041_889, 5.908_847], 3.0),
    draw: [25.865_474, -3.037_641],
    lift: ([56.337_433, -14.503_229], 2.0),
};

/// The way the scalpel goes through the root of the lifted plant.
const ROOT_STROKE: Stroke = Stroke {
    waits: ([259.008_441, 4.872_063], -24.0),
    reach: ([-131.823_801, 69.180_304], -9.0),
    press: ([-7.932_31, 11.507_924], 3.0),
    draw: [12.334_351, -5.389_19],
    lift: ([47.979_473, -32.897_114], 2.0),
};

/// The way the scalpel goes through the stalk that bears the berries.
const FRUIT_STROKE: Stroke = Stroke {
    waits: ([242.508_073, 17.655_698], -14.0),
    reach: ([-139.247_243, 44.296_785], -9.0),
    press: ([-11.103_576, 10.426_438], 3.0),
    draw: [11.789_342, -2.694_703],
    lift: ([52.963_081, -24.065_785], 2.0),
};

/// The way a gouge goes under a strip.
struct Prying {
    /// Where the edge of the blade waits outside the frame, and the degrees
    /// the gouge is turned by there.
    waits: ([f64; 2], f64),
    /// Offset the gouge goes by to the strip, and the degrees it turns by on
    /// its way.
    reach: ([f64; 2], f64),
    /// Offset the edge goes onto the cut by, and the degrees the gouge turns
    /// by.
    set: ([f64; 2], f64),
    /// Offset the edge pushes under the strip by, to the far end of the cut.
    push: [f64; 2],
    /// Offset the gouge runs on by after the cut.
    run: [f64; 2],
}

/// The way the gouge goes under the strip of bark, down the flank of the
/// tree.
const BARK_PRYING: Prying = Prying {
    waits: ([203.187_085, -21.237_085], -39.0),
    reach: ([-106.773_124, 106.773_124], -2.0),
    set: ([-6.363_961, 6.363_961], -4.0),
    push: [0.0, 28.9],
    run: [0.0, 3.5],
};

/// A stretch of the way of a tool over which its blade carries a named point
/// of the part along.
struct Carry {
    /// Name of the point.
    point: &'static str,
    /// Offset the blade carries the point by.
    by: [f64; 2],
    /// Seconds into the animation of the tool between which it does.
    span: (f64, f64),
    /// The curve the point goes by.
    easing: &'static str,
}

/// Seconds into the animation of the gouge at which it has turned the strip
/// of bark out by half, since it pushes the way a thing falls.
const HALF_OUT: f64 = GOUGE_SET + (GOUGE_CUT - GOUGE_SET) * core::f64::consts::FRAC_1_SQRT_2;
/// The curve of a thing that falls, over the half of its way it covers last.
const FALLEN: &str = "bezier(0.333,0.276,0.667,0.609)";
/// Seconds the gouge takes to flick the strip of bark off.
const FLICK: f64 = 0.12;

/// The stretches over which the blade of the gouge carries the strip of bark
/// along. As it pushes under the strip it lifts the upper end, which turns
/// the strip out on its far end by 14 degrees. The two offsets follow the
/// arc that end goes by, 7 degrees each, which keeps the strip on its far
/// end. Once it has cut the strip it flicks it by its middle, up and towards
/// the filter.
const BARK_CARRIES: [Carry; 3] = [
    Carry { point: "cut", by: [3.522_02, 0.215_415], span: (GOUGE_SET, HALF_OUT), easing: GRAVITY },
    Carry { point: "cut", by: [3.469_52, 0.643_039], span: (HALF_OUT, GOUGE_CUT), easing: FALLEN },
    Carry {
        point: "bark",
        by: [10.0, -8.0],
        span: (GOUGE_CUT, GOUGE_CUT + FLICK),
        easing: GRAVITY,
    },
];

/// A tool that cuts a part off the plant.
struct Tool {
    /// The tool where it waits outside the frame.
    held: InstanceSpec,
    /// The animation that plays it, a blade that cuts and goes back to where
    /// it waited.
    animation: &'static str,
    /// What that animation takes.
    params: Params,
    /// Seconds into that animation at which the part is cut.
    cut: f64,
    /// Whether the tool is drawn behind the plant, as one that goes under
    /// the part it lifts.
    under: bool,
    /// The stretches of its way over which its blade carries the part along.
    carries: &'static [Carry],
}

/// The way scissors close on a stalk.
struct Closing {
    /// Offset the scissors go by to the stalk, and the degrees they turn by
    /// on their way.
    near: ([f64; 2], f64),
    /// Offset the scissors draw back by as their blades open wide, and the
    /// degrees they turn by.
    poise: ([f64; 2], f64),
    /// Offset the scissors go onto the stalk by, and the degrees they turn
    /// by.
    bite: ([f64; 2], f64),
    /// Offset the scissors draw off by after the cut, and the degrees they
    /// turn by.
    off: ([f64; 2], f64),
}

/// The way the scissors close on the stalk of the leaf.
const LEAF_CLOSING: Closing = Closing {
    near: ([-179.426_116, 145.204_142], -13.0),
    poise: ([4.596_267, -3.856_726], -2.0),
    bite: ([-13.788_8, 11.570_177], 5.0),
    off: ([12.256_711, -10.284_602], -2.0),
};

/// The way the scissors close on the root of the lifted plant.
const ROOT_CLOSING: Closing = Closing {
    near: ([-124.180_513, 135.169_178], -3.0),
    poise: ([5.196_152, -3.0], -2.0),
    bite: ([-15.588_457, 9.0], 5.0),
    off: ([13.856_406, -8.0], -2.0),
};

/// The way the scissors close on the stalk that bears the berries.
const FRUIT_CLOSING: Closing = Closing {
    near: ([-147.638_77, 134.887_623], 7.0),
    poise: ([5.638_156, -2.052_121], -2.0),
    bite: ([-16.914_467, 6.156_363], 5.0),
    off: ([15.035_082, -5.472_322], -2.0),
};

impl Tool {
    /// Returns the scalpel that goes through a stalk by `stroke`.
    fn scalpel(stroke: &Stroke) -> Self {
        Self {
            held: InstanceSpec::new("scalpel", "scalpel", stroke.waits.0)
                .pose(PartState { rotate: stroke.waits.1, ..PartState::default() }),
            animation: "slice",
            params: Params::new()
                .with("reach", stroke.reach.0)
                .with("lean", stroke.reach.1)
                .with("press", stroke.press.0)
                .with("dig", stroke.press.1)
                .with("draw", stroke.draw)
                .with("lift", stroke.lift.0)
                .with("roll", stroke.lift.1),
            cut: SLICE_CUT,
            under: false,
            carries: &[],
        }
    }

    /// Returns the scissors that close on a stalk by `closing`.
    fn scissors(closing: &Closing) -> Self {
        let (place, turned, open) = SCISSORS;
        let [gape, wide, shut, spring] = BLADES;
        Self {
            held: InstanceSpec::new("scissors", "scissors", place)
                .pose(PartState { rotate: turned, ..PartState::default() })
                .part("upper", PartState { rotate: open, ..PartState::default() })
                .part("lower", PartState { rotate: -open, ..PartState::default() }),
            animation: "snip",
            params: Params::new()
                .with("reach", closing.near.0)
                .with("lean", closing.near.1)
                .with("poise", closing.poise.0)
                .with("tilt", closing.poise.1)
                .with("bite", closing.bite.0)
                .with("dig", closing.bite.1)
                .with("lift", closing.off.0)
                .with("roll", closing.off.1)
                .with("gape", gape)
                .with("wide", wide)
                .with("shut", shut)
                .with("spring", spring),
            cut: SNIP_CUT,
            under: false,
            carries: &[],
        }
    }

    /// Returns the gouge that goes under a strip by `prying` and carries it
    /// along over `carries`.
    fn gouge(prying: &Prying, carries: &'static [Carry]) -> Self {
        Self {
            held: InstanceSpec::new("gouge", "gouge", prying.waits.0)
                .pose(PartState { rotate: prying.waits.1, ..PartState::default() }),
            animation: "gouge",
            params: Params::new()
                .with("reach", prying.reach.0)
                .with("lean", prying.reach.1)
                .with("set", prying.set.0)
                .with("dig", prying.set.1)
                .with("push", prying.push)
                .with("run", prying.run),
            cut: GOUGE_CUT,
            under: true,
            carries,
        }
    }
}

/// Composes the scene of `taken` cut off the plant with `tool`, named after
/// the two. The plant and the filter are bodies. The plant sways in a breath
/// of wind, and a lifted one is carried to the cut, which every later beat
/// comes later by. The open filter comes under the part, while a plant that
/// is pulled bends over and is held there until the part has fallen clear.
/// The tool cuts the stalk, which frees the part as an instance named after
/// it. The part falls into the filter, which gives under it, while what bore
/// it settles and the tool leaves. The filter carries the part aside and the
/// check confirms.
fn cut(
    registry: &Registry,
    theme: &Theme,
    taken: &Taken,
    tool: Tool,
) -> Result<Built<StandardScene>, BuildError> {
    let wait = taken.lifted.as_ref().map_or(Duration::ZERO, |_| LIFTING.1);
    let late = |seconds: f64| after(seconds, wait.as_secs_f64());
    let cut = late(CUTTING.0 + tool.cut);
    let tool_id = tool.held.id.clone();
    let name = format!("{}-cut-{tool_id}", taken.part);
    let under = [FILTER.0[0], FILTER.0[1] + taken.lowered];
    let filter = InstanceSpec::new("filter", "filter", under)
        .scale(FILTER.1)
        .role("accent")
        .pose(PartState { translate_x: ASIDE[0], translate_y: ASIDE[1], ..PartState::default() })
        .mechanics(Mechanics::default().hold(Hold::new(HELD.0, HELD.1)));
    let check = InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1);
    let mut cast = taken.grown(filter);
    let over =
        cast.iter().position(|grown| tool.under && grown.id == "plant").unwrap_or(cast.len());
    cast.insert(over, tool.held);
    cast.push(check);
    let scene = cast.into_iter().fold(
        SceneBuilder::new(name, FRAME, Duration::from_millis(4600) + wait, registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200)),
        SceneBuilder::instance_spec,
    );
    let scene = plant::swayed(scene);
    let scene = match &taken.lifted {
        Some(lifted) => lifted.carried(scene, wait.as_secs_f64()),
        None => scene,
    };
    let scene = match taken.pulled {
        Some((point, halves)) => {
            BENDING
                .into_iter()
                .zip(halves)
                .fold(scene, |scene, ((from, until, easing), by)| {
                    scene.step(
                        "pull",
                        &["plant"],
                        late(from),
                        late(until),
                        Params::new().with("point", point).with("by", by).with("easing", easing),
                    )
                })
                .step(
                    "pull",
                    &["plant"],
                    late(BENDING[1].1),
                    late(CUTTING.0 + tool.cut + CLEARING),
                    Params::new().with("point", point).with("by", [0.0, 0.0]),
                )
        }
        None => scene,
    };
    let scene = tool.carries.iter().fold(scene, |scene, carry| {
        scene.step(
            "pull",
            &["plant"],
            late(CUTTING.0 + carry.span.0),
            late(CUTTING.0 + carry.span.1),
            Params::new()
                .with("point", carry.point)
                .with("by", carry.by)
                .with("easing", carry.easing),
        )
    });
    scene
        .step(
            "tween",
            &["filter"],
            late(0.5),
            late(1.1),
            Params::new().with("translate", [-ASIDE[0], -ASIDE[1]]).with("easing", ARRIVE),
        )
        .step(tool.animation, &[tool_id.as_str()], late(CUTTING.0), late(CUTTING.1), tool.params)
        .step(
            "release",
            &["plant"],
            cut,
            cut,
            Params::new().with("part", taken.part).with("as", taken.part),
        )
        .step(
            "tween",
            &["filter"],
            late(3.1),
            late(3.55),
            Params::new()
                .with("translate", [CARRIED[0], CARRIED[1] - taken.lowered])
                .with("easing", GLIDE),
        )
        .step("pop", &["check"], late(3.65), late(3.97), Params::new())
        .build()
}

/// Composes the scene of a leaf cut off the plant with a scalpel. The plant
/// sways, the open filter comes under its leaf and the scalpel reaches the
/// stalk, presses in and draws through it. The leaf falls into the filter,
/// which gives under it, while its stalk rises and the scalpel leaves. The
/// filter carries the leaf aside and the check confirms.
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
    cut(registry, theme, &LEAF, Tool::scalpel(&LEAF_STROKE))
}

/// Composes the scene of the flower cut off the plant with a scalpel. The
/// plant sways, then its flower is pulled over the open filter that comes
/// beside it, which bends its stem, and the scalpel reaches the stem under
/// the flower, presses in and draws through it. The flower falls into the
/// filter, which gives under it, while the stem springs back and the scalpel
/// leaves. The filter carries the flower aside and the check confirms.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `plant`, `filter`, `scalpel` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn flower_cut_scalpel(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    cut(registry, theme, &FLOWER, Tool::scalpel(&FLOWER_STROKE))
}

/// Composes the scene of a root cut off the lifted plant with a scalpel. The
/// plant opens upright, out of the ground, and is carried to the cut. It
/// turns about its flower while its roots trail it and then hang by their
/// weight. The open filter comes under the roots and the scalpel reaches the
/// root, presses in and draws through it. The root falls into the filter,
/// which gives under it, while the roots settle without it and the scalpel
/// leaves. The filter carries the root aside and the check confirms.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `lifted-plant`, `filter`, `scalpel` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn root_cut_scalpel(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    cut(registry, theme, &ROOT, Tool::scalpel(&ROOT_STROKE))
}

/// Composes the scene of a leaf cut off the plant with scissors. The plant
/// sways, the open filter comes under its leaf and the scissors reach the
/// stalk as their blades open, poise, go onto the stalk and shut on it. The
/// leaf falls into the filter, which gives under it, while its stalk rises
/// and the scissors leave. The filter carries the leaf aside and the check
/// confirms.
///
/// The registry holds the standard animations of `svgoat`, the animation
/// `snip` of the crate and the drawings `plant`, `filter`, `scissors` and
/// `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn leaf_cut_scissors(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    cut(registry, theme, &LEAF, Tool::scissors(&LEAF_CLOSING))
}

/// Composes the scene of a root cut off the lifted plant with scissors. The
/// plant opens upright, out of the ground, and is carried to the cut. It
/// turns about its flower while its roots trail it and then hang by their
/// weight. The open filter comes under the roots and the scissors reach the
/// root as their blades open, poise, go onto the root and shut on it. The
/// root falls into the filter, which gives under it, while the roots settle
/// without it and the scissors leave. The filter carries the root aside and
/// the check confirms.
///
/// The registry holds the standard animations of `svgoat`, the animation
/// `snip` of the crate and the drawings `lifted-plant`, `filter`, `scissors`
/// and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn root_cut_scissors(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    cut(registry, theme, &ROOT, Tool::scissors(&ROOT_CLOSING))
}

/// Composes the scene of the berries cut off the plant with scissors. The
/// plant sways, the open filter comes under its cluster of berries and the
/// scissors reach the stalk as their blades open, poise, go onto the stalk
/// and shut on it. The berries fall into the filter, which gives under them,
/// while their stalk rises and the scissors leave. The filter carries the
/// berries aside and the check confirms.
///
/// The registry holds the standard animations of `svgoat`, the animation
/// `snip` of the crate and the drawings `fruiting-plant`, `filter`,
/// `scissors` and `check`. The theme holds the role `berry`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn fruit_cut_scissors(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    cut(registry, theme, &FRUIT, Tool::scissors(&FRUIT_CLOSING))
}

/// Composes the scene of the berries cut off the plant with a scalpel. The
/// plant sways, the open filter comes under its cluster of berries and the
/// scalpel reaches the stalk, presses in and draws through it. The berries
/// fall into the filter, which gives under them, while their stalk rises and
/// the scalpel leaves. The filter carries the berries aside and the check
/// confirms.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `fruiting-plant`, `filter`, `scalpel` and `check`. The theme holds the role
/// `berry`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn fruit_cut_scalpel(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    cut(registry, theme, &FRUIT, Tool::scalpel(&FRUIT_STROKE))
}

/// Composes the scene of a strip of bark cut off the tree with a gouge. The
/// tree sways, far less than a plant does, the open filter comes beside its
/// trunk and the gouge reaches the flank, sets its edge on the upper end of
/// the strip and pushes under it, which turns the strip out on its far end.
/// There the gouge cuts the strip free and flicks it into the filter, which
/// gives under it, while the gouge runs on a little and leaves. The filter
/// carries the strip aside and the check confirms.
///
/// The registry holds the standard animations of `svgoat`, the animation
/// `gouge` of the crate and the drawings `tree`, `filter`, `gouge` and
/// `check`. The theme holds the role `bark`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn bark_cut_gouge(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    cut(registry, theme, &BARK, Tool::gouge(&BARK_PRYING, &BARK_CARRIES))
}
