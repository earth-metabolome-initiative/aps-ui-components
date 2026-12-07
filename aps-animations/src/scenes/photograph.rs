//! What the scenes of a photograph share, the viewfinder around the box of the
//! plant, the glint, the card that falls beside it and the check.

use core::time::Duration;

use svgoat::{InstanceSpec, Params, Registry, SceneBuilder, Theme, state::PartState};

use super::FRAME;
use crate::{habitat, motions};

/// Second of the shot, which the life of the habitat is timed to.
const SHOT: f64 = habitat::SHOT;
/// The card of the photograph, which holds its picture inside it.
const CARD: &str = "photograph";
/// Size of a picture inside the card, against its subject.
const REDUCTION: f64 = 0.3 / 0.85;
/// Left, top, right and bottom of the viewfinder.
const VIEW: [f64; 4] = [7.0, 16.75, 141.4, 164.5];
/// The brackets of the viewfinder, clockwise from its top left corner.
const BRACKETS: [&str; 4] = ["bracket-0", "bracket-1", "bracket-2", "bracket-3"];
/// Units from the top and from the right of the viewfinder in to the glint.
const GLINT_INSET: f64 = 23.0;
/// Where the glint stands.
const GLINT: [f64; 2] = [VIEW[2] - GLINT_INSET, VIEW[1] + GLINT_INSET];
/// Where the card rests.
const REST: [f64; 2] = [192.7, 160.25];
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 104.0], 0.75);
/// Seconds at which the brackets set out and at which they are gone.
const FRAMING: (f64, f64) = (0.5, 3.95);
/// Second at which the glint is gone.
const FLASHED: f64 = 2.32;
/// Seconds at which the card appears and at which it rests.
const PRINTING: (f64, f64) = (2.4, 3.25);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (4.05, 4.37);

/// Returns the scene `name` of a photograph, with its frame, its length and
/// its seam.
pub(super) fn opened<'a>(name: &str, registry: &'a Registry, theme: &'a Theme) -> SceneBuilder<'a> {
    SceneBuilder::new(name, FRAME, Duration::from_secs_f64(habitat::LENGTH), registry, theme)
        .seam(Duration::ZERO, Duration::from_millis(200))
}

/// Adds the brackets of the viewfinder, the glint and the card over what the
/// scene holds.
pub(super) fn marked(mut scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [left, top, right, bottom] = VIEW;
    let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
    for (bracket, corner) in BRACKETS.into_iter().zip(corners) {
        scene = scene.instance(bracket, "bracket", corner);
    }
    scene.instance("glint", "glint", GLINT).instance(CARD, "card", REST)
}

/// Returns `picture` inside the card, at the size of a picture.
pub(super) fn pictured(picture: InstanceSpec) -> InstanceSpec {
    picture.inside(CARD).pose(PartState {
        scale_x: REDUCTION,
        scale_y: REDUCTION,
        ..PartState::default()
    })
}

/// Adds the check and the steps of the photograph. The brackets close and
/// shut, the glint pops at the shot, the card falls to its place with every
/// picture of `pictures` a still of its subject, and the check confirms. The
/// steps that move a subject stand before these.
pub(super) fn shot<'a>(scene: SceneBuilder<'a>, pictures: &[(&str, &str)]) -> SceneBuilder<'a> {
    let (check, scale) = CHECK;
    let [first, second, third, fourth] = BRACKETS;
    let mut scene = scene
        .instance_spec(InstanceSpec::new("check", "check", check).scale(scale))
        .step("frame", &BRACKETS, FRAMING.0, FRAMING.1, Params::new())
        .step(
            "shutter",
            &["glint", first, second, third, fourth],
            SHOT - motions::SHUT,
            FLASHED,
            Params::new(),
        )
        .step(
            "print",
            &[CARD],
            PRINTING.0,
            PRINTING.1,
            Params::new().with("from", [GLINT[0] - REST[0], GLINT[1] - REST[1]]),
        );
    for &(picture, subject) in pictures {
        scene = scene.step("still", &[picture, subject], SHOT, PRINTING.0, Params::new());
    }
    scene.step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
}
