//! The scene of the dried sample ground to powder in the mill.

use core::time::Duration;

use svgoat::{
    BuildError, Built, Fracture, Grains, InstanceSpec, Mechanics, Params, Placeholder,
    SceneBuilder, StandardScene, state::PartState,
};

use super::{
    SWAY, Sample, Stage, balls_drop, fitting, ground,
    vial::{self, SHARE, beside, racked, riding, vessel},
    vial_clamp::{BASE, CLAMPS, PLATE},
};

/// Second at which the plate of the mill starts to shake.
const SHAKES: f64 = 0.4;
/// Times the plate goes up and down, and times a second it does.
const CYCLES: (u32, f64) = (16, 8.0);
/// Units the plate goes up by and down by from where it stands.
const REACH: f64 = 5.0;
/// Share of the speed at which two of the vial, its cap, the balls and the
/// pieces meet that they part at.
pub(super) const BOUNCE: f64 = 0.5;
/// Mass of a steel ball for each square unit it covers, that of a piece of
/// the sample being 1.
pub(super) const STEEL: f64 = 11.8;
/// Returns the energy a unit of crack takes of the blow that breaks a piece of
/// `sample`, and the side in units of the square that the smallest chip
/// covers, under which a chip turns into powder.
const fn brittle(sample: Sample) -> (f64, f64) {
    match sample {
        Sample::Filter => (2.4e4, 4.0),
        Sample::Insect => (1.4e4, 6.0),
    }
}
/// Elements the scene holds at most, the chips and the grains of the powder
/// among them.
pub(super) const ELEMENTS: usize = 800;
/// Where the check stands from the foot of the vial in the units of its
/// drawing, and its scale there.
pub(super) const CHECK: ([f64; 2], f64) = ([50.0, -46.0], 0.75);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (3.0, 3.32);

/// Returns where a place, given from the foot of the vial in the units of its
/// drawing, stands in the frame while the foot of the vial hangs at `hangs` in
/// the rack of the mill.
pub(super) const fn stands(hangs: f64, place: [f64; 2]) -> [f64; 2] {
    let [across, down] = racked(hangs, place);
    [PLATE[0] + across, PLATE[1] + down]
}

/// Adds the shut vial as a vessel in the frame, its foot at `hangs` in the
/// rack of the mill, with its strap, its cap as a body that shuts its mouth,
/// the powder as a mass of no grain, and the balls and the pieces as bodies
/// where they rest. A blow breaks a piece into chips, and a chip too small to
/// break turns into grains of the powder.
fn loaded(scene: SceneBuilder<'_>, sample: Sample, hangs: f64) -> SceneBuilder<'_> {
    let walls = Mechanics::default().restitution(BOUNCE);
    let thrown = |density: f64| Mechanics::default().density(density).restitution(BOUNCE);
    let (toughness, smallest) = brittle(sample);
    let mut scene = scene
        .instance_spec(vessel(stands(hangs, [0.0; 2]), walls.clone(), 0.0))
        .instance_spec(riding("strap-shut", "strap", ("vial", "foot")))
        .instance_spec(beside("cap", "cap", "hinge").mechanics(walls))
        .instance_spec(
            InstanceSpec::redraw("powder", ground::grain(), [0.0, 0.0])
                .grains(Grains::new(0))
                .inside("vial")
                .role(sample.ground())
                .mechanics(Mechanics::default()),
        );
    for (id, rests) in balls_drop::rested(sample) {
        scene = scene
            .instance_spec(
                fitting(id, "balls", stands(hangs, rests))
                    .scale(SHARE)
                    .strokes_follow_size()
                    .mechanics(thrown(STEEL)),
            )
            .step("release", &[id], 0.0, 0.0, Params::new());
    }
    for (piece, (lies, turn)) in balls_drop::laid(sample) {
        let breaks = Fracture::new(toughness, smallest).grinds_into("powder");
        scene = scene
            .instance_spec(
                piece
                    .free(stands(hangs, lies), SHARE)
                    .pose(PartState { rotate: turn, ..PartState::default() })
                    .mechanics(thrown(1.0).fracture(breaks)),
            )
            .step("release", &[piece.id], 0.0, 0.0, Params::new());
    }
    scene
}

/// Adds the steps by which each of `things` goes [`REACH`] units up and as
/// far down from where it stands, from the second `starts`, as many times and
/// as fast as [`CYCLES`] states, and ends where it stood.
pub(super) fn shaken<'a>(
    mut scene: SceneBuilder<'a>,
    things: &[&str],
    starts: f64,
) -> SceneBuilder<'a> {
    let (cycles, rate) = CYCLES;
    let quarter = 0.25 / rate;
    let swings = (0..2 * cycles - 1).map(|swing| {
        let down = if swing % 2 == 0 { 2.0 * REACH } else { -2.0 * REACH };
        (1 + 2 * swing, 3 + 2 * swing, down)
    });
    let strokes = core::iter::once((0, 1, -REACH)).chain(swings).chain(core::iter::once((
        4 * cycles - 1,
        4 * cycles,
        -REACH,
    )));
    for (from, until, down) in strokes {
        let (start, end) = (f64::from(from), f64::from(until));
        for &thing in things {
            scene = scene.step(
                "tween",
                &[thing],
                starts + start * quarter,
                starts + end * quarter,
                Params::new().with("translate", [0.0, down]).with("easing", SWAY),
            );
        }
    }
    scene
}

/// Composes the scene of the dried `sample` ground to powder in the mill. The
/// camera is close on the shut vial, which hangs in the rack of the shut mill
/// with the balls in its foot and the pieces over them. The plate shakes up
/// and down with the rack, the bar, the vial and its cap. The balls fly the
/// length of the vial, the pieces break into chips and the chips grind into
/// powder. The plate comes back to where it stood, the powder lies in the foot
/// of the vial with the balls on it, and the check confirms beside the vial.
///
/// The vial stands in the frame, since a vessel that bodies meet rides
/// nothing. The rack is drawn over it.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn vial_grind(stage: Stage<'_>, sample: Sample) -> Result<Built<StandardScene>, BuildError> {
    let hangs = vial::hangs(stage, "vial-grind")?;
    let scene = stage
        .scene("vial-grind", Duration::from_millis(3820))
        .seam(Duration::ZERO, Duration::from_millis(200))
        .light(super::daylight())
        .element_limit(ELEMENTS)
        .camera("vial", 1.0 / SHARE)
        .instance_spec(fitting("hood", Placeholder::new("mill").part("hood"), [PLATE[0], BASE[1]]))
        .instance_spec(fitting("mill", Placeholder::new("mill").part("body"), BASE))
        .instance_spec(fitting("plate", Placeholder::new("mill").part("plate"), PLATE));
    let scene = loaded(scene, sample, hangs)
        .instance_spec(fitting("mill-rack", Placeholder::new("mill").part("rack"), PLATE))
        .instance_spec(fitting(
            "bar",
            Placeholder::new("mill").part("bar"),
            [PLATE[0], PLATE[1] - CLAMPS],
        ))
        .instance_spec(
            InstanceSpec::scene("check", "check", stands(hangs, CHECK.0)).scale(SHARE * CHECK.1),
        );
    shaken(scene, &["plate", "mill-rack", "bar", "vial", "cap"], SHAKES)
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
