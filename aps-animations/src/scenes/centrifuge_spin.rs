//! The scene of the grinding vial spun in the centrifuge.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    liquid::{Carried, Extract, Liquid, Sediment},
    state::PartState,
};

use super::{
    ARRIVE, FRAME, GLIDE,
    scanner::Scanner,
    vial::{FOOT, HINGE, LIP, SHARE, filled, held},
    wet_grind::{LEVEL, PAINTS},
};

/// Where the foot of the axis of the rotor stands in the frame.
const AXIS: [f64; 2] = [120.0, 160.0];
/// Units from the foot of the axis up to the middle of the centrifuge cut
/// open, which it thins to as the view tips, and where the axis of the
/// centrifuge from above stands.
const FOCUS: f64 = 47.0;
/// Share of its size the camera shows the centrifuge at, which is drawn at
/// the size of the vials it spins.
const WIDE: f64 = 0.6;
/// Times its size the camera shows the vial of the sample at once it has
/// closed in.
const CLOSE: f64 = 1.45;
/// Degrees from the upright that the bores of the rotor lean towards its
/// axis by.
const LEAN: f64 = 45.0;
/// Units from the middle of the drawing of the vial, which a pose turns it
/// about, down to its foot, at the size the vial is shown at.
const HALF: f64 = 67.0 * SHARE;
/// Where the vial of the sample waits upright from the seat of its bore, over
/// the bore and inside the frame.
const OVER: [f64; 2] = [-30.0, -96.0];
/// Where the blank waits upright from the seat of its bore, above the frame
/// and under the lid.
const AWAY: [f64; 2] = [30.0, -231.0];
/// Units up the axis of its bore from its seat at which the foot of a vial
/// stands clear of the mouth of the bore, which lies 77 units up.
const POISED: f64 = 86.0;
/// Share of its width that the cap of a vial leaning in its bore shows from
/// above, along the line to the axis.
const LEANT: f64 = 0.84;
/// Share of its amount the ethanol carries as powder once `wet-grind` has
/// taken the powder up.
const CARRIED: f64 = 0.3436;
/// Share the ethanol is tinted by what `wet-grind` took out of the powder.
pub(super) const TINTED: f64 = 0.3436;
/// Share of the depth of the vial that the powder afloat takes as `wet-grind`
/// ends.
const AFLOAT: f64 = 0.2905;
/// How fast the powder settles in the ethanol, which packs it against the
/// outer wall while the rotor spins and leaves it afloat on the bench.
const SETTLING: f64 = 3e-6;
/// Share of its depth the blank is full of ethanol to, which weighs as much
/// as the vial of the sample with its balls.
const BALANCE: f64 = 0.62;
/// The balls by their names, each by where `wet-grind` leaves it from the
/// foot of the vial, in the units of the vial.
pub(super) const BALLS: [(&str, [f64; 2]); 3] =
    [("ball-0", [6.05, -40.11]), ("ball-1", [0.02, -21.66]), ("ball-2", [-8.63, -48.53])];
/// Units above the rim of the bowl that the lid waits at, above the frame and
/// above the blank.
const RAISED: f64 = 230.0;
/// Turns the rotor makes, which pack the powder.
const TURNS: f64 = 120.0;
/// Turns the rotor is seen to make from above, few enough to follow the caps
/// of the vials round.
const ROUNDS: f64 = 4.0;
/// The scanner on the code of the centrifuge cut open.
const SCANNER: Scanner = Scanner {
    code: [AXIS[0] - 186.0, AXIS[1] + 15.0, AXIS[0] - 144.0, AXIS[1] + 57.0],
    bracket: ("fine-bracket", 1.0),
    line: ("scan-bar", 1.05),
    margin: 6.5,
};
/// Where the check stands in the frame, and its scale.
const CHECK: ([f64; 2], f64) = ([AXIS[0] - 133.0, AXIS[1] - 180.0], 1.2);

