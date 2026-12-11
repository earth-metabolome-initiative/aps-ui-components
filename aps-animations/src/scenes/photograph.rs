//! What the scenes of a photograph share, the viewfinder on the subject, the
//! glint, the card that falls beside it and the check.

use core::time::Duration;

use svgoat::{InstanceSpec, Params, Registry, SceneBuilder, Theme, state::PartState};

use super::FRAME;
use crate::habitat;

/// Second of the shot, which the life of the habitat is timed to.
const SHOT: f64 = habitat::SHOT;
/// Seconds from the start of a `shutter` step to its shot.
const SHUT: f64 = 0.32;
/// The card of the photograph, which holds its picture inside it.
pub(super) const CARD: &str = "photograph";
/// Size of a picture inside the card, against its subject.
const REDUCTION: f64 = 0.3 / 0.85;
/// The brackets of the viewfinder, clockwise from its top left corner.
const BRACKETS: [&str; 4] = ["bracket-0", "bracket-1", "bracket-2", "bracket-3"];
/// Where the card rests.
const REST: [f64; 2] = [192.7, 160.25];
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 104.0], 0.75);
/// Second at which the brackets set out.
const FRAMING: f64 = 0.5;
/// Second at which the glint is gone.
const FLASHED: f64 = 2.32;
/// Seconds at which the card appears and at which it rests.
const PRINTING: (f64, f64) = (2.4, 3.25);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (4.05, 4.37);
/// Seconds a photograph lasts whose subject keeps still once its check stands.
pub(super) const LENGTH: f64 = 4.87;

/// A viewfinder, by where it closes and by how it comes and goes.
pub(super) struct Viewfinder {
    /// Left, top, right and bottom of the viewfinder when it is closed.
    view: [f64; 4],
    /// The drawing of a bracket.
    bracket: &'static str,
    /// The drawing of the glint.
    glint: &'static str,
    /// Units from the top and from the right of the viewfinder in to the glint.
    inset: f64,
    /// The animation that brings the brackets and takes them away.
    motion: &'static str,
    /// Second at which the brackets are gone.
    gone: f64,
    /// Units the brackets open by before the shot.
    pinch: f64,
}

impl Viewfinder {
    /// The viewfinder around the box of the plant, whose brackets come from
    /// outside the frame.
    pub(super) const WIDE: Self = Self {
        view: [7.0, 16.75, 141.4, 164.5],
        bracket: "bracket",
        glint: "glint",
        inset: 23.0,
        motion: "frame",
        gone: 3.95,
        pinch: 2.0,
    };

    /// Returns the viewfinder on a detail, whose fine brackets appear around
    /// `view`, its left, top, right and bottom.
    pub(super) const fn fine(view: [f64; 4]) -> Self {
        Self {
            view,
            bracket: "fine-bracket",
            glint: "fine-glint",
            inset: 11.5,
            motion: "focus",
            gone: 3.6,
            pinch: 1.0,
        }
    }

    /// Returns where the glint stands.
    fn glint_at(&self) -> [f64; 2] {
        let [_, top, right, _] = self.view;
        [right - self.inset, top + self.inset]
    }
}

/// Returns the scene `name` of a photograph that lasts `length` seconds, with
/// its frame and its seam.
pub(super) fn opened<'a>(
    name: &str,
    length: f64,
    registry: &'a Registry,
    theme: &'a Theme,
) -> SceneBuilder<'a> {
    SceneBuilder::new(name, FRAME, Duration::from_secs_f64(length), registry, theme)
        .seam(Duration::ZERO, Duration::from_millis(200))
}

/// Adds the brackets of `viewfinder`, its glint and the card over what the
/// scene holds.
pub(super) fn marked<'a>(mut scene: SceneBuilder<'a>, viewfinder: &Viewfinder) -> SceneBuilder<'a> {
    let [left, top, right, bottom] = viewfinder.view;
    let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
    for (bracket, corner) in BRACKETS.into_iter().zip(corners) {
        scene = scene.instance(bracket, viewfinder.bracket, corner);
    }
    scene.instance("glint", viewfinder.glint, viewfinder.glint_at()).instance(CARD, "card", REST)
}

/// Returns `picture` inside the card, at `size` against its drawing.
pub(super) fn held(picture: InstanceSpec, size: f64) -> InstanceSpec {
    picture.inside(CARD).pose(PartState { scale_x: size, scale_y: size, ..PartState::default() })
}

/// Returns `picture` inside the card, at the size of a picture of the plant.
pub(super) fn pictured(picture: InstanceSpec) -> InstanceSpec {
    held(picture, REDUCTION)
}

/// Adds the check and the steps of the photograph. The brackets of
/// `viewfinder` close and shut, the glint pops at the shot, the card falls to
/// its place with every picture of `pictures` a still of its subject, and the
/// check confirms. The steps that move a subject stand before these.
pub(super) fn shot<'a>(
    scene: SceneBuilder<'a>,
    viewfinder: &Viewfinder,
    pictures: &[(&str, &str)],
) -> SceneBuilder<'a> {
    let (check, scale) = CHECK;
    let [first, second, third, fourth] = BRACKETS;
    let glint = viewfinder.glint_at();
    let mut scene = scene
        .instance_spec(InstanceSpec::new("check", "check", check).scale(scale))
        .step(viewfinder.motion, &BRACKETS, FRAMING, viewfinder.gone, Params::new())
        .step(
            "shutter",
            &["glint", first, second, third, fourth],
            SHOT - SHUT,
            FLASHED,
            Params::new().with("pinch", viewfinder.pinch),
        )
        .step(
            "print",
            &[CARD],
            PRINTING.0,
            PRINTING.1,
            Params::new().with("from", [glint[0] - REST[0], glint[1] - REST[1]]),
        );
    for &(picture, subject) in pictures {
        scene = scene.step("copy-pose", &[picture, subject], SHOT, PRINTING.0, Params::new());
    }
    scene.step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
}
