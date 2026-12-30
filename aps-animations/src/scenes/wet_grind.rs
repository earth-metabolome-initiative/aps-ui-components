//! The scene of the ground sample ground wet in the ethanol.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Mechanics, Params, Registry, SceneBuilder, StandardScene,
    Theme,
    liquid::{Carried, Liquid, Uptake},
    state::PartState,
};

use super::{
    FRAME, GLIDE, SWAY, Sample,
    balls_drop::SWUNG,
    dosed,
    ethanol_dose::{self, ASIDE, DRAWN, LIFT, SEAT, slid, strap, swung},
    ground,
    vial::{FOOT, HINGE, LIP, SHARE, vessel},
    vial_clamp::{self, BASE, CLAMPS, LIFTED, PLATE, RAISED},
    vial_grind::{self, BOUNCE, CHECK, ELEMENTS, STEEL},
};

/// Share of its depth the vial is full of ethanol to.
pub(super) const LEVEL: f64 = 0.45;
/// Returns the seconds a grain of the powder of `sample` moves under the
/// stirred ethanol before the ethanol takes it up, fewer for the insect, which
/// leaves more powder to take up in the same shake.
const fn takes(sample: Sample) -> f64 {
    match sample {
        Sample::Filter => 0.04,
        Sample::Insect => 0.03,
    }
}
/// Units a second squared the ethanol is pulled down by, more than the plate
/// of the mill speeds the vial up by, which keeps the ethanol in the foot of
/// the vial through the shake and on its way between the stations.
pub(super) const PULL: f64 = 30_000.0;
/// Share of its pull the vial speeds up by past which the ethanol is
/// stirred, under what the shake of the plate does. The way to the mill
/// reaches it only for the frame in which the vial lands in its seat, the
/// frame in which the bar lands on the cap and the frame in which the hood
/// lands on the base.
const SHAKING: f64 = 0.27;
/// Units a second a ball moves at against the vial past which it stirs the
/// ethanol, over what the ethanol lifts the balls at as the vial ends its
/// rise and over what the shake throws them at, which leaves the stirring
/// to the plate.
const STIRRING: f64 = 600.0;
/// The vial and its cap, which stand free in the frame and go where the vial
/// goes.
const VIAL: [&str; 2] = ["vial", "cap"];

/// Seconds between which the camera draws back to the dispenser.
const DRAWING_BACK: (f64, f64) = (0.4, 1.3);
/// Seconds between which the rack slides the vial out from under the spout.
const SLIDING: (f64, f64) = (1.4, 1.85);
/// Seconds at which the cap starts to swing, the strap starts to bend and the
/// cap is shut, the vial clear of the spout.
const CAPPING: [f64; 3] = [1.95, 2.25, 2.55];
/// Seconds between which the vial rises out of the rack on the bench.
const LIFTING: (f64, f64) = (2.65, 3.3);
/// Seconds at which the vial is above its seat in the mill and sits in it.
const ARRIVING: (f64, f64) = (4.2, 4.8);
/// Seconds between which the bar comes down onto the cap.
const BARRING: (f64, f64) = (5.0, 5.3);
/// Seconds at which the hood comes back, hovers, comes down and is seated.
const SHUTTING: [f64; 4] = [5.5, 5.9, 6.0, 6.25];
/// Seconds between which the camera closes in on the vial.
const CLOSING: (f64, f64) = (6.5, 7.4);
/// Second at which the plate of the mill starts to shake.
const SHAKES: f64 = 7.6;
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (10.2, 10.52);

/// Returns the ethanol, which takes the powder of `sample` up while it is
/// stirred, carries it as a veil that does not settle and is tinted by what it
/// takes out of it.
fn ethanol(sample: Sample) -> Liquid {
    Liquid {
        carries: vec![Carried {
            share: 0.0,
            sedimentation: 0.0,
            paint: sample.powder(),
            takes_up: Some(Uptake {
                mass: "powder".to_owned(),
                seconds: takes(sample),
                shaking: SHAKING,
                stirring: STIRRING,
                tint: Some(sample.tint()),
            }),
        }],
        gravity: PULL,
        ..Liquid::default()
    }
}

