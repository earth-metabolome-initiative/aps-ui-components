//! The scene of the steel beads washed after the extract is taken.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    liquid::{Deposit, Sediment},
    state::PartState,
};

use super::{
    FRAME, GLIDE, SWAY,
    balls_drop::SWUNG,
    centrifuge_spin,
    ethanol_dose::strap,
    extract_take::{PACKED, TOWARDS},
    vial::{ETHANOL, FOOT, HINGE, LIP, SHARE, filled, held},
};

/// Height of the bench in the frame.
const BENCH: f64 = 222.0;
/// Where the foot of the wash beaker stands.
const BEAKER: [f64; 2] = [146.0, BENCH];
/// Where the foot of the waste beaker stands, and the units it rises by to
/// leave the frame by the top, straight up so that what it holds stays in.
const WASTE: ([f64; 2], f64) = ([56.0, BENCH], -BENCH - 20.0);
/// Where the foot of the jar of clean beads stands.
const JAR: [f64; 2] = [210.0, BENCH];
/// Where the hinge of the lid of the jar stands from the foot of the jar, and
/// the degrees the lid swings open by.
const LID: ([f64; 2], f64) = ([-19.0, -56.0], -110.0);
/// Where the foot of the tray stands left of the frame, and where it stands
/// on the bench.
const TRAY: [[f64; 2]; 2] = [[-70.0, BENCH], [62.0, BENCH]];
/// Share of its depth the grinding vial holds as `extract-take` leaves it.
const LEFT: f64 = 0.435;
/// Where the foot of the grinding vial stands as the scene opens, above the
/// frame, and where it hangs over the wash beaker before it tips.
const VIAL: [[f64; 2]; 2] = [[198.0, -20.0], [198.0, 110.0]];
/// Units of its drawing the centre the vial turns about stands under its
/// mouth, the middle of the box of the drawing of the vessel.
const CENTRE: f64 = 71.0;
/// Where the mouth of the vial stands while it is tipped over the wash
/// beaker, the degrees it is tipped by as its mouth gets there, and the
/// degrees it is tipped by once it has turned about its mouth.
const TIPPED: ([f64; 2], f64, f64) = ([154.0, 128.0], -80.0, -140.0);
/// Where the foot of a reagent bottle waits left of the frame, and where it
/// hangs over the waste beaker before it pours.
const BOTTLE: [[f64; 2]; 2] = [[-40.0, 110.0], [24.0, 110.0]];
/// Share of its depth a reagent bottle holds.
const REAGENT: f64 = 0.85;
/// Share of its liquid part a reagent bottle keeps as it pours, and share of
/// its liquid part the wash beaker keeps as it pours off.
const KEEPS: (f64, f64) = (0.1, 0.3);
/// Where each bead lies in the wash beaker, in its foot against the wall it
/// is poured off over.
const LYING: [[f64; 2]; 3] = [[-18.5, -8.4], [-9.8, -8.4], [-14.2, -15.9]];
/// Where the three clean beads lie in the foot of the jar, and where the
/// washed beads come to lie on them.
const CLEAN: [[f64; 2]; 3] = [[-8.0, -8.4], [1.0, -8.4], [10.0, -8.4]];
const WASHED: [[f64; 2]; 3] = [[-3.5, -16.2], [5.5, -16.2], [1.0, -24.0]];
/// Where each bead lies in the tray.
const DRYING: [[f64; 2]; 3] = [[-24.0, -8.4], [0.0, -8.4], [24.0, -8.4]];
/// Units above the foot of the wash beaker at which the surface of a wash
/// lies.
const SURFACE: f64 = 30.0;
/// Units over the mouth of what it goes into that a bead clears as it hops,
/// out of the wash beaker into the tray and out of the tray into the jar.
const HOPS: [f64; 2] = [70.0, 20.0];
/// Units the warm air rises by over the tray.
const RISES: f64 = 10.0;
/// Where the glint over the jar stands, and its scale.
const GLINT: ([f64; 2], f64) = ([232.0, 160.0], 0.5);
/// Where the check stands in the frame, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 40.0], 0.75);

