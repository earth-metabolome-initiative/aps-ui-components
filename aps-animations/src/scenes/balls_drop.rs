//! The scene of three steel balls dropped into the grinding vial.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{
    FRAME, GLIDE, GRAVITY,
    balance::{self, LOADED, PAN},
    cold::jolted,
};

/// Size of the vial against its drawing.
const SHARE: f64 = 0.62;
/// Where the foot of the vial stands in its drawing.
const FOOT: [f64; 2] = [120.0, 206.0];
/// Units above the pan that the foot of the vial hangs at in its rack.
const HANGS: f64 = 12.0;
/// Where the hinge of the cap stands in the drawing of the vial.
const HINGE: [f64; 2] = [162.0, 70.0];
/// Degrees the open cap is swung back by.
const SWUNG: f64 = 150.0;
/// Units the balls come down by, from above the frame to where they wait.
const ENTERS: f64 = 76.0;
/// Units the pan gives by as the cap snaps shut.
const SNAP: f64 = 2.0;
/// Where the check stands in the frame that shows the vial at the size of its
/// drawing, and its scale there.
const CHECK: ([f64; 2], f64) = ([214.0, 40.0], 0.75);

/// A steel ball, by two places of the drawing of the vial.
struct Ball {
    /// Its name in the scene.
    id: &'static str,
    /// Where it rests in the foot of the vial.
    rests: [f64; 2],
    /// Where it waits above the mouth.
    waits: [f64; 2],
}

/// The steel balls in the order they drop.
const BALLS: [Ball; 3] = [
    Ball { id: "ball-0", rests: [120.0, 188.0], waits: [118.0, 50.0] },
    Ball { id: "ball-1", rests: [113.5, 175.5], waits: [118.0, 32.0] },
    Ball { id: "ball-2", rests: [126.5, 174.5], waits: [118.0, 14.0] },
];

/// A piece of the dried sample, by how it hops over the balls.
struct Piece {
    /// Its name in the scene.
    id: &'static str,
    /// Its drawing.
    drawing: &'static str,
    /// Units it is tossed above the higher of where it lay and where it comes
    /// to lie.
    hop: f64,
    /// Where it lies in the drawing of the vial over no ball, over one, over
    /// two and over three.
    lies: [[f64; 2]; 4],
}

/// The pieces of the dried sample.
const PIECES: [Piece; 3] = [
    Piece {
        id: "piece-0",
        drawing: "sample-piece-0",
        hop: 5.0,
        lies: [[120.0, 180.0], [121.0, 170.0], [120.0, 162.0], [118.0, 161.0]],
    },
    Piece {
        id: "piece-1",
        drawing: "sample-piece-1",
        hop: 8.0,
        lies: [[112.0, 168.0], [106.0, 166.0], [105.0, 158.0], [106.0, 157.0]],
    },
    Piece {
        id: "piece-2",
        drawing: "sample-piece-2",
        hop: 6.0,
        lies: [[124.0, 158.0], [124.0, 157.0], [124.0, 149.0], [124.0, 148.0]],
    },
];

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

/// Returns where a place of the drawing of the vial lies among what the vial
/// holds.
const fn held(place: [f64; 2]) -> [f64; 2] {
    [place[0] - FOOT[0], place[1] - FOOT[1]]
}

/// Returns where a place of the drawing of the vial lies in the rack that
/// hangs the vial.
const fn racked(place: [f64; 2]) -> [f64; 2] {
    let [across, down] = held(place);
    [SHARE * across, SHARE * down - HANGS]
}

/// Returns the drawing `drawing` of the vial as `id`, hung in the rack with
/// `place` of the drawing of the vial where the rack holds it.
fn hung(id: &str, drawing: &str, place: [f64; 2]) -> InstanceSpec {
    InstanceSpec::new(id, drawing, racked(place)).inside("rack").scale(SHARE)
}