/// Seconds between which the scanner reads the code of the centrifuge.
const READING: (f64, f64) = (0.2, 1.65);
/// Seconds between which the vial of the sample turns to the lean of its
/// bore, over the mouth.
const AIMING: (f64, f64) = (1.65, 2.0);
/// Seconds between which the vial of the sample slides down its bore.
const SEATING: (f64, f64) = (2.0, 2.4);
/// Seconds between which the blank comes down and turns to the lean of the
/// facing bore, over the mouth.
const LOWERING: (f64, f64) = (2.3, 2.7);
/// Seconds between which the blank slides down its bore.
const BALANCING: (f64, f64) = (2.7, 3.05);
/// Seconds between which the lid comes down onto the bowl.
const SHUTTING: (f64, f64) = (3.35, 3.95);
/// Seconds between which the view tips to the centrifuge from above.
const TIPPING: (f64, f64) = (3.95, 4.29);
/// Seconds between which the rotor spins.
const SPINNING: (f64, f64) = (4.29, 6.29);
/// Seconds between which the view tips back to the centrifuge cut open.
const RETURNING: (f64, f64) = (6.29, 6.63);
/// Seconds between which the camera closes in on the vial of the sample.
const CLOSING: (f64, f64) = (6.63, 7.33);
/// Seconds between which the camera draws back to the whole centrifuge,
/// while the vial of the sample comes out of its bore and stands upright.
const WIDENING: (f64, f64) = (TAKING.0, RIGHTING.1);
/// Seconds between which the lid rises off the bowl.
const OPENING: (f64, f64) = (7.43, 8.03);
/// Seconds between which the vial of the sample slides up out of its bore.
const TAKING: (f64, f64) = (7.58, 7.98);
/// Seconds between which the vial of the sample stands upright again where
/// it waited.
const RIGHTING: (f64, f64) = (TAKING.1, 8.48);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (8.23, 8.55);

/// Returns where a vial turned by `turn` degrees stands from the seat its
/// foot sits on, since a pose turns it about the middle of its drawing.
fn seat(turn: f64) -> [f64; 2] {
    let (sine, cosine) = turn.to_radians().sin_cos();
    [HALF * sine, HALF * (1.0 - cosine)]
}

/// Returns the way up the axis of a bore that turns its vial by `turn`
/// degrees, from the seat to where a vial stands clear of the mouth.
fn out(turn: f64) -> [f64; 2] {
    let (sine, cosine) = turn.to_radians().sin_cos();
    [POISED * sine, -POISED * cosine]
}

/// Returns the way of a vial from where it waits upright, `waits` from the
/// seat of its bore, to where it stands clear of the mouth of the bore,
/// turned by `turn` degrees with it.
fn aims(waits: [f64; 2], turn: f64) -> [f64; 2] {
    let (lands, clear) = (seat(turn), out(turn));
    [lands[0] + clear[0] - waits[0], lands[1] + clear[1] - waits[1]]
}

/// Adds the shut vial `id`, with ethanol up to `level` of its depth and what
/// `liquid` carries, upright at `waits` from the seat `bore` of the rotor.
fn waiting<'a>(
    scene: SceneBuilder<'a>,
    id: &str,
    (bore, waits): (&str, [f64; 2]),
    level: f64,
    liquid: Liquid,
) -> SceneBuilder<'a> {
    let carries = liquid.carries.is_some();
    let mut vial = filled(id, waits, level).attach("rotor", bore).liquid(liquid);
    if carries {
        vial.sediment = Some(Sediment { afloat: AFLOAT, ..Sediment::default() });
    }
    scene
        .instance_spec(vial)
        .instance_spec(
            InstanceSpec::new(
                format!("{id}-strap"),
                "vial-strap-shut",
                [FOOT[0] - LIP[0], FOOT[1] - LIP[1]],
            )
            .attach(id, "mouth")
            .strokes_follow_size(),
        )
        .instance_spec(
            InstanceSpec::new(format!("{id}-cap"), "vial-cap", held(HINGE))
                .attach(id, "origin")
                .strokes_follow_size(),
        )
}

/// Returns the ethanol as `wet-grind` leaves it, which carries the powder
/// and is tinted by what it took out of it, and in which the powder settles.
pub(super) fn extract() -> Liquid {
    let (carried, tint) = PAINTS;
    Liquid {
        carries: Some(Carried {
            share: CARRIED,
            sedimentation: SETTLING,
            paint: carried.to_owned(),
        }),
        extract: Some(Extract { paint: tint.to_owned(), share: TINTED }),
        ..Liquid::default()
    }
}

