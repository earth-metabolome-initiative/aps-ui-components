//! The scene of the ethanol dosed onto the ground sample.

use core::time::Duration;

use svgoat::{
    AnchorPoint, BuildError, Built, InstanceSpec, Mechanics, Params, Placeholder, SceneBuilder,
    StandardScene, state::PartState,
};

use super::{
    GLIDE, SWAY, Sample, Stage,
    balls_drop::SWUNG,
    ground,
    scanner::Scanner,
    vial::{ETHANOL, SHARE, racked, riding, vessel},
    vial_clamp::{BASE, CLAMPS, LIFTED, PLATE, RAISED},
    vial_grind::{self, BOUNCE, CHECK, ELEMENTS, STEEL},
};

/// Where the middle of the foot of the rack stands on the bench once the vial
/// is under the spout, far enough to the left of the mill that neither shows
/// in the frame of the other.
pub(super) const SEAT: [f64; 2] = [PLATE[0] - 215.0, 222.0];
/// Units the piston of the dispenser lies under where its drawing has it
/// while the cylinder is empty, the height of the dose.
const STROKE: f64 = 18.95;
/// Units the level of the bottle falls by as the dose is drawn, on the curve
/// the dose is drawn on.
const SINKS: (f64, &str) = (6.45, "bezier(0.5,1,0.89,1)");
/// Share of its depth the bottle holds, and units its level line lies under
/// where its drawing has it, once the dose is drawn.
pub(super) const DRAWN: (f64, f64) = (0.870_209, SINKS.0);
/// Units to the right of the seat at which the rack takes the vial, clear of
/// the spout.
pub(super) const ASIDE: f64 = 30.0;
/// Units the vial rises by out of the mill, which takes all but its foot
/// above the frame.
pub(super) const LIFT: f64 = 105.0;
/// Units outside the code plate of the bottle that the brackets of the scanner
/// stand at.
const AROUND: f64 = 9.12;

/// Seconds between which the camera draws back to the mill.
const DRAWING_BACK: (f64, f64) = (0.4, 1.3);
/// Seconds at which the hood rises, hovers, leaves and is outside the frame.
const OPENING: [f64; 4] = [0.6, 0.85, 0.95, 1.35];
/// Seconds between which the bar goes up its posts.
const UNBARRING: (f64, f64) = (1.4, 1.7);
/// Seconds between which the vial rises out of the mill.
pub(super) const LIFTING: (f64, f64) = (1.8, 2.4);
/// Seconds at which the vial is above the rack on the bench and hangs in it.
const ARRIVING: (f64, f64) = (3.3, 3.95);
/// Seconds at which the cap starts to swing back, the strap starts to lie
/// and the cap is open, the vial still clear of the spout.
const UNCAPPING: [f64; 3] = [4.05, 4.35, 4.65];
/// Seconds between which the rack slides the open vial under the spout.
const SLIDING: (f64, f64) = (4.75, 5.2);
/// Seconds between which the scanner reads the code of the bottle.
const READING: (f64, f64) = (5.3, 6.75);
/// Seconds between which the piston rises and the dose shows in the cylinder.
const DRAWING: (f64, f64) = (6.85, 7.45);
/// Seconds between which the camera closes in on the vial.
const CLOSING: (f64, f64) = (7.55, 8.45);
/// Seconds between which the piston comes down and the dose falls.
const DOSING: (f64, f64) = (8.55, 10.15);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (10.45, 10.77);

/// Returns where a place, given from the foot of the vial in the units of its
/// drawing, stands in the frame while
/// the vial hangs in the rack under the spout.
pub(super) const fn stands(place: [f64; 2]) -> [f64; 2] {
    let [across, down] = racked(place);
    [SEAT[0] + across, SEAT[1] + down]
}

/// Returns the strap of the cap of the vial as `id`, in its state `state`,
/// which rides the vial.
fn strap(id: &str, state: &str) -> InstanceSpec {
    riding(id, "strap", ("vial", "foot")).state(state)
}

/// Returns the strap `strap-open` as it lies while the cap is swung back.
pub(super) fn slack() -> InstanceSpec {
    strap("strap-open", "open")
}

/// Returns the strap `strap-shut` as it bends while the cap is shut.
pub(super) fn bent() -> InstanceSpec {
    strap("strap-shut", "shut")
}