/// Adds the rack on the pan, the vial that hangs in it, the balls where they
/// start above the frame and the pieces inside the vial, the strap as it lies
/// and as it bends, and the cap swung back.
fn loaded(mut scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    scene = scene.instance("rack", "pan-rack", [PAN[0], PAN[1] + LOADED]).instance_spec(hung(
        "vial",
        "vial-body",
        FOOT,
    ));
    for Ball { id, rests, waits } in BALLS {
        scene = scene.instance_spec(
            InstanceSpec::new(id, "steel-ball", held(rests)).inside("vial").pose(PartState {
                translate_x: waits[0] - rests[0],
                translate_y: waits[1] - rests[1] - ENTERS,
                ..PartState::default()
            }),
        );
    }
    for Piece { id, drawing, lies: [home, ..], .. } in PIECES {
        scene = scene.instance_spec(
            InstanceSpec::new(id, drawing, held(home)).inside("vial").role("sample"),
        );
    }
    scene
        .instance_spec(hung("strap-open", "vial-strap-open", FOOT))
        .instance_spec(hung("strap-shut", "vial-strap-shut", FOOT))
        .instance_spec(
            hung("cap", "vial-cap", HINGE)
                .pose(PartState { rotate: SWUNG, ..PartState::default() }),
        )
}

/// Adds the steps by which the balls come down to where they wait and drop in
/// one after the other. Under each the pan and the rack give, the balls that
/// still wait stay where they are and the pieces hop to where they lie over
/// one ball more.
fn dropped(mut scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    for (count, (Ball { id, rests, waits }, drops)) in BALLS.into_iter().zip(DROPS).enumerate() {
        let lands = drops + FALL;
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
                    .with("translate", [rests[0] - waits[0], rests[1] - waits[1]])
                    .with("easing", GRAVITY),
            );
        scene = balance::given(scene, &["pan", "rack"], lands, 1.0);
        let waiting: Vec<&str> = BALLS.iter().skip(count + 1).map(|ball| ball.id).collect();
        if !waiting.is_empty() {
            scene = balance::given(scene, &waiting, lands, -1.0 / SHARE);
        }
        for Piece { id, hop, lies, .. } in PIECES {
            let Some((lay, lies)) = lies.iter().zip(lies.iter().skip(1)).nth(count) else {
                continue;
            };
            let to = [lies[0] - lay[0], lies[1] - lay[1]];
            scene = scene.step(
                "hop",
                &[id],
                lands,
                lands + FALL,
                Params::new().with("rise", hop - to[1].min(0.0)).with("to", to),
            );
        }
    }
    scene
}

/// Composes the scene of three steel balls dropped into the grinding vial.
/// The camera closes in on the vial, which hangs in its rack on the pan with
/// the pieces of the dried sample in its foot. The balls come down to a row
/// above the mouth and drop in one after the other. Under each the pan gives
/// and the pieces hop. The cap swings shut while its strap bends, the pan
/// gives as it snaps, and the check confirms.
///
/// The check stands in the scene at the share of its size that the camera
/// undoes.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `balance-pan`, `balance`,
/// `balance-level`, `balance-wave`, `pan-rack`, `vial-body`, `steel-ball`,
/// `sample-piece-0`, `sample-piece-1`, `sample-piece-2`, `vial-strap-open`,
/// `vial-strap-shut`, `vial-cap` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn balls_drop(registry: &Registry, theme: &Theme) -> Result<Built<StandardScene>, BuildError> {
    let [swings, bends, shut] = SHUTTING;
    let [across, down] = racked(CHECK.0);
    let scene =
        SceneBuilder::new("balls-drop", FRAME, Duration::from_millis(6200), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200));
    let scene = loaded(balance::level(scene, LOADED))
        .instance_spec(
            InstanceSpec::new("check", "check", [PAN[0] + across, PAN[1] + LOADED + down])
                .scale(SHARE * CHECK.1),
        )
        .step(
            "camera",
            &["vial"],
            CLOSING.0,
            CLOSING.1,
            Params::new().with("zoom", 1.0 / SHARE).with("easing", GLIDE),
        );
    let scene = dropped(scene)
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
