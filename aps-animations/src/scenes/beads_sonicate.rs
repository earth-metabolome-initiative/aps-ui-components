//! The scene of the steel beads cleaned in the ultrasonic bath.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{ARRIVE, FRAME, GRAVITY, vial::SHARE};

/// Where the middle of the floor of the basin of the bath stands.
const BATH: [f64; 2] = [120.0, 164.0];
/// Depth of the basin in its drawing, and units above its floor at which the
/// surface of the detergent lies.
const BASIN: (f64, f64) = (60.0, 40.0);
/// Paint of the detergent.
const DETERGENT: &str = "bloom";
/// Where each bead lies on the floor of the basin, from the middle of it.
const LYING: [[f64; 2]; 3] = [[-24.0, -8.4], [-12.5, -8.4], [18.0, -8.4]];
/// Where the check stands in the frame, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 40.0], 0.75);

/// Seconds between which the bath runs.
const RUN: (f64, f64) = (0.3, 3.3);
/// Seconds after the run starts and before it ends between which the scene
/// holds on the running bath, its shimmer told.
const DWELL: (f64, f64) = (1.0, 0.2);
/// Seconds between two swaps of the ripples of the shimmer.
const SWAP: f64 = 0.12;
/// Units a bead swings by while the bath runs, about a tenth of its width,
/// and seconds between two of its swings.
const TREMBLE: (f64, f64) = (0.8, 0.07);
/// Where each droplet leaves the surface, from the middle of the surface, the
/// units it is thrown up by, and the second of its first throw from the
/// start of the run.
const DROPLETS: [(f64, f64, f64); 6] = [
    (-60.0, 7.0, 0.3),
    (-44.0, 9.0, 0.75),
    (-28.0, 6.0, 0.5),
    (30.0, 8.0, 0.95),
    (46.0, 10.0, 0.4),
    (62.0, 7.0, 0.85),
];
/// Seconds a droplet takes to rise or to fall, seconds it takes to show or
/// to go, and seconds between two of its throws.
const THROW: (f64, f64, f64) = (0.16, 0.06, 0.9);
/// Where each bubble leaves the beads, from the middle of the floor of the
/// basin, and the second of its first rise from the start of the run.
const BUBBLES: [([f64; 2], f64); 6] = [
    ([-28.0, -15.0], 0.2),
    ([-20.0, -16.0], 0.55),
    ([-14.0, -13.0], 0.35),
    ([-6.0, -15.0], 0.8),
    ([14.0, -14.0], 0.45),
    ([22.0, -16.0], 0.7),
];
/// Units a bubble rises by, seconds it takes, seconds it takes to show or to
/// go, and seconds between two bubbles from the same place.
const RISE: (f64, f64, f64, f64) = (18.0, 0.9, 0.15, 1.0);
/// Seconds from the end of the run between which the check pops.
const CONFIRMING: (f64, f64) = (0.5, 0.82);

/// Returns the seconds within the run at which something that first happens
/// `first` seconds into it, takes `lasts` seconds and comes back every
/// `every` seconds happens, each over before the run ends.
fn repeats(first: f64, lasts: f64, every: f64) -> Vec<f64> {
    core::iter::successors(Some(RUN.0 + first), |start| Some(start + every))
        .take_while(|start| start + lasts <= RUN.1)
        .collect()
}

/// Returns the name of each bubble, where it leaves the beads and the second
/// it starts to rise at.
fn bubbles() -> Vec<(String, [f64; 2], f64)> {
    let (_, takes, _, every) = RISE;
    BUBBLES
        .into_iter()
        .enumerate()
        .flat_map(|(index, (place, first))| {
            repeats(first, takes, every)
                .into_iter()
                .enumerate()
                .map(move |(count, start)| (format!("bubble-{index}-{count}"), place, start))
        })
        .collect()
}

/// Adds the bath filled with detergent up to its surface, the beads lying on
/// the floor of its basin, its two shimmers, its droplets and its bubbles,
/// hidden, and the check.
fn bench(mut scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let (deep, surface) = BASIN;
    let hidden = PartState { opacity: 0.0, ..PartState::default() };
    scene = scene.instance_spec(
        InstanceSpec::new("sonicator", "sonicator", BATH)
            .slot("liquid", DETERGENT)
            .part("liquid", PartState { scale_y: surface / deep, ..PartState::default() }),
    );
    for (index, lies) in LYING.into_iter().enumerate() {
        scene = scene.instance_spec(
            InstanceSpec::new(format!("ball-{index}"), "steel-ball", lies)
                .inside("sonicator")
                .scale(SHARE)
                .strokes_follow_size(),
        );
    }
    for shimmer in ["shimmer-rising", "shimmer-falling"] {
        scene = scene.instance_spec(
            InstanceSpec::new(shimmer, shimmer, [0.0, -surface])
                .attach("sonicator", "origin")
                .slot("liquid", DETERGENT)
                .pose(hidden),
        );
    }
    for (index, (across, _, _)) in DROPLETS.into_iter().enumerate() {
        scene = scene.instance_spec(
            InstanceSpec::new(format!("droplet-{index}"), "droplet", [across, -surface])
                .attach("sonicator", "origin")
                .slot("liquid", DETERGENT)
                .pose(hidden),
        );
    }
    for (name, place, _) in bubbles() {
        scene = scene.instance_spec(
            InstanceSpec::new(name, "rising-bubble", place)
                .attach("sonicator", "origin")
                .pose(hidden),
        );
    }
    scene.instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1))
}

