//! The scene of the ecosystem photo.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::FRAME;
use crate::{habitat, motions};

/// The drawings of the layers of the habitat, back to front.
const LAYERS: [&str; 3] = ["habitat-back", "habitat-plant", "habitat-front"];
/// The layers of the habitat inside the photograph, back to front.
const PICTURE: [&str; 3] = ["picture-back", "picture-plant", "picture-front"];
/// Where the middle of the habitat stands.
const HABITAT: [f64; 2] = [74.2, 90.625];
/// Left, top, right and bottom of the viewfinder around the habitat.
const VIEW: [f64; 4] = [7.0, 16.75, 141.4, 164.5];
/// The brackets of the viewfinder, clockwise from its top left corner.
const BRACKETS: [&str; 4] = ["bracket-0", "bracket-1", "bracket-2", "bracket-3"];
/// Units from the top and from the right of the viewfinder in to the glint.
const GLINT_INSET: f64 = 23.0;
/// Where the photograph rests.
const PHOTOGRAPH: [f64; 2] = [192.7, 160.25];
/// Size of the habitat inside the photograph.
const REDUCTION: f64 = 0.3 / 0.85;
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 104.0], 0.75);
/// Seconds at which the brackets set out and at which they are gone.
const FRAMING: (f64, f64) = (0.5, 3.95);
/// Second at which the glint is gone.
const FLASHED: f64 = 2.32;
/// Seconds at which the photograph appears and at which it rests.
const PRINTING: (f64, f64) = (2.4, 3.25);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (4.05, 4.37);

/// Returns a layer of the habitat named `id`, the leaf of its plant in the
/// role of the sample.
fn layer(id: &str, drawing: &str, at: [f64; 2]) -> InstanceSpec {
    let layer = InstanceSpec::new(id, drawing, at);
    if drawing == "habitat-plant" { layer.part_role("leaf", "sample") } else { layer }
}

/// Composes the scene of the ecosystem photo. The habitat lives, the brackets
/// of a viewfinder close on it and shut, a glint pops at the shot, and a
/// photograph that holds the habitat as it is at the shot falls to its place.
/// The brackets leave and the check confirms.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `habitat-back`, `habitat-plant`,
/// `habitat-front`, `bracket`, `glint`, `card` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn ecosystem_photo(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    let [left, top, right, bottom] = VIEW;
    let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
    let glint = [right - GLINT_INSET, top + GLINT_INSET];
    let reduced = PartState { scale_x: REDUCTION, scale_y: REDUCTION, ..PartState::default() };
    let (check, scale) = CHECK;
    let length = Duration::from_secs_f64(habitat::LENGTH);
    let mut scene = SceneBuilder::new("ecosystem-photo", FRAME, length, registry, theme)
        .seam(Duration::ZERO, Duration::from_millis(200));
    for drawing in LAYERS {
        scene = scene.instance_spec(layer(drawing, drawing, HABITAT));
    }
    for (bracket, corner) in BRACKETS.into_iter().zip(corners) {
        scene = scene.instance(bracket, "bracket", corner);
    }
    scene = scene.instance("glint", "glint", glint).instance("photograph", "card", PHOTOGRAPH);
    for (picture, drawing) in PICTURE.into_iter().zip(LAYERS) {
        scene = scene
            .instance_spec(layer(picture, drawing, [0.0, 0.0]).inside("photograph").pose(reduced));
    }
    scene = scene
        .instance_spec(InstanceSpec::new("check", "check", check).scale(scale))
        .step("habitat-life", &LAYERS, 0.0, habitat::LENGTH, Params::new())
        .step("frame", &BRACKETS, FRAMING.0, FRAMING.1, Params::new())
        .step(
            "shutter",
            &["glint", "bracket-0", "bracket-1", "bracket-2", "bracket-3"],
            habitat::SHOT - motions::SHUT,
            FLASHED,
            Params::new(),
        )
        .step(
            "print",
            &["photograph"],
            PRINTING.0,
            PRINTING.1,
            Params::new().with("from", [glint[0] - PHOTOGRAPH[0], glint[1] - PHOTOGRAPH[1]]),
        );
    for (picture, subject) in PICTURE.into_iter().zip(LAYERS) {
        scene = scene.step("still", &[picture, subject], habitat::SHOT, PRINTING.0, Params::new());
    }
    scene.step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new()).build()
}
