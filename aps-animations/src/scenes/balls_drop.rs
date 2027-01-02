//! The scene of three steel balls dropped into the grinding vial.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, SceneBuilder, StandardScene, state::PartState,
};

use super::{
    GLIDE, GRAVITY, Lab, SWAY,
    balance::{self, LOADED},
    cold::jolted,
    fitting,
    poses::{BALLS, Lies, short_way},
    vial::{self, SHARE, beside},
};

/// Degrees the open cap is swung back by.
pub(super) const SWUNG: f64 = 150.0;
/// Units the balls come down by, from above the frame to where they wait.
const ENTERS: f64 = 76.0;
/// Units the pan gives by as the cap snaps shut.
const SNAP: f64 = 2.0;
/// Where the check stands from the foot of the vial in the units of its
/// drawing, and its scale there.
const CHECK: ([f64; 2], f64) = ([94.0, -166.0], 0.75);

/// Where each of [`BALLS`] waits above the mouth, from the foot of the vial in
/// the units of its drawing, in the order they drop.
const WAITS: [[f64; 2]; 3] = [[-2.0, -156.0], [-2.0, -174.0], [-2.0, -192.0]];
/// Units a piece is tossed by, above the higher of where it lay and where it
/// comes to lie, as a ball lands.
const TOSS: f64 = 3.0;
/// Units and degrees under which a piece slides to where it comes to lie and
/// does not hop.
const STILL: f64 = 0.05;

/// Returns the ball `id` as it lies in the vial `vial`.
fn resting(id: &str, [across, down, turn]: Lies) -> InstanceSpec {
    fitting(id, "balls", [across, down])
        .inside("vial")
        .strokes_follow_size()
        .pose(PartState { rotate: turn, ..PartState::default() })
}

/// Seconds between which the camera closes in on the vial.
const CLOSING: (f64, f64) = (0.4, 1.3);
/// Seconds between which the balls come down to where they wait.
const ENTERING: (f64, f64) = (0.9, 1.4);
/// Seconds at which the balls drop.
const DROPS: [f64; 3] = [1.7, 2.6, 3.5];
/// Seconds a ball falls for, and a piece hops for.
const FALL: f64 = 0.34;
/// Seconds at which the cap starts to swing, the strap starts to bend and the
/// cap is shut.
const SHUTTING: [f64; 3] = [4.5, 4.7, 4.85];
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (5.2, 5.52);

/// Adds the rack on the pan, the vial that hangs in it, the balls where they
/// start above the frame and the pieces inside the vial, the strap as it lies
/// and as it bends, and the cap swung back.
fn loaded<'a>(scene: SceneBuilder<'a>, Lab { stage, poses }: Lab<'_>) -> SceneBuilder<'a> {
    let mut scene = vial::bare(scene);
    for (id, [across, down]) in BALLS.into_iter().zip(WAITS) {
        scene = scene.instance_spec(resting(id, [across, down - ENTERS, 0.0]));
    }
    for (piece, &lies) in stage.pieces().iter().zip(&poses.dropped.pieces) {
        scene = scene.instance_spec(piece.lying(lies));
    }
    scene
        .instance_spec(beside("strap-open", "strap", "foot").inside("rack").state("open"))
        .instance_spec(beside("strap-shut", "strap", "foot").inside("rack"))
        .instance_spec(
            beside("cap", "cap", "hinge")
                .inside("rack")
                .pose(PartState { rotate: SWUNG, ..PartState::default() }),
        )
}

/// Adds the balls and the pieces of the sample where they lie in the vial
/// `vial`, as the scene leaves them.
pub(super) fn settled<'a>(
    mut scene: SceneBuilder<'a>,
    Lab { stage, poses }: Lab<'_>,
) -> SceneBuilder<'a> {
    let (pieces, balls) = poses.dropped.settled();
    for (id, &lies) in BALLS.into_iter().zip(balls) {
        scene = scene.instance_spec(resting(id, lies));
    }
    for (piece, &lies) in stage.pieces().iter().zip(pieces) {
        scene = scene.instance_spec(piece.lying(lies));
    }
    scene
}

