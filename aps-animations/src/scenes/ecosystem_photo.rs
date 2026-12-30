//! The scene of the ecosystem photo.

use svgoat::{BuildError, Built, InstanceSpec, Params, Placeholder, StandardScene};

use super::{
    Stage,
    photograph::{self, Shot},
};
use crate::habitat;

/// The drawings of the layers of the habitat, back to front.
const LAYERS: [&str; 3] = ["habitat-back", "habitat-plant", "habitat-front"];
/// The layers of the habitat inside the photograph, back to front.
const PICTURE: [&str; 3] = ["picture-back", "picture-plant", "picture-front"];
/// Where the middle of the habitat stands.
const HABITAT: [f64; 2] = [74.2, 90.625];

/// The shot of the habitat.
const SHOT: Shot = Shot::whole((0.78, -40.0));

/// Returns a layer of the habitat named `id`, the leaf of its plant in the
/// role of the sample.
fn layer(id: &str, drawing: &str, at: [f64; 2]) -> InstanceSpec {
    if drawing == "habitat-plant" {
        InstanceSpec::placeholder(id, Placeholder::new("source").view("habitat"), at)
            .part_role("leaf", "sample")
    } else {
        InstanceSpec::scene(id, drawing, at)
    }
}

/// Composes the scene of the ecosystem photo, seen through the camera. The
/// habitat lives, the brackets of the viewfinder close at the edges of the
/// frame and shut, and a glint pops at the shot. The habitat draws back and a
/// photograph that holds it as it is at the shot falls beside it. The brackets
/// leave and the check confirms.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn ecosystem_photo(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    let mut scene = photograph::opened("ecosystem-photo", habitat::LENGTH, stage);
    for drawing in LAYERS {
        scene = scene.instance_spec(layer(drawing, drawing, HABITAT).strokes_follow_size());
    }
    scene = photograph::marked(photograph::filmed(scene, &SHOT, false));
    for (picture, drawing) in PICTURE.into_iter().zip(LAYERS) {
        scene = scene.instance_spec(photograph::pictured(layer(picture, drawing, [0.0, 0.0])));
    }
    let pictures: [_; 3] = core::array::from_fn(|index| (PICTURE[index], LAYERS[index]));
    let scene = scene.step("habitat-life", &LAYERS, 0.0, habitat::LENGTH, Params::new());
    photograph::shot(scene, &pictures).build()
}