/// Seconds between which the vial comes down over the wash beaker.
const LOWERING: (f64, f64) = (0.15, 1.1);
/// Seconds between which the vial tips until its mouth stands over the wash
/// beaker, between which it turns about its mouth, and between which it
/// turns back upright.
const TIPPING: [(f64, f64); 3] = [(1.4, 2.0), (2.0, 2.7), (3.5, 4.0)];
/// Seconds at which each bead lets go of the vial, and seconds each takes to
/// land.
const DROPS: ([f64; 3], f64) = ([2.75, 2.9, 3.05], 0.4);
/// Seconds between which the vial leaves by the top of the frame.
const LEAVING: (f64, f64) = (4.1, 4.7);

/// A wash, the liquid of one reagent bottle poured in once or more and each
/// time poured off.
struct Wash {
    /// Name of its bottle.
    bottle: &'static str,
    /// Paint of its liquid.
    paint: &'static str,
    /// Drawing of the marks on its surface while the beaker swirls, none
    /// when it does not swirl.
    marks: Option<&'static str>,
    /// Second each pour starts at, its bottle coming in before the first and
    /// leaving after the last.
    pours: &'static [f64],
}

/// The washes, detergent, water and three changes of ethanol.
const WASHES: [Wash; 3] = [
    Wash { bottle: "detergent", paint: "bloom", marks: Some("soap-bubbles"), pours: &[5.0] },
    Wash { bottle: "water", paint: "paper", marks: Some("water-waves"), pours: &[10.4] },
    Wash { bottle: "ethanol", paint: ETHANOL, marks: None, pours: &[15.8, 19.4, 23.0] },
];
/// Seconds a bottle takes to come in or to leave.
const CARRY: f64 = 0.6;
/// Seconds a bottle takes to pour.
const POUR: f64 = 1.6;
/// Seconds from the end of a pour between which the beaker swirls, the marks
/// showing from just before.
const SWIRL: [f64; 2] = [0.2, 1.4];
/// Seconds the marks take to show or to go.
const MARKING: f64 = 0.3;
/// Seconds from the end of a pour, or of its swirl, at which the beaker
/// starts to pour off, and seconds it takes.
const POUR_OFF: (f64, f64) = (0.3, 1.6);
/// Degrees the beaker turns each way as it swirls.
const SWIRLS: f64 = 5.0;

/// Seconds between which the waste beaker leaves and between which the tray
/// comes in.
const CLEARING: [(f64, f64); 2] = [(26.6, 27.2), (26.9, 27.5)];
/// Second at which each bead hops out of the wash beaker into the tray, and
/// seconds a hop takes.
const INTO_TRAY: ([f64; 3], f64) = ([27.6, 27.8, 28.0], 0.7);
/// Seconds between which the wash beaker leaves by the top of the frame.
const BEAKER_LEAVES: (f64, f64) = (28.8, 29.4);
/// Seconds between which the warm air shows, rises and goes.
const DRYING_AIR: [f64; 3] = [29.4, 29.7, 30.8];
/// Seconds between which the lid of the jar swings open, and between which it
/// swings shut.
const LID_SWINGS: [(f64, f64); 2] = [(30.6, 31.0), (32.4, 32.8)];
/// Second at which each bead hops out of the tray into the jar.
const INTO_JAR: [f64; 3] = [31.0, 31.2, 31.4];
/// Seconds between which the tray leaves by the left of the frame.
const TRAY_LEAVES: (f64, f64) = (32.5, 33.1);
/// Seconds between which the glint pops over the jar, and between which the
/// check pops.
const CONFIRMING: [(f64, f64); 2] = [(32.9, 33.22), (33.3, 33.62)];