/// Adds the step by which the surface of the detergent shimmers while the
/// bath runs, its two ripples giving way to each other, and the hold on the
/// running bath once the shimmer is told.
fn shimmered(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let (after, before) = DWELL;
    scene
        .step(
            "shimmer",
            &["shimmer-rising", "shimmer-falling"],
            RUN.0,
            RUN.1,
            Params::new().with("swap", SWAP),
        )
        .step("hold", &[], RUN.0 + after, RUN.1 - before, Params::new())
}

/// Adds the steps by which each droplet is thrown up from the surface and
/// falls back into it, again and again while the bath runs. They go with the
/// shimmer and tell nothing of their own.
fn sprayed(mut scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let (flies, shows, every) = THROW;
    for (index, (_, height, first)) in DROPLETS.into_iter().enumerate() {
        let droplet = format!("droplet-{index}");
        let thing = [droplet.as_str()];
        for start in repeats(first, 2.0 * flies, every) {
            let (top, back) = (start + flies, start + 2.0 * flies);
            scene = scene
                .aesthetic_step("fade", &thing, start, start + shows, Params::new())
                .aesthetic_step(
                    "tween",
                    &thing,
                    start,
                    top,
                    Params::new().with("translate", [0.0, -height]).with("easing", ARRIVE),
                )
                .aesthetic_step(
                    "tween",
                    &thing,
                    top,
                    back,
                    Params::new().with("translate", [0.0, height]).with("easing", GRAVITY),
                )
                .aesthetic_step("fade", &thing, back - shows, back, Params::new().with("to", 0.0));
        }
    }
    scene
}

/// Adds the steps by which each bubble rises from the beads through the
/// detergent and goes before it reaches the surface. They go with the
/// shimmer and tell nothing of their own.
fn bubbled(mut scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let (rises, takes, shows, _) = RISE;
    for (name, _, start) in bubbles() {
        let thing = [name.as_str()];
        let end = start + takes;
        scene = scene
            .aesthetic_step("fade", &thing, start, start + shows, Params::new())
            .aesthetic_step(
                "tween",
                &thing,
                start,
                end,
                Params::new().with("translate", [0.0, -rises]).with("easing", "linear"),
            )
            .aesthetic_step("fade", &thing, end - shows, end, Params::new().with("to", 0.0));
    }
    scene
}

/// Adds the step by which the beads tremble on the floor of the basin while
/// the bath runs. They go with the shimmer and tell nothing of their own.
fn trembled(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let (reach, beat) = TREMBLE;
    let names: Vec<String> = (0..LYING.len()).map(|index| format!("ball-{index}")).collect();
    let beads: Vec<&str> = names.iter().map(String::as_str).collect();
    scene.aesthetic_step(
        "tremble",
        &beads,
        RUN.0,
        RUN.1,
        Params::new().with("reach", reach).with("beat", beat),
    )
}

/// Composes the scene of the steel beads cleaned in the ultrasonic bath. The
/// beads lie on the floor of its open basin, filled with detergent. The bath
/// runs, its surface shimmering with fine fast ripples, droplets thrown up
/// from it, the beads trembling and bubbles rising from them through the
/// detergent. It stops, its surface still and the beads where they lay, and
/// the check confirms.
///
/// The registry holds the standard animations of `svgoat`, `shimmer` and
/// `tremble` of [`crate::motions`] and the drawings `sonicator`,
/// `shimmer-rising`, `shimmer-falling`, `droplet`, `rising-bubble`,
/// `steel-ball` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn beads_sonicate(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    let scene =
        SceneBuilder::new("beads-sonicate", FRAME, Duration::from_millis(4400), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .light(super::daylight());
    let (pops, popped) = CONFIRMING;
    trembled(bubbled(sprayed(shimmered(bench(scene)))))
        .step("pop", &["check"], RUN.1 + pops, RUN.1 + popped, Params::new())
        .build()
}