/// Adds the steps by which what lies in the vial goes from how it lay in `from`
/// to how it lies in `to` as a ball lands at the second `lands`. The pieces of
/// `names` hop, and the balls after the first `pieces` of them roll. Each turns
/// the short way round.
fn stirred<'a>(
    mut scene: SceneBuilder<'a>,
    (names, pieces): (&[&str], usize),
    [from, to]: [&[Lies]; 2],
    lands: f64,
) -> SceneBuilder<'a> {
    for (index, ((&name, from), to)) in names.iter().zip(from).zip(to).enumerate() {
        let [across, down, turn] = [0, 1, 2].map(|axis| to[axis] - from[axis]);
        let turn = short_way(turn);
        let farthest = across.abs().max(down.abs()).max(turn.abs());
        if farthest == 0.0 {
            continue;
        }
        scene = if index < pieces && farthest >= STILL {
            let hops = Params::new()
                .with("rise", TOSS - down.min(0.0))
                .with("to", [across, down])
                .with("turn", turn);
            scene.step("hop", &[name], lands, lands + FALL, hops)
        } else {
            let rolls = Params::new()
                .with("translate", [across, down])
                .with("rotate", turn)
                .with("easing", SWAY);
            scene.step("tween", &[name], lands, lands + FALL, rolls)
        };
    }
    scene
}

/// Adds the steps by which the balls come down to where they wait and drop in
/// one after the other. Under each the pan and the rack give, the balls that
/// still wait stay where they are, and what lies in the vial goes to how it
/// lies over one ball more.
fn dropped<'a>(mut scene: SceneBuilder<'a>, Lab { stage, poses }: Lab<'_>) -> SceneBuilder<'a> {
    let left = &poses.dropped;
    let pieces = left.pieces.len();
    let held: Vec<&str> = stage.pieces().iter().map(|piece| piece.id).chain(BALLS).collect();
    let mut before = left.pieces.as_slice();
    for (count, (after, drops)) in left.balls.iter().zip(DROPS).enumerate() {
        let (id, waits, lands) = (BALLS[count], WAITS[count], drops + FALL);
        let [across, down, turn] = after.last().copied().unwrap_or_default();
        scene = scene
            .step(
                "tween",
                &[id],
                ENTERING.0,
                ENTERING.1,
                Params::new().with("translate", [0.0, ENTERS]).with("easing", GLIDE),
            )
            .step(
                "tween",
                &[id],
                drops,
                lands,
                Params::new()
                    .with("translate", [across - waits[0], down - waits[1]])
                    .with("rotate", turn)
                    .with("easing", GRAVITY),
            );
        scene = balance::given(scene, &["pan", "rack"], lands, 1.0);
        let waiting = &BALLS[count + 1..];
        if !waiting.is_empty() {
            scene = balance::given(scene, waiting, lands, -1.0 / SHARE);
        }
        scene = stirred(scene, (&held, pieces), [before, after], lands);
        before = after;
    }
    scene
}

/// Composes the scene of three steel balls dropped into the grinding vial.
/// The camera closes in on the vial, which hangs in its rack on the pan with
/// the pieces of the dried `sample` in its foot, or the insect whole. The balls
/// come down to a row above the mouth and drop in one after the other. Under
/// each the pan gives and the pieces hop. The cap swings shut while its strap
/// bends, the pan gives as it snaps, and the check confirms.
///
/// The check stands in the scene at the share of its size that the camera
/// undoes.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn balls_drop(lab: Lab<'_>) -> Result<Built<StandardScene>, BuildError> {
    let stage = lab.stage;
    let [swings, bends, shut] = SHUTTING;
    let hangs = vial::hangs(stage, "balls-drop")?;
    let scene = stage
        .scene("balls-drop", Duration::from_millis(6020))
        .seam(Duration::ZERO, Duration::from_millis(200))
        .light(super::daylight());
    let scene = loaded(balance::level(scene, LOADED), lab)
        .instance_spec(
            InstanceSpec::scene("check", "check", vial::stands(hangs, CHECK.0))
                .scale(SHARE * CHECK.1),
        )
        .step(
            "camera",
            &["vial"],
            CLOSING.0,
            CLOSING.1,
            Params::new().with("zoom", 1.0 / SHARE).with("easing", GLIDE),
        );
    let scene = dropped(scene, lab)
        .step(
            "tween",
            &["cap"],
            swings,
            shut,
            Params::new().with("rotate", -SWUNG).with("easing", GRAVITY),
        )
        .step(
            "cross-fade",
            &["strap-open", "strap-shut"],
            bends,
            shut,
            Params::new().with("easing", "linear"),
        );
    jolted(scene, &["pan", "rack"], shut, [0.0, SNAP])
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