/// Adds the waste beaker, the empty wash beaker, the jar of clean beads with
/// its lid shut, the tray and the reagent bottles left of the frame, the
/// marks of the washes, the warm air, the glint and the check, hidden.
fn bench(mut scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let hidden = PartState { opacity: 0.0, ..PartState::default() };
    scene = scene
        .instance_spec(
            InstanceSpec::new("waste", "waste-beaker", WASTE.0)
                .slot("liquid", "sample")
                .part("liquid", PartState { scale_y: 0.0, ..PartState::default() }),
        )
        .instance_spec(
            InstanceSpec::new("beaker", "wash-beaker", BEAKER)
                .slot("liquid", "bloom")
                .part("liquid", PartState { scale_y: 0.0, ..PartState::default() }),
        )
        .instance("tray", "bead-tray", TRAY[0])
        .instance("jar", "bead-jar", JAR)
        .instance_spec(InstanceSpec::new("lid", "jar-lid", LID.0).attach("jar", "origin"));
    for (index, lies) in CLEAN.into_iter().enumerate() {
        scene = scene.instance_spec(
            InstanceSpec::new(format!("clean-{index}"), "steel-ball", lies)
                .inside("jar")
                .scale(SHARE)
                .strokes_follow_size(),
        );
    }
    for wash in &WASHES {
        scene = scene.instance_spec(
            InstanceSpec::new(wash.bottle, "reagent-bottle", BOTTLE[0])
                .slot("liquid", wash.paint)
                .part("liquid", PartState { scale_y: REAGENT, ..PartState::default() }),
        );
        if let Some(marks) = wash.marks {
            scene = scene.instance_spec(
                InstanceSpec::new(marks, marks, [0.0, -SURFACE])
                    .attach("beaker", "origin")
                    .pose(hidden),
            );
        }
    }
    scene
        .instance_spec(
            InstanceSpec::new("air", "warm-air", [0.0, 0.0]).attach("tray", "origin").pose(hidden),
        )
        .instance_spec(InstanceSpec::new("glint", "glint", GLINT.0).scale(GLINT.1))
        .instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1))
}

/// Adds the grinding vial above the frame as `extract-take` leaves it, open,
/// the pellet packed on the wall of its foot under what is left of the
/// extract and the beads where they lay.
fn taken(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let mut vial = filled("vial", VIAL[0], LEFT).liquid(centrifuge_spin::extract());
    vial.sediment =
        Some(Sediment { layers: vec![Deposit { pellet: PACKED, afloat: 0.0 }], towards: TOWARDS });
    let scene = scene
        .instance_spec(vial)
        .instance_spec(strap("strap-open", "vial-strap-open"))
        .instance_spec(
            InstanceSpec::new("cap", "vial-cap", held(HINGE))
                .attach("vial", "origin")
                .strokes_follow_size()
                .pose(PartState { rotate: SWUNG, ..PartState::default() }),
        );
    centrifuge_spin::balls(scene)
}

/// Returns where the mouth of the vial stands from the centre it turns about
/// while the vial is tipped by `turn` degrees.
fn mouth(turn: f64) -> [f64; 2] {
    let (sine, cosine) = turn.to_radians().sin_cos();
    let reach = SHARE * CENTRE;
    [reach * sine, -reach * cosine]
}

/// Returns the ways the centre the vial turns about travels from where it
/// hangs upright over the wash beaker until its mouth stands where it is
/// tipped, and while the vial turns about its mouth.
fn tipping() -> [[f64; 2]; 2] {
    let ([mouth_x, mouth_y], reached, turned) = TIPPED;
    let [reach, turn] = [mouth(reached), mouth(turned)];
    let hangs = [VIAL[1][0], VIAL[1][1] - SHARE * (FOOT[1] - LIP[1] - CENTRE)];
    [
        [mouth_x - reach[0] - hangs[0], mouth_y - reach[1] - hangs[1]],
        [reach[0] - turn[0], reach[1] - turn[1]],
    ]
}

/// Adds the step that moves `thing` by `way` between the seconds of `span`.
fn moved<'a>(
    scene: SceneBuilder<'a>,
    thing: &str,
    way: [f64; 2],
    span: (f64, f64),
) -> SceneBuilder<'a> {
    scene.step(
        "tween",
        &[thing],
        span.0,
        span.1,
        Params::new().with("translate", way).with("easing", GLIDE),
    )
}

