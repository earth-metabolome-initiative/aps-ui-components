//! The scene of the clear extract taken off the pellet.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Placeholder, SceneBuilder, StandardScene,
    liquid::{Deposit, Extract, Liquid, Sediment},
    state::PartState,
};

use super::{
    GLIDE, SWAY, Sample, Stage,
    balls_drop::SWUNG,
    centrifuge_spin::{self, STANDS, WAITS, WIDE, taken_up},
    ethanol_dose::{bent, slack, swung},
    scanner::Scanner,
    vial::{ETHANOL, FOOT, HINGE, SHARE, filled, held, racked},
};

/// Where the middle of the foot of the rack stands on the bench.
pub(super) const RACK: [f64; 2] = [114.0, 222.0];
/// Units from the middle of the rack to the seat of a vial, the extract vial
/// on the left and the grinding vial on the right.
const SEAT: f64 = 42.0;
/// Where the foot of the grinding vial hangs in its seat.
const VIAL: [f64; 2] = [RACK[0] + SEAT + racked(FOOT)[0], RACK[1] + racked(FOOT)[1]];
/// Units of its drawing the extract vial is shorter by than the grinding
/// vial, from the lower edge of the rim it hangs by down to its foot.
const SHORTER: f64 = 33.0;
/// Where the foot of the extract vial hangs in its seat.
pub(super) const EXTRACT: [f64; 2] = [RACK[0] - SEAT, VIAL[1] - SHARE * SHORTER];
/// Where the hinge of the cap of the extract vial stands from its foot, in
/// the units of its drawing.
const EXTRACT_HINGE: [f64; 2] = [34.0, -99.0];
/// Units of its drawing from the foot of the extract vial up to the middle
/// of its body, which it is placed by and thins to as it turns.
pub(super) const WAIST: f64 = 49.5;
/// Degrees the open cap of the extract vial is swung back by.
const EXTRACT_SWUNG: f64 = 105.0;
/// Where the middle of the code of the extract vial stands from its foot,
/// and half the side of its plate, in the units of its drawing.
const CODE: ([f64; 2], f64) = ([0.0, -55.0], 10.0);
/// Units outside the plate of the code that the brackets of the scanner
/// stand at.
const AROUND: f64 = 8.0;
/// The scanner on the code of the extract vial.
const SCANNER: Scanner = {
    let middle = [EXTRACT[0] + SHARE * CODE.0[0], EXTRACT[1] + SHARE * CODE.0[1]];
    let reach = SHARE * CODE.1 + AROUND;
    Scanner {
        code: [middle[0] - reach, middle[1] - reach, middle[0] + reach, middle[1] + reach],
        bracket: ("fine-bracket", 1.0),
        line: ("scan-bar", 0.6),
        margin: 6.0,
    }
};
/// Where the foot of the axis of the centrifuge stands, the bowl on the bench
/// left of the frame that holds the rack.
const CENTRIFUGE: [f64; 2] = [-220.0, 164.0];
/// Where the foot of the grinding vial stands as the scene opens, upright
/// over its bore as `centrifuge-spin` leaves it.
const TAKEN: [f64; 2] = [CENTRIFUGE[0] + WAITS[0], CENTRIFUGE[1] + WAITS[1]];
/// Size of the pipette against its drawing.
const TOOL: f64 = 0.8;
/// Where the end of the tip stands in the drawing of the grinding vial while
/// the pipette draws, over the notch between the two upper balls.
const NOTCH: [f64; 2] = [118.0, 160.0];
/// Where the end of the tip stands in the frame while the pipette draws.
const DRAWS: [f64; 2] =
    [VIAL[0] + SHARE * (NOTCH[0] - FOOT[0]), VIAL[1] + SHARE * (NOTCH[1] - FOOT[1])];
