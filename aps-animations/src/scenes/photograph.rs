//! What the scenes of a photograph share, the camera whose frame is the frame
//! of the scene, its viewfinder, the glint, the card that falls beside the
//! subject and the check.

use core::time::Duration;

use svgoat::{InstanceSpec, Params, SceneBuilder, state::PartState};

use super::{FRAME, GLIDE, Stage};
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
pub(super) const BRACKETS: [&str; 4] = ["bracket-0", "bracket-1", "bracket-2", "bracket-3"];
/// Where the card rests.
pub(super) const REST: [f64; 2] = [192.7, 160.25];
/// Where the check stands, and its scale.
pub(super) const CHECK: ([f64; 2], f64) = ([214.0, 104.0], 0.75);
/// Second at which the glint is gone.
const FLASHED: f64 = 2.32;
/// Seconds at which the card appears and at which it rests.
const PRINTING: (f64, f64) = (2.4, 3.25);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (4.05, 4.37);
/// Seconds a photograph lasts whose subject keeps still once its check stands.
pub(super) const LENGTH: f64 = 4.87;

/// Units from the edges of the frame in to the corners of the viewfinder.
const INSET: f64 = 14.0;
/// Seconds between which the brackets come from outside the frame and leave it.
const FRAMED: (f64, f64) = (0.5, 3.95);
/// Units the brackets open by before the shot.
const PINCH: f64 = 2.0;
/// Where the glint stands, and its scale.
const GLINT: ([f64; 2], f64) = ([200.0, 40.0], 1.1);
/// The box of the plant with its margin, which the camera films whole.
const WHOLE: Shot = Shot { view: [7.0, 16.75, 141.4, 164.5], fill: 212.0, rest: (1.0, 0.0) };
/// Seconds between which the camera closes in on a detail.
const NEARING: (f64, f64) = (0.25, 1.15);
/// Seconds between which the camera draws back and leaves the subject beside
/// the card.
const CLEARING: (f64, f64) = (2.45, 3.25);

/// What the camera films for a photograph, and where it leaves it on the
/// frame once the card falls.
pub(super) struct Shot {
    /// Left, top, right and bottom of what the camera films, in units of the
    /// scene.
    view: [f64; 4],
    /// Units of the frame the longer side of `view` fills.
    fill: f64,
    /// The size the subject keeps beside the card, against its size at the
    /// shot, and the units it moves across the frame by.
    rest: (f64, f64),
}

impl Shot {
    /// Returns the shot of the box of the whole plant, which leaves its
    /// subject at `rest`.
    pub(super) const fn whole(rest: (f64, f64)) -> Self {
        Self { rest, ..WHOLE }
    }

    /// Returns the shot of the detail inside `view`, which fills `fill` units
    /// of the frame and leaves its subject at `rest`.
    pub(super) const fn detail(view: [f64; 4], fill: f64, rest: (f64, f64)) -> Self {
        Self { view, fill, rest }
    }

    /// Returns the zoom of the camera at the shot.
    fn zoom(&self) -> f64 {
        let [left, top, right, bottom] = self.view;
        self.fill / (right - left).max(bottom - top)
    }

    /// Returns the middle of what the camera films.
    fn middle(&self) -> [f64; 2] {
        let [left, top, right, bottom] = self.view;
        [f64::midpoint(left, right), f64::midpoint(top, bottom)]
    }

    /// Returns the zoom of the camera once the card has fallen, and the point
    /// it looks at.
    fn beside(&self) -> (f64, [f64; 2]) {
        let (size, across) = self.rest;
        let zoom = self.zoom() * size;
        let [x, y] = self.middle();
        (zoom, [x - across / zoom, y])
    }
}

/// Adds the empty drawing `id` the camera looks at, its middle at `point`.
pub(super) fn sighted<'a>(scene: SceneBuilder<'a>, id: &str, [x, y]: [f64; 2]) -> SceneBuilder<'a> {
    scene.scene(id, "frame", [x - FRAME.width / 2.0, y - FRAME.height / 2.0])
}

/// Adds the camera of `shot` to `scene`. It opens on the shot, or on the whole
/// plant and closes in on the shot when `nears`, and draws back once the
/// picture is taken.
pub(super) fn filmed<'a>(
    mut scene: SceneBuilder<'a>,
    shot: &Shot,
    nears: bool,
) -> SceneBuilder<'a> {
    let moved = |zoom: f64| Params::new().with("zoom", zoom).with("easing", GLIDE);
    let (rested, beside) = shot.beside();
    scene = sighted(sighted(scene, "view", shot.middle()), "beside", beside);
    scene = if nears {
        sighted(scene, "whole", WHOLE.middle()).camera("whole", WHOLE.zoom()).step(
            "camera",
            &["view"],
            NEARING.0,
            NEARING.1,
            moved(shot.zoom()),
        )
    } else {
        scene.camera("view", shot.zoom())
    };
    scene.step("camera", &["beside"], CLEARING.0, CLEARING.1, moved(rested))
}

/// Returns the scene `name` of a photograph that lasts `length` seconds, with
/// its frame and its seam.
pub(super) fn opened<'a>(name: &str, length: f64, stage: Stage<'a>) -> SceneBuilder<'a> {
    stage
        .scene(name, Duration::from_secs_f64(length))
        .seam(Duration::ZERO, Duration::from_millis(200))
}

/// Adds the brackets of the viewfinder, which keep their places on the frame.
pub(super) fn bracketed(mut scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let far = FRAME.width - INSET;
    let corners = [[INSET, INSET], [far, INSET], [far, far], [INSET, far]];
    for (bracket, corner) in BRACKETS.into_iter().zip(corners) {
        scene =
            scene.instance_spec(InstanceSpec::scene(bracket, "outlined-bracket", corner).fixed());
    }
    scene
}

/// Adds the brackets of the viewfinder, the glint and the card, which keep
/// their places on the frame, over what the scene holds.
pub(super) fn marked(mut scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    scene = bracketed(scene);
    let (glint, size) = GLINT;
    scene
        .instance_spec(InstanceSpec::scene("glint", "glint", glint).scale(size).fixed())
        .instance_spec(InstanceSpec::scene(CARD, "card", REST).fixed())
}

/// Returns `picture` inside the card, at `size` against its drawing.
pub(super) fn held(picture: InstanceSpec, size: f64) -> InstanceSpec {
    picture.inside(CARD).pose(PartState { scale_x: size, scale_y: size, ..PartState::default() })
}

/// Returns `picture` inside the card, at the size of a picture of the plant.
pub(super) fn pictured(picture: InstanceSpec) -> InstanceSpec {
    held(picture, REDUCTION)
}

/// Adds the check and the steps of the photograph. The brackets close and shut,
/// the glint pops at the shot, the card falls to its place with every picture
/// of `pictures` a still of its subject, and the check confirms. The steps that
/// move a subject stand before these.
pub(super) fn shot<'a>(scene: SceneBuilder<'a>, pictures: &[(&str, &str)]) -> SceneBuilder<'a> {
    let (check, scale) = CHECK;
    let [first, second, third, fourth] = BRACKETS;
    let (glint, _) = GLINT;
    let mut scene = scene
        .instance_spec(InstanceSpec::scene("check", "check", check).scale(scale).fixed())
        .step("frame", &BRACKETS, FRAMED.0, FRAMED.1, Params::new())
        .step(
            "shutter",
            &["glint", first, second, third, fourth],
            SHOT - SHUT,
            FLASHED,
            Params::new().with("pinch", PINCH),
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