/// Adds the steps by which each bead lets go of what holds it at its second
/// of `seconds` and hops into `into`, clearing its mouth by `clearance`, to
/// lie where `places` states, each hop taking `hop` seconds.
fn hopped<'a>(
    mut scene: SceneBuilder<'a>,
    into: &str,
    (places, clearance): ([[f64; 2]; 3], f64),
    (seconds, hop): ([f64; 3], f64),
) -> SceneBuilder<'a> {
    for (index, (place, second)) in places.into_iter().zip(seconds).enumerate() {
        let bead = format!("ball-{index}");
        scene = scene.step("release", &[bead.as_str()], second, second, Params::new()).step(
            "place-into",
            &[bead.as_str(), into],
            second,
            second + hop,
            Params::new().with("at", place).with("clearance", clearance),
        );
    }
    scene
}

/// Adds the steps by which the vial comes down over the wash beaker, tips
/// over it, which pours what is left in it into the beaker, lets the beads
/// drop into the beaker, turns back upright and leaves by the top of the
/// frame.
fn emptied(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [from, to] = VIAL;
    let [reaches, turns] = tipping();
    let [tips, turning, rights] = TIPPING;
    let way = [reaches[0] + turns[0], reaches[1] + turns[1]];
    let scene = moved(scene, "vial", [to[0] - from[0], to[1] - from[1]], LOWERING)
        .step(
            "tween",
            &["vial"],
            tips.0,
            tips.1,
            Params::new().with("translate", reaches).with("rotate", TIPPED.1).with("easing", SWAY),
        )
        .step(
            "tween",
            &["vial"],
            turning.0,
            turning.1,
            Params::new()
                .with("translate", turns)
                .with("rotate", TIPPED.2 - TIPPED.1)
                .with("easing", SWAY),
        );
    let scene = hopped(scene, "beaker", (LYING, 0.0), DROPS).step(
        "tween",
        &["vial"],
        rights.0,
        rights.1,
        Params::new()
            .with("translate", [-way[0], -way[1]])
            .with("rotate", -TIPPED.2)
            .with("easing", SWAY),
    );
    moved(scene, "vial", [0.0, from[1] - to[1]], LEAVING)
}

/// Adds the steps by which the wash beaker swirls from the second `start`,
/// its marks `marks` showing on its surface while it does.
fn swirled<'a>(scene: SceneBuilder<'a>, marks: &str, start: f64) -> SceneBuilder<'a> {
    let [swirls, swirled] = SWIRL.map(|beat| start + beat);
    let rock = (swirled - swirls) / 4.0;
    let scene = scene.step("fade", &[marks], swirls - MARKING, swirls, Params::new());
    [(0.0, 1.0, 1.0), (1.0, 3.0, -2.0), (3.0, 4.0, 1.0)]
        .into_iter()
        .fold(scene, |scene, (from, to, turn)| {
            scene.step(
                "tween",
                &["beaker"],
                swirls + from * rock,
                swirls + to * rock,
                Params::new().with("rotate", turn * SWIRLS).with("easing", SWAY),
            )
        })
        .step("fade", &[marks], swirled, swirled + MARKING, Params::new().with("to", 0.0))
}

/// Adds the steps of `wash`. Its bottle comes in over the waste beaker and,
/// for each pour, pours into the wash beaker, which swirls where the wash
/// marks its surface and pours off into the waste beaker. The bottle leaves
/// after its last pour.
fn washed<'a>(mut scene: SceneBuilder<'a>, wash: &Wash) -> SceneBuilder<'a> {
    let [from, to] = BOTTLE;
    let way = [to[0] - from[0], to[1] - from[1]];
    let first = wash.pours.first().copied().unwrap_or_default();
    scene = moved(scene, wash.bottle, way, (first - CARRY, first));
    let mut poured = first;
    for &start in wash.pours {
        poured = start + POUR;
        scene = scene.step(
            "pour",
            &[wash.bottle, "beaker"],
            start,
            poured,
            Params::new().with("keep", KEEPS.0),
        );
        let settled = match wash.marks {
            Some(marks) => {
                scene = swirled(scene, marks, poured);
                poured + SWIRL[1]
            }
            None => poured,
        };
        let off = settled + POUR_OFF.0;
        scene = scene.step(
            "pour",
            &["beaker", "waste"],
            off,
            off + POUR_OFF.1,
            Params::new().with("keep", KEEPS.1),
        );
    }
    moved(scene, wash.bottle, [-way[0], -way[1]], (poured, poured + CARRY))
}

