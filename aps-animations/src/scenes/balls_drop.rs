//! The scene of three steel balls dropped into the grinding vial.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{
    FRAME, GLIDE, GRAVITY, Sample,
    balance::{self, LOADED},
    cold::jolted,
    vial::{self, FOOT, HINGE, Piece, SHARE, held, hung},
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
    /// Where it waits above the mouth.
    waits: [f64; 2],
}

/// The steel balls in the order they drop.
const BALLS: [Ball; 3] = [
    Ball { id: "ball-0", waits: [118.0, 50.0] },
    Ball { id: "ball-1", waits: [118.0, 32.0] },
    Ball { id: "ball-2", waits: [118.0, 14.0] },
];

/// Returns where each of [`BALLS`] rests in the vial with `sample`, in the
/// drawing of the vial. They rest where the bodies of the grind do, which
/// their outlines keep apart.
const fn rests(sample: Sample) -> [[f64; 2]; 3] {
    match sample {
        Sample::Filter => [[120.0, 189.35], [115.78, 176.12], [126.89, 167.76]],
        Sample::Insect => [[105.49, 144.27], [132.01, 151.87], [118.24, 149.76]],
    }
}

impl Ball {
    /// Returns the ball where it rests at `rests` in the vial `vial`.
    fn resting(&self, rests: [f64; 2]) -> InstanceSpec {
        InstanceSpec::new(self.id, "steel-ball", held(rests)).inside("vial").strokes_follow_size()
    }
}

/// Where a piece lies in the drawing of the vial, and the degrees it is
/// turned by about the corner its outline starts from.
pub(super) type Lies = ([f64; 2], f64);

/// How a piece hops as the balls land, the units it is tossed by and how it
/// lies once each ball has landed.
type Hop = (f64, [Lies; 3]);

/// How the pieces of the filter hop over the balls, in the order of
/// [`vial::PIECES`]. Each gives the units a piece is tossed above the higher of
/// where it lay and where it comes to lie, and how it lies over one ball, over
/// two and over three, where a body of its outline rests on the balls.
const HOPS: [Hop; 3] = [
    (4.0, [([110.11, 169.86], -38.6), ([123.55, 156.51], 1.9), ([115.09, 151.68], 42.4)]),
    (3.0, [([103.15, 151.58], 17.7), ([100.81, 144.29], 17.7), ([98.48, 137.35], 8.7)]),
    (2.0, [([123.33, 145.97], -5.4), ([124.28, 141.53], 0.6), ([122.46, 146.79], -3.0)]),
];

/// How the insect hops under the balls, which land on it.
const JOLTS: Hop =
    (2.0, [(vial::INSECT.home, 0.0), ([120.72, 171.25], 7.22), ([120.72, 171.25], 7.22)]);

/// Returns how each of [`vial::pieces`] of `sample` hops.
const fn hops(sample: Sample) -> &'static [Hop] {
    match sample {
        Sample::Filter => &HOPS,
        Sample::Insect => &[JOLTS],
    }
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
fn loaded(scene: SceneBuilder<'_>, sample: Sample) -> SceneBuilder<'_> {
    let mut scene = vial::hanging(scene, "vial-body");
    for (ball, rests) in BALLS.iter().zip(rests(sample)) {
        scene = scene.instance_spec(ball.resting(rests).pose(PartState {
            translate_x: ball.waits[0] - rests[0],
            translate_y: ball.waits[1] - rests[1] - ENTERS,
            ..PartState::default()
        }));
    }
    for piece in vial::pieces(sample) {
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

/// Returns the balls by their names, each with where it rests in the vial with
/// `sample`, in the drawing of the vial.
pub(super) fn rested(sample: Sample) -> impl Iterator<Item = (&'static str, [f64; 2])> {
    BALLS.iter().map(|ball| ball.id).zip(rests(sample))
}

/// Returns the pieces of `sample`, each with how it lies among the three balls.
pub(super) fn laid(sample: Sample) -> impl Iterator<Item = (&'static Piece, Lies)> {
    vial::pieces(sample).iter().zip(hops(sample)).map(|(piece, &(_, [.., lies]))| (piece, lies))
}

/// Adds the balls where they rest in the vial `vial` and the pieces of `sample`
/// where they lie among them, as the scene leaves them.
pub(super) fn settled(mut scene: SceneBuilder<'_>, sample: Sample) -> SceneBuilder<'_> {
    for (ball, rests) in BALLS.iter().zip(rests(sample)) {
        scene = scene.instance_spec(ball.resting(rests));
    }
    for (piece, (lies, turn)) in laid(sample) {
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
fn dropped(mut scene: SceneBuilder<'_>, sample: Sample) -> SceneBuilder<'_> {
    let settling = BALLS.into_iter().zip(rests(sample)).zip(DROPS);
    for (count, ((Ball { id, waits }, rests), drops)) in settling.enumerate() {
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
        for (piece, (hop, over)) in vial::pieces(sample).iter().zip(hops(sample)) {
            let home: Lies = (piece.home, 0.0);
            let Some(((lay, turned), (lies, turn))) =
                core::iter::once(&home).chain(over).zip(over).nth(count)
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
/// the pieces of the dried `sample` in its foot, or the insect whole. The balls
/// come down to a row above the mouth and drop in one after the other. Under
/// each the pan gives and the pieces hop. The cap swings shut while its strap
/// bends, the pan gives as it snaps, and the check confirms.
///
/// The check stands in the scene at the share of its size that the camera
/// undoes.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `balance-pan`, `balance`,
/// `balance-level`, `balance-wave`, `pan-rack`, `vial-body`, `steel-ball`,
/// `sample-piece-0`, `sample-piece-1`, `sample-piece-2`, `dried-insect`,
/// `vial-strap-open`, `vial-strap-shut`, `vial-cap` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn balls_drop(
    registry: &Registry,
    theme: &Theme,
    sample: Sample,
) -> Result<Built<StandardScene>, BuildError> {
    let [swings, bends, shut] = SHUTTING;
    let scene =
        SceneBuilder::new("balls-drop", FRAME, Duration::from_millis(6020), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .light(super::daylight());
    let scene = loaded(balance::level(scene, LOADED), sample)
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
    let scene = dropped(scene, sample)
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