/// Adds the centrifuge cut open from the front and its rotor, the shut vial
/// of the sample upright over the bore right of the axis, with the ethanol,
/// the powder it carries and the balls as `wet-grind` leaves them, the shut
/// blank upright above the frame, full of ethanol to [`BALANCE`], and the lid
/// above the frame. The rotor, the vials and the lid ride the centrifuge.
fn section(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let scene = scene
        .instance_spec(
            InstanceSpec::new("centrifuge", "centrifuge-bowl", AXIS).strokes_follow_size(),
        )
        .instance_spec(
            InstanceSpec::new("rotor", "centrifuge-rotor", [0.0, 0.0])
                .attach("centrifuge", "origin")
                .strokes_follow_size(),
        );
    let mut scene = waiting(scene, "vial", ("right", OVER), LEVEL, extract());
    for (id, lies) in BALLS {
        scene = scene.instance_spec(
            InstanceSpec::new(id, "steel-ball", lies).inside("vial").strokes_follow_size(),
        );
    }
    waiting(scene, "blank", ("left", AWAY), BALANCE, Liquid::default()).instance_spec(
        InstanceSpec::new("lid", "centrifuge-lid", [0.0, 0.0])
            .attach("centrifuge", "lid")
            .strokes_follow_size()
            .pose(PartState { translate_y: -RAISED, ..PartState::default() }),
    )
}

/// Adds the centrifuge from above, which shows nothing, where the middle of
/// the centrifuge cut open stands. Its rotor carries the caps of the two
/// vials in their bores, the strap of each on its outer side, under the lid,
/// which is seen through. The rotor and the lid ride the body.
fn overhead(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let cap = |id: &str, place: &str, turn: f64| {
        InstanceSpec::new(id, "grinding-vial-top", [0.0, 0.0])
            .attach("turntable", place)
            .strokes_follow_size()
            .pose(PartState { rotate: turn, scale_x: LEANT, ..PartState::default() })
    };
    scene
        .instance_spec(
            InstanceSpec::new("above", "centrifuge-top", [AXIS[0], AXIS[1] - FOCUS])
                .strokes_follow_size()
                .pose(PartState { opacity: 0.0, ..PartState::default() }),
        )
        .instance_spec(
            InstanceSpec::new("turntable", "centrifuge-top-rotor", [0.0, 0.0])
                .attach("above", "origin")
                .strokes_follow_size(),
        )
        .instance_spec(cap("vial-above", "sample", 0.0))
        .instance_spec(cap("blank-above", "blank", 180.0))
        .instance_spec(
            InstanceSpec::new("cover", "centrifuge-cover", [0.0, 0.0])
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

/// Composes the scene of the grinding vial spun in the centrifuge. The
/// centrifuge shows cut open from the front, the vial of the sample upright
/// over the bore right of its axis. The scanner reads the code of the
/// centrifuge. The vial turns to the lean of its bore over the mouth and
/// slides down the bore along its axis, the blank comes down and into the
/// facing bore the same way, and the lid shuts. The view tips to the
/// centrifuge from above, where the rotor spins under the lid, the caps of
/// the two vials going round, and tips back to the centrifuge cut open once
/// the rotor rests. The powder lies packed against the outer wall of the foot
/// of the vial, under the clear ethanol, and the camera closes in on it. The
/// lid rises. The vial slides up out of its bore and stands upright where it
/// waited while the camera draws back, and the check confirms.
///
/// While the centrifuge shows from above, the rotor cut open whirls unseen,
/// which packs the powder. The vials ride that rotor, which whirls only their
/// liquids, so the balls are drawings the vial holds where `wet-grind` leaves
/// them.
///
/// The registry holds the standard animations of `svgoat`, the animations
/// `flip`, `whirl` and `twirl` of the crate and the drawings
/// `centrifuge-bowl`, `centrifuge-rotor`, `centrifuge-lid`, `centrifuge-top`,
/// `centrifuge-top-rotor`, `centrifuge-cover`, `grinding-vial-top`,
/// `vial-vessel`, `vial-strap-shut`, `vial-cap`, `steel-ball`,
/// `fine-bracket`, `scan-bar` and `check`. The theme holds the role `bloom`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn centrifuge_spin(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    let scene =
        SceneBuilder::new("centrifuge-spin", FRAME, Duration::from_millis(9050), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .light(super::daylight())
            .camera("centrifuge", WIDE);
    let scene = SCANNER
        .placed(overhead(section(scene)))
        .instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1));
    let scene = SCANNER.reads(scene, READING.0, READING.1);
    let (aimed, lowered) = (aims(OVER, -LEAN), aims(AWAY, LEAN));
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