/// Adds the steps by which the waste beaker leaves, the tray comes in, the
/// beads hop into it and the wash beaker leaves, the warm air rises over the
/// beads, the beads hop into the jar of clean beads under its lid, the tray
/// leaves, the glint pops over the jar and the check confirms.
fn stored(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [leaves, comes] = CLEARING;
    let [away, home] = TRAY;
    let scene = moved(scene, "waste", [0.0, WASTE.1], leaves);
    let scene = moved(scene, "tray", [home[0] - away[0], home[1] - away[1]], comes);
    let scene = hopped(scene, "tray", (DRYING, HOPS[0]), INTO_TRAY);
    let scene = moved(scene, "beaker", [0.0, -BENCH - 20.0], BEAKER_LEAVES);
    let [shows, risen, gone] = DRYING_AIR;
    let [opens, shuts] = LID_SWINGS;
    let scene = scene
        .step("fade", &["air"], shows - MARKING, shows, Params::new())
        .step(
            "tween",
            &["air"],
            shows - MARKING,
            gone,
            Params::new().with("translate", [0.0, -RISES]).with("easing", "linear"),
        )
        .step("fade", &["air"], risen.max(gone - MARKING), gone, Params::new().with("to", 0.0))
        .step(
            "tween",
            &["lid"],
            opens.0,
            opens.1,
            Params::new().with("rotate", LID.1).with("easing", SWAY),
        );
    let scene = hopped(scene, "jar", (WASHED, HOPS[1]), (INTO_JAR, INTO_TRAY.1));
    let scene = scene.step(
        "tween",
        &["lid"],
        shuts.0,
        shuts.1,
        Params::new().with("rotate", -LID.1).with("easing", SWAY),
    );
    let [glints, confirms] = CONFIRMING;
    moved(scene, "tray", [away[0] - home[0], 0.0], TRAY_LEAVES)
        .step("pop", &["glint"], glints.0, glints.1, Params::new())
        .step("pop", &["check"], confirms.0, confirms.1, Params::new())
}

/// Composes the scene of the steel beads washed after the extract is taken.
/// The grinding vial comes down from the top of the frame as `extract-take`
/// leaves it and tips over an empty wash beaker, pouring what is left of the
/// extract into it and dropping the three beads after. It turns back and
/// leaves by the top. A bottle of detergent comes in from the left, pours,
/// and leaves, the beaker swirls under bubbles and pours off into the waste
/// beaker, its beads held in its foot. Water follows under waves, and then
/// ethanol, poured and poured off three times. The waste beaker leaves, a
/// tray comes in and the beads hop into it, the wash beaker leaves, and warm
/// air rises over the beads. The lid of the jar of clean beads opens, the
/// beads hop in, the lid shuts, the tray leaves, a glint pops over the jar
/// and the check confirms.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `waste-beaker`, `wash-beaker`, `reagent-bottle`, `bead-tray`, `bead-jar`,
/// `jar-lid`, `soap-bubbles`, `water-waves`, `warm-air`, `vial-vessel`,
/// `vial-strap-open`, `vial-cap`, `steel-ball`, `glint` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn beads_wash(registry: &Registry, theme: &Theme) -> Result<Built<StandardScene>, BuildError> {
    let scene = SceneBuilder::new("beads-wash", FRAME, Duration::from_secs(34), registry, theme)
        .seam(Duration::ZERO, Duration::from_millis(200))
        .light(super::daylight());
    let scene = WASHES.iter().fold(emptied(taken(bench(scene))), washed);
    stored(scene).build()
}