/// Height in the frame at which the end of the tip waits and ends, the whole
/// pipette above the frame and above what the camera shows while it is drawn
/// back over the rack.
const AWAY: f64 = -90.0;
/// Height in the frame at which the end of the tip crosses to the extract
/// vial, over its open cap.
const OVER: f64 = 70.0;
/// Where the end of the tip stands in the frame while the pipette gives, low
/// enough in the extract vial for the frame to hold the whole pipette.
const GIVES: [f64; 2] = [EXTRACT[0], 169.0];
/// Units of its drawing the button of the pipette goes down by.
const PRESS: f64 = 9.0;
/// Share of what its tip holds that the pipette draws, clear extract from
/// over the balls.
const DOSE: f64 = 0.85;
/// Units the grinding vial rises by, which takes it above the frame.
const GONE: f64 = 230.0;
/// Where the check stands in the frame, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 40.0], 0.75);

/// Seconds between which the grinding vial travels from over its bore to
/// over its seat in the rack, the camera with it as far back.
const CARRYING: (f64, f64) = (0.4, 1.4);
/// Seconds between which the grinding vial comes down into its seat while
/// the camera closes in on the rack.
const SEATING: (f64, f64) = (1.4, 2.0);
/// Seconds between which the scanner reads the code of the extract vial.
const READING: (f64, f64) = (2.2, 3.65);
/// Seconds at which the cap of the grinding vial starts to swing back, the
/// strap starts to lie and the cap is open.
const UNCAPPING: [f64; 3] = [3.7, 4.0, 4.3];
/// Seconds between which the pipette comes down into the grinding vial.
const LOWERING: (f64, f64) = (4.1, 5.0);
/// Seconds between which the button goes down on the way.
const PRESSING: (f64, f64) = (4.5, 4.8);
/// Seconds between which the button rises and the extract goes up the tip.
const DRAWING: (f64, f64) = (5.1, 6.0);
/// Seconds between which the pipette rises out of the grinding vial.
const LIFTING: (f64, f64) = (6.1, 6.55);
/// Seconds between which the pipette crosses to the extract vial.
const CROSSING: (f64, f64) = (6.55, 7.55);
/// Seconds between which the pipette comes down into the extract vial.
const DIPPING: (f64, f64) = (7.55, 8.05);
/// Seconds between which the button goes down and the extract leaves the
/// tip.
const GIVING: (f64, f64) = (8.15, 8.95);
/// Seconds between which the pipette leaves by the top of the frame.
const LEAVING: (f64, f64) = (9.05, 9.75);
/// Seconds at which the cap of the extract vial starts to swing, its strap
/// starts to show and the cap is shut.
const CAPPING: [f64; 3] = [9.55, 9.85, 10.15];
/// Seconds between which the grinding vial leaves by the top of the frame.
const DISCARDING: (f64, f64) = (10.1, 10.7);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (10.7, 11.02);

/// Returns the powder of `sample` as the rotor packed it into the pellet,
/// which `centrifuge-spin` ends with, its amount a share of the liquid the
/// vial holds when full and the way into it from the extract in radians.
pub(super) fn pellet(sample: Sample) -> Sediment {
    let (packed, towards) = match sample {
        Sample::Filter => (0.1317, 0.8349),
        Sample::Insect => (0.1763, 0.8456),
    };
    Sediment { layers: vec![Deposit { pellet: packed, afloat: 0.0 }], towards }
}

/// Returns a clear liquid tinted as the extract of `sample` is once the powder
/// has settled out of it, pulled down as the ethanol of `centrifuge-spin` is.
fn tinted(sample: Sample) -> Liquid {
    Liquid {
        extracts: vec![Extract { paint: sample.tint(), share: taken_up(sample) }],
        ..centrifuge_spin::ethanol()
    }
}

