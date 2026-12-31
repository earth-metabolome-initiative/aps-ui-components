//! The scene of the grinding vial spun in the centrifuge.

use core::time::Duration;

use svgoat::{
    AnchorPoint, BuildError, Built, InstanceSpec, Params, Placeholder, SceneBuilder, StandardScene,
    liquid::{Carried, Extract, Liquid},
    state::PartState,
};

use super::{
    ARRIVE, GLIDE, Sample, Stage,
    ethanol_dose::{LIFT, LIFTING, opened},
    scanner::Scanner,
    vial::{self, SHARE, filled, racked, riding, shutting},
    vial_clamp::{BASE, CLAMPS, PLATE},
    wet_grind::PULL,
};

/// Where the foot of the axis of the rotor stands in the frame.
const AXIS: [f64; 2] = [120.0, 160.0];
/// Share of its size the camera shows the centrifuge at, which is drawn at
/// the size of the vials it spins.
pub(super) const WIDE: f64 = 0.6;
/// Times its size the camera shows the vial of the sample at once it has
/// closed in.
const CLOSE: f64 = 1.45;
/// Degrees from the upright that the bores of the rotor lean towards its
/// axis by.
const LEAN: f64 = 45.0;
/// Where the vial of the sample waits upright from the seat of its bore, over
/// the bore and inside the frame.
const OVER: [f64; 2] = [-30.0, -96.0];
/// Where the plate of the mill stands, the mill on the bench far enough to
/// the left of the centrifuge that neither shows in the frame of the other.
const MILL: [f64; 2] = [AXIS[0] - 340.0, PLATE[1]];
/// Where the blank waits upright from the seat of its bore, above the frame
/// and under the lid.
const AWAY: [f64; 2] = [30.0, -231.0];
/// Units up the axis of its bore from its seat at which the foot of a vial
/// stands clear of the mouth of the bore, which lies 77 units up.
const POISED: f64 = 86.0;
/// Share of its width that the cap of a vial leaning in its bore shows from
/// above, along the line to the axis.
const LEANT: f64 = 0.84;
/// Returns the share of its amount the ethanol carries as powder of `sample`
/// once `wet-grind` has taken the powder up, which is the share it is tinted
/// by.
pub(super) const fn taken_up(sample: Sample) -> f64 {
    match sample {
        Sample::Filter => 0.3363,
        Sample::Insect => 0.4731,
    }
}
/// How fast the powder settles in the ethanol, which packs it against the
/// outer wall while the rotor spins and leaves it afloat on the bench.
const SETTLING: f64 = 3e-6;
/// Share of its depth the blank is full of ethanol to, which weighs as much
/// as the vial of the sample with its balls.
const BALANCE: f64 = 0.62;
/// Share of its depth the ethanol stands at in the vial of the sample, as
/// high as `wet-grind` leaves it over the balls, which take room in it.
pub(super) const STANDS: f64 = 0.5246;
/// Returns the balls by their names, each by where `wet-grind` leaves it with
/// `sample` from the foot of the vial, in the units of the vial, and by the
/// degrees it leaves it turned by.
const fn left(sample: Sample) -> [(&'static str, [f64; 2], f64); 3] {
    match sample {
        Sample::Filter => {
            [
                ("ball-0", [-0.901, -30.517], 107.44),
                ("ball-1", [0.003, -16.652], 315.96),
                ("ball-2", [7.918, -41.266], 223.59),
            ]
        }
        Sample::Insect => {
            [
                ("ball-0", [-6.209, -36.112], 260.82),
                ("ball-1", [7.313, -39.528], 112.39),
                ("ball-2", [0.026, -16.743], 172.10),
            ]
        }
    }
}
/// Units above the rim of the bowl that the lid waits at, above the frame and
/// above the blank.
const RAISED: f64 = 230.0;
/// Turns the rotor makes, which pack the powder.
const TURNS: f64 = 120.0;
/// Turns the rotor is seen to make from above, few enough to follow the caps
/// of the vials round.
const ROUNDS: f64 = 4.0;
/// Units outside the code plate of the centrifuge that the brackets of the
/// scanner stand at.
const AROUND: f64 = 8.0;
/// Where the check stands in the frame, and its scale.
const CHECK: ([f64; 2], f64) = ([AXIS[0] - 133.0, AXIS[1] - 180.0], 1.2);

/// Seconds between which the scanner reads the code of the centrifuge.
const READING: (f64, f64) = (4.0, 5.45);
/// Seconds between which the vial of the sample travels from over the mill
/// to over its bore, the camera with it.
const CARRYING: (f64, f64) = (LIFTING.1, 3.4);
/// Seconds between which the camera draws back to the whole centrifuge.
const REVEALING: (f64, f64) = (CARRYING.1, 4.0);
/// Seconds between which the vial of the sample turns to the lean of its
/// bore, over the mouth.
const AIMING: (f64, f64) = (5.45, 5.8);
/// Seconds between which the vial of the sample slides down its bore.
const SEATING: (f64, f64) = (5.8, 6.2);
/// Seconds between which the blank comes down and turns to the lean of the
/// facing bore, over the mouth.
const LOWERING: (f64, f64) = (6.1, 6.5);
/// Seconds between which the blank slides down its bore.
const BALANCING: (f64, f64) = (6.5, 6.85);
/// Seconds between which the lid comes down onto the bowl.
const SHUTTING: (f64, f64) = (7.15, 7.75);
/// Seconds between which the view tips to the centrifuge from above.
const TIPPING: (f64, f64) = (7.75, 8.09);
/// Seconds between which the rotor spins.
const SPINNING: (f64, f64) = (8.09, 10.09);
/// Seconds between which the view tips back to the centrifuge cut open.
const RETURNING: (f64, f64) = (10.09, 10.43);
/// Seconds between which the camera closes in on the vial of the sample.
const CLOSING: (f64, f64) = (10.43, 11.13);
/// Seconds between which the camera draws back to the whole centrifuge,
/// while the vial of the sample comes out of its bore and stands upright.
const WIDENING: (f64, f64) = (TAKING.0, RIGHTING.1);
/// Seconds between which the lid rises off the bowl.
const OPENING: (f64, f64) = (11.23, 11.83);
/// Seconds between which the vial of the sample slides up out of its bore.
const TAKING: (f64, f64) = (11.38, 11.78);
/// Seconds between which the vial of the sample stands upright again where
/// it waited.
const RIGHTING: (f64, f64) = (TAKING.1, 12.28);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (12.03, 12.35);

/// Returns where `anchor` of the centrifuge cut open lies from the foot of the
/// axis of its rotor, for the scene `scene`.
fn reach(stage: Stage<'_>, scene: &str, anchor: &str) -> Result<[f64; 2], BuildError> {
    stage.reach(scene, "centrifuge", ["axis", anchor])
}

/// Returns where the foot of the vial of the sample stands from the foot of
/// the axis of the rotor while it waits over its bore, for the scene `scene`.
pub(super) fn waits(stage: Stage<'_>, scene: &str) -> Result<[f64; 2], BuildError> {
    let [across, down] = reach(stage, scene, "right")?;
    Ok([across + OVER[0], down + OVER[1]])
}

/// Returns where the vial of the sample hangs in the rack of the mill from the
/// seat of its bore, as `wet-grind` leaves it. The seat lies at `bore` from
/// the foot of the axis of the rotor.
fn clamped(bore: [f64; 2]) -> [f64; 2] {
    let [across, down] = racked([0.0; 2]);
    [MILL[0] + across - AXIS[0] - bore[0], MILL[1] + down - AXIS[1] - bore[1]]
}

/// Returns the scanner on the code of the centrifuge cut open.
fn scanner(stage: Stage<'_>) -> Result<Scanner, BuildError> {
    let corner = |anchor| {
        let [across, down] = reach(stage, "centrifuge-spin", anchor)?;
        Ok::<_, BuildError>([AXIS[0] + across, AXIS[1] + down])
    };
    let scanner = Scanner {
        code: [0.0; 4],
        bracket: ("fine-bracket", 1.0),
        line: ("scan-bar", 1.05),
        margin: 6.5,
    };
    Ok(scanner.around([corner("code-start")?, corner("code-end")?], AROUND))
}

/// Returns the way up the axis of a bore that turns its vial by `turn`
/// degrees, from the seat to where a vial stands clear of the mouth.
fn out(turn: f64) -> [f64; 2] {
    let (sine, cosine) = turn.to_radians().sin_cos();
    [POISED * sine, -POISED * cosine]
}

/// Returns the way of a vial from where it waits upright, `waits` from the
/// seat of its bore, to where it stands clear of the mouth of the bore,
/// turned by `turn` degrees with it. The foot of the upright vial lies at
/// `foot` from the point a pose turns it about.
fn aims(waits: [f64; 2], turn: f64, foot: [f64; 2]) -> [f64; 2] {
    let (swung, clear) = (vial::turned(foot, turn), out(turn));
    [foot[0] - swung[0] + clear[0] - waits[0], foot[1] - swung[1] + clear[1] - waits[1]]
}

/// Adds the shut vial `id`, with ethanol up to `level` of its depth and what
/// `liquid` carries, afloat in all of it, at `stands` from the seat `bore` of
/// the rotor and turned by `lean` degrees. Its strap and its cap take the
/// names `parts`.
fn bored<'a>(
    scene: SceneBuilder<'a>,
    id: &str,
    (bore, stands, lean): (&str, [f64; 2], f64),
    [strap, cap]: [&str; 2],
    level: f64,
    liquid: Liquid,
) -> SceneBuilder<'a> {
    let vial = filled(id, stands, level)
        .attach("rotor", bore)
        .pose(PartState { rotate: lean, ..PartState::default() })
        .liquid(liquid);
    scene.instance_spec(vial).instance_spec(shutting(strap, id)).instance_spec(riding(
        cap,
        "cap",
        (id, "hinge"),
    ))
}