/// Adds the open mill, its hood and its bar outside the frame, the bottle of
/// ethanol on the bench with the dose drawn from it, and the open vial as a
/// vessel in the rack under the spout, full of ethanol to [`LEVEL`] over the
/// powder, with both its straps, the shut one hung from its mouth, which
/// shuts the vial for the ethanol, its cap swung back as a body the balls
/// meet and the balls as bodies on the powder.
fn staged(scene: SceneBuilder<'_>, sample: Sample) -> SceneBuilder<'_> {
    let dosed = dosed::dosed(sample);
    let walls = Mechanics::default().restitution(BOUNCE);
    let scene = scene
        .instance_spec(vial_clamp::raised("hood", "mill-hood", [PLATE[0], BASE[1]], LIFTED.0))
        .instance("mill", "mill", BASE)
        .instance("plate", "mill-plate", PLATE);
    let mut scene = ethanol_dose::bench(scene, DRAWN)
        .instance_spec(
            vessel(ethanol_dose::stands(FOOT), walls.clone(), LEVEL).liquid(ethanol(sample)),
        )
        .instance_spec(
            InstanceSpec::new(
                "strap-shut",
                "vial-strap-shut",
                [FOOT[0] - LIP[0], FOOT[1] - LIP[1]],
            )
            .attach("vial", "mouth")
            .strokes_follow_size(),
        )
        .instance_spec(strap("strap-open", "vial-strap-open"))
        .instance_spec(
            InstanceSpec::new("cap", "vial-cap", ethanol_dose::stands(HINGE))
                .scale(SHARE)
                .strokes_follow_size()
                .pose(PartState { rotate: SWUNG, ..PartState::default() })
                .mechanics(walls),
        )
        .instance_spec(dosed.powder());
    for (id, lies, turn) in dosed.balls {
        scene = scene
            .instance_spec(ground::ball(
                id,
                ethanol_dose::stands(lies),
                turn,
                Mechanics::default().density(STEEL).restitution(BOUNCE),
            ))
            .step("release", &[id], 0.0, 0.0, Params::new());
    }
    scene
        .instance("mill-rack", "mill-rack", PLATE)
        .instance_spec(vial_clamp::raised("bar", "mill-bar", [PLATE[0], PLATE[1] - CLAMPS], RAISED))
        .instance("bench-rack", "pan-rack", SEAT)
        .instance_spec(
            InstanceSpec::new("check", "check", vial_grind::stands(CHECK.0)).scale(SHARE * CHECK.1),
        )
}

/// Adds the steps by which the camera draws back to the dispenser, the rack
/// slides the vial out from under the spout, the cap swings shut, and the
/// vial rises out of the rack, travels to above the mill, the camera with it,
/// and comes down into its seat, under which the plate gives.
fn carried(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let ((rises, clear), (above, sits)) = (LIFTING, ARRIVING);
    let moves = [
        (rises, clear, [0.0, PLATE[1] - SEAT[1] - LIFT], GLIDE),
        (clear, above, [PLATE[0] - SEAT[0] - ASIDE, 0.0], GLIDE),
        (above, sits, [0.0, LIFT], SWAY),
    ];
    let scene = scene
        .step(
            "camera",
            &["dispenser"],
            DRAWING_BACK.0,
            DRAWING_BACK.1,
            Params::new().with("zoom", 1.0).with("easing", GLIDE),
        )
        .step("camera", &["mill"], clear, above, Params::new().with("easing", GLIDE));
    let scene = slid(scene, &VIAL, ASIDE, SLIDING);
    let mut scene = swung(scene, -SWUNG, CAPPING, ["strap-open", "strap-shut"], SWAY);
    for (from, until, by, easing) in moves {
        for thing in VIAL {
            scene = scene.step(
                "tween",
                &[thing],
                from,
                until,
                Params::new().with("translate", by).with("easing", easing),
            );
        }
    }
    vial_clamp::seated(scene, &VIAL, sits)
}

/// Composes the scene of the ground sample ground wet in the ethanol. The
/// camera opens close on the open vial, which hangs in the rack under the
/// spout of the dispenser, full of ethanol over the powder, and draws back.
/// The rack slides the vial out from under the spout and its cap swings
/// shut. The vial rises and travels to the open mill, the camera with it,
/// and comes down into its seat. The bar comes down onto its cap, the hood
/// comes down onto the base and the camera closes in on the vial. The plate
/// shakes up and down with the rack, the bar, the vial and its cap. The
/// ethanol stays in the foot of the vial, takes the powder up and turns
/// cloudy, the balls sink to the foot, the plate comes back to where it
/// stood and the check confirms beside the vial.
///
/// The vial stands in the frame, since a vessel that bodies meet rides
/// nothing. Both racks are drawn over it.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `mill-hood`, `mill`, `mill-plate`, `mill-rack`, `mill-bar`,
/// `ethanol-bottle`, `ethanol-dispenser`, `pan-rack`, `vial-vessel`,
/// `vial-strap-shut`, `vial-strap-open`, `vial-cap`, `powder-grain`,
/// `steel-ball` and `check`.
/// The theme holds the role `bloom`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn wet_grind(
    registry: &Registry,
    theme: &Theme,
    sample: Sample,
) -> Result<Built<StandardScene>, BuildError> {
    let scene =
        SceneBuilder::new("wet-grind", FRAME, Duration::from_millis(11_020), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .light(super::daylight())
            .element_limit(ELEMENTS)
            .camera("vial", 1.0 / SHARE);
    let scene = vial_clamp::shut(carried(staged(scene, sample)), &VIAL, BARRING, SHUTTING).step(
        "camera",
        &["vial"],
        CLOSING.0,
        CLOSING.1,
        Params::new().with("zoom", 1.0 / SHARE).with("easing", GLIDE),
    );
    vial_grind::shaken(scene, &["plate", "mill-rack", "bar", "vial", "cap"], SHAKES)
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