/// Adds the extract vial with its foot at `foot`, full of the extract of
/// `sample` to `level` of its depth, with its cap and the strap of the shut
/// cap, which ride it. Its cap is shut under the strap where `shut`, and swung
/// back with no strap otherwise.
pub(super) fn capped(
    scene: SceneBuilder<'_>,
    sample: Sample,
    foot: [f64; 2],
    level: f64,
    shut: bool,
) -> SceneBuilder<'_> {
    let (strapped, swung) = if shut { (1.0, 0.0) } else { (0.0, EXTRACT_SWUNG) };
    scene
        .instance_spec(
            InstanceSpec::placeholder(
                "extract-vial",
                Placeholder::new("extract-vial").part("body"),
                [foot[0], foot[1] - SHARE * WAIST],
            )
            .scale(SHARE)
            .strokes_follow_size()
            .slot("liquid", ETHANOL)
            .part("liquid", PartState { scale_y: level, ..PartState::default() })
            .liquid(tinted(sample)),
        )
        .instance_spec(
            InstanceSpec::placeholder(
                "extract-strap",
                Placeholder::new("extract-vial").part("strap"),
                [0.0, 0.0],
            )
            .attach("extract-vial", "foot")
            .strokes_follow_size()
            .pose(PartState { opacity: strapped, ..PartState::default() }),
        )
        .instance_spec(
            InstanceSpec::placeholder(
                "extract-cap",
                Placeholder::new("extract-vial").part("cap"),
                EXTRACT_HINGE,
            )
            .attach("extract-vial", "foot")
            .strokes_follow_size()
            .pose(PartState { rotate: swung, ..PartState::default() }),
        )
}