/// Returns ethanol, pulled down as `wet-grind` pulls it, which keeps it in
/// the foot of a vial that is carried.
pub(super) fn ethanol() -> Liquid {
    Liquid { gravity: PULL, ..Liquid::default() }
}

/// Returns the ethanol as `wet-grind` leaves it, which carries the powder
/// of `sample` and is tinted by what it took out of it, and in which the powder
/// settles.
pub(super) fn extract(sample: Sample) -> Liquid {
    Liquid {
        carries: vec![Carried {
            share: taken_up(sample),
            sedimentation: SETTLING,
            paint: sample.powder(),
            takes_up: None,
        }],
        extracts: vec![Extract { paint: sample.tint(), share: taken_up(sample) }],
        ..ethanol()
    }
}

/// Adds the centrifuge cut open from the front, the foot of its axis at
/// `axis`, and its rotor, which rides it.
fn bowl(scene: SceneBuilder<'_>, axis: [f64; 2]) -> SceneBuilder<'_> {
    scene
        .instance_spec(
            InstanceSpec::placeholder(
                "centrifuge",
                Placeholder::new("centrifuge").part("body"),
                axis,
            )
            .aligned_x("axis")
            .aligned_y("axis")
            .strokes_follow_size(),
        )
        .instance_spec(
            InstanceSpec::placeholder(
                "rotor",
                Placeholder::new("centrifuge").part("carrier"),
                [0.0, 0.0],
            )
            .attach("centrifuge", "axis")
            .strokes_follow_size(),
        )
}

/// Adds the shut blank, full of ethanol to [`BALANCE`], at `stands` from the
/// seat of the bore left of the axis and turned by `lean` degrees, and the
/// lid above the bowl. Both ride the centrifuge.
fn balanced(scene: SceneBuilder<'_>, stands: [f64; 2], lean: f64) -> SceneBuilder<'_> {
    let blank = ("left", stands, lean);
    bored(scene, "blank", blank, ["blank-strap", "blank-cap"], BALANCE, ethanol()).instance_spec(
        InstanceSpec::placeholder("lid", Placeholder::new("centrifuge").part("lid"), [0.0, 0.0])
            .attach("centrifuge", "lid")
            .strokes_follow_size()
            .pose(PartState { translate_y: -RAISED, ..PartState::default() }),
    )
}

/// Adds the centrifuge cut open as the scene leaves it once the vial of the
/// sample is out of it, the foot of its axis at `axis`. The blank leans in
/// its bore and the lid waits above the bowl.
pub(super) fn emptied(scene: SceneBuilder<'_>, axis: [f64; 2]) -> SceneBuilder<'_> {
    balanced(bowl(scene, axis), [0.0; 2], LEAN)
}

/// Adds the balls as drawings the vial holds, where `wet-grind` leaves them
/// with `sample`.
pub(super) fn balls(mut scene: SceneBuilder<'_>, sample: Sample) -> SceneBuilder<'_> {
    for (id, lies, turn) in left(sample) {
        scene = scene.instance_spec(
            InstanceSpec::placeholder(id, "balls", lies)
                .inside("vial")
                .strokes_follow_size()
                .pose(PartState { rotate: turn, ..PartState::default() }),
        );
    }
    scene
}

/// Adds the shut mill as `wet-grind` leaves it, its plate at [`MILL`].
fn mill(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let base = [MILL[0] + BASE[0] - PLATE[0], BASE[1]];
    scene
        .placeholder("hood", Placeholder::new("mill").part("hood"), [MILL[0], base[1]])
        .placeholder("mill", Placeholder::new("mill").part("body"), base)
        .placeholder("plate", Placeholder::new("mill").part("plate"), MILL)
}

/// Adds the shut mill, the centrifuge cut open from the front and its rotor,
/// the shut vial of the sample in the rack of the mill, at `hangs` from the
/// seat of its bore, with the ethanol, the powder it carries and the balls as
/// `wet-grind` leaves them, the shut blank upright above the frame and the lid
/// above the frame. The rotor, the vials and the lid ride the centrifuge. The
/// rack of the mill and its bar, down on the cap of the vial, are drawn over
/// the vial.
fn section(scene: SceneBuilder<'_>, sample: Sample, hangs: [f64; 2]) -> SceneBuilder<'_> {
    let seated = ("right", hangs, 0.0);
    let scene = bored(
        bowl(mill(scene), AXIS),
        "vial",
        seated,
        ["strap-shut", "cap"],
        STANDS,
        extract(sample),
    );
    balanced(balls(scene, sample), AWAY, 0.0)
        .placeholder("mill-rack", Placeholder::new("mill").part("rack"), MILL)
        .placeholder("bar", Placeholder::new("mill").part("bar"), [MILL[0], MILL[1] - CLAMPS])
}

/// Adds the centrifuge from above, which shows nothing, where the middle of
/// the centrifuge cut open stands. Its rotor carries the caps of the two
/// vials in their bores, the strap of each on its outer side, under the lid,
/// which is seen through. The rotor and the lid ride the body.
fn overhead(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let cap = |id: &str, place: &str, turn: f64| {
        InstanceSpec::placeholder(id, Placeholder::new("vial").view("above"), [0.0, 0.0])
            .attach("turntable", place)
            .strokes_follow_size()
            .pose(PartState { rotate: turn, scale_x: LEANT, ..PartState::default() })
    };
    scene
        .instance_spec(
            InstanceSpec::placeholder(
                "above",
                Placeholder::new("centrifuge").view("above").part("body"),
                AnchorPoint::new("centrifuge", "origin"),
            )
            .strokes_follow_size()
            .pose(PartState { opacity: 0.0, ..PartState::default() }),
        )
        .instance_spec(
            InstanceSpec::placeholder(
                "turntable",
                Placeholder::new("centrifuge").view("above").part("carrier"),
                [0.0, 0.0],
            )
            .attach("above", "origin")
            .strokes_follow_size(),
        )
        .instance_spec(cap("vial-above", "sample", 0.0))
        .instance_spec(cap("blank-above", "blank", 180.0))
        .instance_spec(
            InstanceSpec::placeholder(
                "cover",
                Placeholder::new("centrifuge").view("above").part("cover"),
                [0.0, 0.0],
            )
            .attach("above", "origin")
            .strokes_follow_size(),
        )
}

/// Adds the step that carries the vial `id` by `way` between the seconds of
/// `span`, turning it by `turn` degrees.
fn carried<'a>(
    scene: SceneBuilder<'a>,
    id: &str,
    way: [f64; 2],
    turn: f64,
    span: (f64, f64),
) -> SceneBuilder<'a> {
    scene.step(
        "tween",
        &[id],
        span.0,
        span.1,
        Params::new().with("translate", way).with("rotate", turn).with("easing", GLIDE),
    )
}

/// Adds the step that moves the lid down by `down` units between the seconds
/// of `span`.
fn lidded(scene: SceneBuilder<'_>, down: f64, span: (f64, f64)) -> SceneBuilder<'_> {
    scene.step(
        "tween",
        &["lid"],
        span.0,
        span.1,
        Params::new().with("translate", [0.0, down]).with("easing", GLIDE),
    )
}

/// Adds the step that brings the camera onto `thing` at `zoom` between the
/// seconds of `span`, eased by `easing`.
fn framed<'a>(
    scene: SceneBuilder<'a>,
    thing: &str,
    zoom: f64,
    span: (f64, f64),
    easing: &str,
) -> SceneBuilder<'a> {
    scene.step(
        "camera",
        &[thing],
        span.0,
        span.1,
        Params::new().with("zoom", zoom).with("easing", easing),
    )
}

/// Composes the scene of the grinding vial spun in the centrifuge. The camera
/// opens close on the shut vial in the shut mill, as `wet-grind` leaves it,
/// and draws back. The hood lifts off, the bar goes up its posts and the vial
/// rises out of its seat and travels to the centrifuge, the camera with it,
/// to stand upright over the bore right of the axis. The camera draws back to
/// the whole centrifuge, cut open from the front, and the scanner reads its
/// code. The vial turns to the lean of its bore over the mouth and slides
/// down the bore along its axis, the blank comes down and into the facing
/// bore the same way, and the lid shuts. The view tips to the centrifuge from
/// above, where the rotor spins under the lid, the caps of the two vials
/// going round, and tips back to the centrifuge cut open once the rotor
/// rests. The powder lies packed against the outer wall of the foot of the
/// vial, under the clear ethanol, and the camera closes in on it. The lid
/// rises. The vial slides up out of its bore and stands upright where it
/// waited while the camera draws back, and the check confirms.
///
/// While the centrifuge shows from above, the rotor cut open whirls unseen,
/// which packs the powder. The vials ride that rotor, which whirls only their
/// liquids, so the balls are drawings the vial holds where `wet-grind` leaves
/// them.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn centrifuge_spin(
    stage: Stage<'_>,
    sample: Sample,
) -> Result<Built<StandardScene>, BuildError> {
    let foot = vial::reach(stage, "centrifuge-spin", "foot")?;
    let hangs = clamped(reach(stage, "centrifuge-spin", "right")?);
    let scanner = scanner(stage)?;
    let scene = stage
        .scene("centrifuge-spin", Duration::from_millis(12_850))
        .seam(Duration::ZERO, Duration::from_millis(200))
        .light(super::daylight())
        .camera("vial", 1.0 / SHARE);
    let scene = scanner
        .placed(overhead(section(scene, sample, hangs)))
        .instance_spec(InstanceSpec::scene("check", "check", CHECK.0).scale(CHECK.1));
    let way = [OVER[0] - hangs[0], OVER[1] - hangs[1] + LIFT];
    let scene = carried(opened(scene), "vial", way, 0.0, CARRYING).step(
        "camera",
        &["vial"],
        CARRYING.0,
        CARRYING.1,
        Params::new().with("follow", true),
    );
    let scene = framed(scene, "centrifuge", WIDE, REVEALING, GLIDE);
    let scene = scanner.reads(scene, READING.0, READING.1);
    let (aimed, lowered) = (aims(OVER, -LEAN, foot), aims(AWAY, LEAN, foot));
    let (rises, climbs) = (out(-LEAN), out(LEAN));
    let scene = carried(scene, "vial", aimed, -LEAN, AIMING);
    let scene = carried(scene, "vial", [-rises[0], -rises[1]], 0.0, SEATING);
    let scene = carried(scene, "blank", lowered, LEAN, LOWERING);
    let scene = carried(scene, "blank", [-climbs[0], -climbs[1]], 0.0, BALANCING);
    let scene = lidded(scene, RAISED, SHUTTING)
        .step("flip", &["centrifuge", "above"], TIPPING.0, TIPPING.1, Params::new())
        .step("whirl", &["rotor"], SPINNING.0, SPINNING.1, Params::new().with("turns", TURNS))
        .step("twirl", &["turntable"], SPINNING.0, SPINNING.1, Params::new().with("turns", ROUNDS))
        .step("flip", &["above", "centrifuge"], RETURNING.0, RETURNING.1, Params::new());
    let scene = framed(scene, "vial", CLOSE, CLOSING, GLIDE);
    let scene = framed(scene, "centrifuge", WIDE, WIDENING, ARRIVE);
    let scene = carried(lidded(scene, -RAISED, OPENING), "vial", rises, 0.0, TAKING);
    carried(scene, "vial", [-aimed[0], -aimed[1]], LEAN, RIGHTING)
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
