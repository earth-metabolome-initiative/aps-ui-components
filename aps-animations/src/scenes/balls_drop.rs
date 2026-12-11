//! The scene of three steel balls dropped into the grinding vial.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{
    FRAME, GLIDE, GRAVITY,
    balance::{self, LOADED},
    cold::jolted,
    vial::{self, FOOT, HINGE, PIECES, Piece, SHARE, held, hung},
};

/// Degrees the open cap is swung back by.
pub(super) const SWUNG: f64 = 150.0;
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

/// The steel balls in the order they drop. They rest where the bodies of the
/// grind do, which their outlines keep apart.
const BALLS: [Ball; 3] = [
    Ball { id: "ball-0", rests: [119.96, 184.69], waits: [118.0, 50.0] },
    Ball { id: "ball-1", rests: [114.85, 168.88], waits: [118.0, 32.0] },
    Ball { id: "ball-2", rests: [128.27, 158.7], waits: [118.0, 14.0] },
];

impl Ball {
    /// Returns the ball where it rests in the foot of the vial `vial`.
    fn resting(&self) -> InstanceSpec {
        InstanceSpec::new(self.id, "steel-ball", held(self.rests))
            .inside("vial")
            .strokes_follow_size()
    }
}

/// Where a piece lies in the drawing of the vial, and the degrees it is
/// turned by about the corner its outline starts from.
pub(super) type Lies = ([f64; 2], f64);

/// How the pieces of the dried sample hop over the balls, in the order of
/// [`PIECES`]. Each gives the units a piece is tossed above the higher of
/// where it lay and where it comes to lie, and how it lies over one ball, over
/// two and over three, where a body of its outline rests on the balls.
const HOPS: [(f64, [Lies; 3]); 3] = [
    (4.0, [([116.41, 161.88], -23.1), ([125.79, 149.55], 1.9), ([115.74, 145.18], 54.0)]),
    (3.0, [([101.32, 145.05], 18.7), ([100.24, 142.51], 17.7), ([98.34, 128.44], 20.4)]),
    (2.0, [([122.59, 146.88], -8.1), ([126.41, 134.12], 5.3), ([120.11, 137.57], -13.6)]),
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

/// Adds the rack on the pan, the vial that hangs in it, the balls where they
/// start above the frame and the pieces inside the vial, the strap as it lies
/// and as it bends, and the cap swung back.
fn loaded(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let mut scene = vial::hanging(scene, "vial-body");
    for ball in &BALLS {
        scene = scene.instance_spec(ball.resting().pose(PartState {
            translate_x: ball.waits[0] - ball.rests[0],
            translate_y: ball.waits[1] - ball.rests[1] - ENTERS,
            ..PartState::default()
        }));
    }
    for piece in &PIECES {
        scene = scene.instance_spec(piece.lying());
    }
    scene
        .instance_spec(hung("strap-open", "vial-strap-open", FOOT))
        .instance_spec(hung("strap-shut", "vial-strap-shut", FOOT))
        .instance_spec(
            hung("cap", "vial-cap", HINGE)
                .pose(PartState { rotate: SWUNG, ..PartState::default() }),
        )
}

/// Returns the balls by their names, each with where it rests in the foot of
/// the vial, in the drawing of the vial.
pub(super) fn rested() -> impl Iterator<Item = (&'static str, [f64; 2])> {
    BALLS.iter().map(|ball| (ball.id, ball.rests))
}

/// Returns the pieces, each with how it lies over the three balls.
pub(super) fn laid() -> impl Iterator<Item = (&'static Piece, Lies)> {
    PIECES.iter().zip(HOPS).map(|(piece, (_, [.., lies]))| (piece, lies))
}

/// Adds the balls where they rest in the foot of the vial `vial` and the
/// pieces where they lie over them, as the scene leaves them.
pub(super) fn settled(mut scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    for ball in &BALLS {
        scene = scene.instance_spec(ball.resting());
    }
    for (piece, (lies, turn)) in laid() {
        scene = scene.instance_spec(
            piece.placed(lies).pose(PartState { rotate: turn, ..PartState::default() }),
        );
    }
    scene
}

/// Adds the steps by which the balls come down to where they wait and drop in
/// one after the other. Under each the pan and the rack give, the balls that
/// still wait stay where they are and the pieces hop and turn to how they lie
/// over one ball more.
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
        for (piece, (hop, over)) in PIECES.iter().zip(HOPS) {
            let home: Lies = (piece.home, 0.0);
            let Some(((lay, turned), (lies, turn))) =
                core::iter::once(&home).chain(&over).zip(&over).nth(count)
            else {
                continue;
            };
            let to = [lies[0] - lay[0], lies[1] - lay[1]];
            scene = scene.step(
                "hop",
                &[piece.id],
                lands,
                lands + FALL,
                Params::new()
                    .with("rise", hop - to[1].min(0.0))
                    .with("to", to)
                    .with("turn", turn - turned),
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
    let scene =
        SceneBuilder::new("balls-drop", FRAME, Duration::from_millis(6200), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .light(super::daylight());
    let scene = loaded(balance::level(scene, LOADED))
        .instance_spec(
            InstanceSpec::new("check", "check", vial::stands(CHECK.0)).scale(SHARE * CHECK.1),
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