/// Adds the shut grinding vial upright over its bore as `centrifuge-spin`
/// leaves it, the powder of `sample` packed under the clear extract and the
/// balls where they lay, with its cap and both its straps, which ride it.
fn spun(scene: SceneBuilder<'_>, sample: Sample) -> SceneBuilder<'_> {
    let mut vial = filled("vial", TAKEN, STANDS).liquid(centrifuge_spin::extract(sample));
    vial.sediment = Some(pellet(sample));
    let scene =
        scene.instance_spec(vial).instance_spec(bent()).instance_spec(slack()).instance_spec(
            InstanceSpec::placeholder("cap", Placeholder::new("vial").part("cap"), held(HINGE))
                .attach("vial", "foot")
                .strokes_follow_size(),
        );
    centrifuge_spin::balls(scene, sample)
}

/// Adds the steps by which the grinding vial travels from over its bore to
/// over its seat in the rack, the camera with it as far back, and comes down
/// into the seat while the camera closes in on the rack.
fn seated(mut scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let moves = [
        ([VIAL[0] - TAKEN[0], 0.0], CARRYING, GLIDE, WIDE),
        ([0.0, VIAL[1] - TAKEN[1]], SEATING, SWAY, 1.0),
    ];
    for (way, span, easing, zoom) in moves {
        scene = scene
            .step(
                "camera",
                &["rack"],
                span.0,
                span.1,
                Params::new().with("zoom", zoom).with("easing", easing),
            )
            .step(
                "tween",
                &["vial"],
                span.0,
                span.1,
                Params::new().with("translate", way).with("easing", easing),
            );
    }
    scene
}

/// Adds the step that carries the pipette by `way` between the seconds of
/// `span`.
fn carried(scene: SceneBuilder<'_>, way: [f64; 2], span: (f64, f64)) -> SceneBuilder<'_> {
    scene.step(
        "tween",
        &["pipette"],
        span.0,
        span.1,
        Params::new().with("translate", way).with("easing", GLIDE),
    )
}

/// Adds the step that moves the button of the pipette down by `down` units of
/// its drawing between the seconds of `span`.
fn pressed(scene: SceneBuilder<'_>, down: f64, span: (f64, f64)) -> SceneBuilder<'_> {
    scene.step(
        "tween",
        &["pipette"],
        span.0,
        span.1,
        Params::new().with("part", "button").with("translate", [0.0, down]).with("easing", SWAY),
    )
}

/// Adds the steps by which the pipette comes down into the grinding vial with
/// its button pressed on the way, draws the extract that lies over the end of
/// its tip, crosses over the open cap of the extract vial, gives the extract
/// and leaves by the top of the frame.
fn stroke(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let scene = carried(scene, [0.0, DRAWS[1] - AWAY], LOWERING);
    let scene = pressed(scene, PRESS, PRESSING).step(
        "draw",
        &["pipette"],
        DRAWING.0,
        DRAWING.1,
        Params::new().with("amount", DOSE),
    );
    let scene = carried(pressed(scene, -PRESS, DRAWING), [0.0, OVER - DRAWS[1]], LIFTING);
    let scene = carried(scene, [GIVES[0] - DRAWS[0], 0.0], CROSSING);
    let scene = carried(scene, [0.0, GIVES[1] - OVER], DIPPING).step(
        "expel",
        &["pipette"],
        GIVING.0,
        GIVING.1,
        Params::new(),
    );
    carried(pressed(scene, PRESS, GIVING), [0.0, AWAY - GIVES[1]], LEAVING)
}

/// Composes the scene of the clear extract taken off the pellet. The camera
/// opens on the centrifuge cut open as `centrifuge-spin` leaves it, the shut
/// grinding vial upright over its bore, the powder packed on the wall of its
/// foot under the clear extract. The vial travels to over the bench, the
/// camera with it as far back, and comes down into the right seat of a rack
/// while the camera closes in. In the left seat of the rack the open extract
/// vial hangs empty. The scanner reads the code of the
/// extract vial. The cap of the grinding vial swings back and the pipette
/// comes down from above the frame, its tip to over the notch between the two
/// upper balls. Its button rises and the level falls, the balls still under
/// it. The pipette crosses to the extract vial, its button goes down and the
/// extract rises there. The pipette leaves by the top of the frame, the cap
/// of the extract vial swings shut, the grinding vial leaves by the top with
/// its pellet and its balls, and the check confirms.
///
/// The centrifuge is drawn first and the pipette next, under the vials and
/// the rack. The code, the rim and the wall of a vial show over the tip that
/// is down in it, the front plate of the rack shows over it too, and the
/// liquid of a vial hides what of the tip it wets. The rack is drawn over
/// the vials. The balls are drawings the grinding vial holds where
/// `centrifuge-spin` leaves them.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn extract_take(stage: Stage<'_>, sample: Sample) -> Result<Built<StandardScene>, BuildError> {
    let scene = stage
        .scene("extract-take", Duration::from_millis(11_520))
        .seam(Duration::ZERO, Duration::from_millis(200))
        .light(super::daylight())
        .camera("centrifuge", WIDE);
    let scene = centrifuge_spin::emptied(scene, CENTRIFUGE).instance_spec(
        InstanceSpec::placeholder("pipette", "pipette", [DRAWS[0], AWAY])
            .scale(TOOL)
            .slot("liquid", ETHANOL)
            .part("liquid", PartState { scale_y: 0.0, ..PartState::default() })
            .liquid(tinted(sample)),
    );
    let scene = spun(capped(scene, sample, EXTRACT, 0.0, false), sample).placeholder(
        "rack",
        "pair-rack",
        RACK,
    );
    let scene = SCANNER
        .placed(scene)
        .instance_spec(InstanceSpec::scene("check", "check", CHECK.0).scale(CHECK.1));
    let scene = SCANNER.reads(seated(scene), READING.0, READING.1);
    let scene = swung(scene, SWUNG, UNCAPPING, ["strap-shut", "strap-open"], SWAY);
    let [swings, shows, shut] = CAPPING;
    stroke(scene)
        .step(
            "tween",
            &["extract-cap"],
            swings,
            shut,
            Params::new().with("rotate", -EXTRACT_SWUNG).with("easing", SWAY),
        )
        .step("fade", &["extract-strap"], shows, shut, Params::new().with("easing", "linear"))
        .step(
            "tween",
            &["vial"],
            DISCARDING.0,
            DISCARDING.1,
            Params::new().with("translate", [0.0, -GONE]).with("easing", GLIDE),
        )
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