/// Returns the scanner on the code plate of the bottle, as large as the one on
/// the code of the mill.
fn scanner(stage: Stage<'_>) -> Result<Scanner, BuildError> {
    let reach = |key, marks| stage.reach("ethanol-dose", key, marks);
    let [tip, _] = reach("dispenser", ["origin", "tip"])?;
    let corner = |anchor| {
        let [across, down] = reach("solvent", ["origin", anchor])?;
        Ok::<_, BuildError>([SEAT[0] - tip + across, SEAT[1] + down])
    };
    let scanner = Scanner {
        code: [0.0; 4],
        bracket: ("fine-bracket", 1.0),
        line: ("scan-bar", 18.0 / 17.0),
        margin: 7.0,
    };
    Ok(scanner.around([corner("code-start")?, corner("code-end")?], AROUND))
}

/// Adds the shut mill and the bottle of ethanol on the bench, full, under its
/// dispenser.
fn staged(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let scene = scene
        .placeholder("hood", Placeholder::new("mill").part("hood"), [PLATE[0], BASE[1]])
        .placeholder("mill", Placeholder::new("mill").part("body"), BASE)
        .placeholder("plate", Placeholder::new("mill").part("plate"), PLATE);
    bench(scene, (1.0, 0.0))
}

/// Adds the bottle of ethanol on the bench under its dispenser, the tip of the
/// spout over the seat, the cylinder empty and the piston down. The bottle
/// holds the first of `drawn` of its depth, and its level line lies the second
/// of `drawn` units under where its drawing has it.
pub(super) fn bench(scene: SceneBuilder<'_>, (holds, sunk): (f64, f64)) -> SceneBuilder<'_> {
    scene
        .instance_spec(
            InstanceSpec::placeholder("bottle", "solvent", AnchorPoint::new("dispenser", "origin"))
                .slot("liquid", ETHANOL)
                .part("liquid", PartState { scale_y: holds, ..PartState::default() })
                .part("level", PartState { translate_y: sunk, ..PartState::default() }),
        )
        .instance_spec(
            InstanceSpec::placeholder("dispenser", "dispenser", SEAT)
                .aligned_x("tip")
                .slot("liquid", ETHANOL)
                .part("liquid", PartState { scale_y: 0.0, ..PartState::default() })
                .part("plunger", PartState { translate_y: STROKE, ..PartState::default() }),
        )
}

/// Adds the shut vial as a vessel in the frame, where it hangs in the rack of
/// the mill, with its cap and both its straps, which ride it, the powder in
/// its foot and the balls as bodies on the powder.
fn loaded(scene: SceneBuilder<'_>, sample: Sample) -> SceneBuilder<'_> {
    let ground = ground::ground(sample);
    let walls = Mechanics::default().restitution(BOUNCE);
    let mut scene = scene
        .instance_spec(vessel(vial_grind::stands([0.0; 2]), walls, 0.0))
        .instance_spec(bent())
        .instance_spec(slack())
        .instance_spec(riding("cap", "cap", ("vial", "hinge")))
        .instance_spec(ground.powder());
    for (id, lies, turn) in ground.balls {
        scene = scene
            .instance_spec(ground::ball(
                id,
                vial_grind::stands(lies),
                turn,
                Mechanics::default().density(STEEL).restitution(BOUNCE),
            ))
            .step("release", &[id], 0.0, 0.0, Params::new());
    }
    scene
}

/// Adds the steps by which the camera draws back to the mill while the hood
/// rises, hovers and leaves, the bar goes up its posts and the vial rises out
/// of its seat.
pub(super) fn opened(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [rises, hovers, leaves, gone] = OPENING;
    scene
        .step(
            "camera",
            &["mill"],
            DRAWING_BACK.0,
            DRAWING_BACK.1,
            Params::new().with("zoom", 1.0).with("easing", GLIDE),
        )
        .step(
            "tween",
            &["hood"],
            rises,
            hovers,
            Params::new().with("translate", [0.0, -LIFTED.1]).with("easing", SWAY),
        )
        .step(
            "tween",
            &["hood"],
            leaves,
            gone,
            Params::new().with("translate", [0.0, LIFTED.1 - LIFTED.0]).with("easing", GLIDE),
        )
        .step(
            "tween",
            &["bar"],
            UNBARRING.0,
            UNBARRING.1,
            Params::new().with("translate", [0.0, -RAISED]).with("easing", GLIDE),
        )
        .step(
            "tween",
            &["vial"],
            LIFTING.0,
            LIFTING.1,
            Params::new().with("translate", [0.0, -LIFT]).with("easing", GLIDE),
        )
}

/// Adds the steps by which the vial travels to the bench, the camera with it,
/// and comes down into the rack that waits clear of the spout.
fn carried(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let (clear, (above, hangs)) = (LIFTING.1, ARRIVING);
    scene
        .step(
            "tween",
            &["vial"],
            clear,
            above,
            Params::new()
                .with("translate", [SEAT[0] + ASIDE - PLATE[0], 0.0])
                .with("easing", GLIDE),
        )
        .step("camera", &["dispenser"], clear, above, Params::new().with("easing", GLIDE))
        .step(
            "tween",
            &["vial"],
            above,
            hangs,
            Params::new().with("translate", [0.0, LIFT + SEAT[1] - PLATE[1]]).with("easing", SWAY),
        )
}

/// Adds the steps by which the rack on the bench slides each of `free`, which
/// hangs in it and rides nothing, by `way` units across between the seconds
/// of `span`.
pub(super) fn slid<'a>(
    mut scene: SceneBuilder<'a>,
    free: &[&str],
    way: f64,
    span: (f64, f64),
) -> SceneBuilder<'a> {
    for thing in [["bench-rack"].as_slice(), free].concat() {
        scene = scene.step(
            "tween",
            &[thing],
            span.0,
            span.1,
            Params::new().with("translate", [way, 0.0]).with("easing", GLIDE),
        );
    }
    scene
}

