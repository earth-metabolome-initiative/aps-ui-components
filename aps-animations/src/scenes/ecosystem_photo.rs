//! The scene of the ecosystem photo.

use svgoat::{BuildError, Built, InstanceSpec, Params, Registry, StandardScene, Theme};

use super::photograph::{self, Viewfinder};
use crate::habitat;

/// The drawings of the layers of the habitat, back to front.
const LAYERS: [&str; 3] = ["habitat-back", "habitat-plant", "habitat-front"];
/// The layers of the habitat inside the photograph, back to front.
const PICTURE: [&str; 3] = ["picture-back", "picture-plant", "picture-front"];
/// Where the middle of the habitat stands.
const HABITAT: [f64; 2] = [74.2, 90.625];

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
    let mut scene = photograph::opened("ecosystem-photo", habitat::LENGTH, registry, theme);
    for drawing in LAYERS {
        scene = scene.instance_spec(layer(drawing, drawing, HABITAT));
    }
    scene = photograph::marked(scene, &Viewfinder::WIDE);
    for (picture, drawing) in PICTURE.into_iter().zip(LAYERS) {
        scene = scene.instance_spec(photograph::pictured(layer(picture, drawing, [0.0, 0.0])));
    }
    let pictures: [_; 3] = core::array::from_fn(|index| (PICTURE[index], LAYERS[index]));
    let scene = scene.step("habitat-life", &LAYERS, 0.0, habitat::LENGTH, Params::new());
    photograph::shot(scene, &Viewfinder::WIDE, &pictures).build()
}