/// Adds the steps by which the cap swings by `turn` degrees between the
/// seconds `swings` and `done` while the strap `from` gives way to the strap
/// `to` from the second `bends`.
pub(super) fn swung<'a>(
    scene: SceneBuilder<'a>,
    turn: f64,
    [swings, bends, done]: [f64; 3],
    [from, to]: [&str; 2],
    easing: &str,
) -> SceneBuilder<'a> {
    scene
        .step(
            "tween",
            &["cap"],
            swings,
            done,
            Params::new().with("rotate", turn).with("easing", easing),
        )
        .step("cross-fade", &[from, to], bends, done, Params::new().with("easing", "linear"))
}

/// Composes the scene of the ethanol dosed onto the ground sample. The camera
/// opens close on the shut vial in the shut mill and draws back. The hood
/// lifts off, the bar goes up its posts and the vial rises out of its seat and
/// travels to the bench, the camera with it, where the bottle of ethanol
/// stands under its dispenser. The vial comes down into a rack clear of the
/// spout, its cap swings back, and the rack slides it under the spout. The
/// scanner reads the code of the bottle. The piston rises and the dose shows
/// in the cylinder, the camera closes in on the vial, the piston comes down
/// and the dose falls from the spout onto the powder. The check confirms
/// beside the open vial, which `wet-grind` shuts once it is clear of the
/// spout.
///
/// The vial stands in the frame, since a vessel that bodies meet rides
/// nothing. Both racks are drawn over it.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn ethanol_dose(stage: Stage<'_>, sample: Sample) -> Result<Built<StandardScene>, BuildError> {
    let scanner = scanner(stage)?;
    let scene = stage
        .scene("ethanol-dose", Duration::from_millis(11_250))
        .seam(Duration::ZERO, Duration::from_millis(200))
        .light(super::daylight())
        .element_limit(ELEMENTS)
        .camera("vial", 1.0 / SHARE);
    let scene = loaded(staged(scene), sample)
        .placeholder("mill-rack", Placeholder::new("mill").part("rack"), PLATE)
        .placeholder("bar", Placeholder::new("mill").part("bar"), [PLATE[0], PLATE[1] - CLAMPS])
        .placeholder("bench-rack", "rack", [SEAT[0] + ASIDE, SEAT[1]])
        .instance_spec(
            InstanceSpec::scene("check", "check", stands(CHECK.0)).scale(SHARE * CHECK.1),
        );
    let scene = swung(
        carried(opened(scanner.placed(scene))),
        SWUNG,
        UNCAPPING,
        ["strap-shut", "strap-open"],
        SWAY,
    );
    let scene = slid(scene, &["vial"], -ASIDE, SLIDING);
    scanner
        .reads(scene, READING.0, READING.1)
        .step("draw", &["dispenser"], DRAWING.0, DRAWING.1, Params::new())
        .step(
            "tween",
            &["bottle"],
            DRAWING.0,
            DRAWING.1,
            Params::new()
                .with("part", "level")
                .with("translate", [0.0, SINKS.0])
                .with("easing", SINKS.1),
        )
        .step(
            "camera",
            &["vial"],
            CLOSING.0,
            CLOSING.1,
            Params::new().with("zoom", 1.0 / SHARE).with("easing", GLIDE),
        )
        .step("expel", &["dispenser"], DOSING.0, DOSING.1, Params::new())
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
