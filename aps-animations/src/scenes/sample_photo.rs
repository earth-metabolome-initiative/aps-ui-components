//! The scenes of the sample photo, of the plant alone and of the plant with
//! its name plate.

use svgoat::{BuildError, Built, InstanceSpec, Registry, StandardScene, Theme};

use super::{
    photograph::{self, Viewfinder},
    plant::{self, PLANT, SCALE},
};

/// The foot of the plant in its drawing.
const FOOT: [f64; 2] = [120.0, 204.0];
/// The middle of what the plant paints in its drawing, which the card holds
/// on its own middle.
const PAINTED: [f64; 2] = [132.0, 132.5];
/// Size of the picture against the drawing of the plant.
const PICTURE: f64 = 0.3;
/// Where the plant stands inside the card, which puts the middle of what it
/// paints on the middle of the card.
const PICTURED: [f64; 2] = [-11.025, 61.6];
/// Where the foot of the name plate stands, behind the plant.
const PLATE: [f64; 2] = [36.0, 154.0];

/// Returns where a point of the scene falls inside the card.
fn in_picture(point: [f64; 2]) -> [f64; 2] {
    core::array::from_fn(|axis| {
        PICTURE * ((point[axis] - PLANT[axis]) / SCALE + FOOT[axis] - PAINTED[axis])
    })
}

/// Composes the scene `name` of a photograph of the plant, its name plate
/// behind it and behind its picture when the plant is `labelled`.
fn composed(
    name: &str,
    labelled: bool,
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    let mut scene = photograph::opened(name, registry, theme);
    if labelled {
        scene = scene.instance("plate", "name-plate", PLATE);
    }
    scene =
        photograph::marked(scene.instance_spec(plant::standing("plant", PLANT)), &Viewfinder::WIDE);
    if labelled {
        let plate = InstanceSpec::new("picture-plate", "name-plate", in_picture(PLATE));
        scene = scene.instance_spec(photograph::pictured(plate));
    }
    scene = scene.instance_spec(photograph::pictured(plant::standing("picture", PICTURED)));
    photograph::shot(plant::swayed(scene, &[]), &Viewfinder::WIDE, &[("picture", "plant")]).build()
}

/// Composes the scene of the sample photo. The plant sways, the brackets of a
/// viewfinder close on it and shut, a glint pops at the shot, and a photograph
/// of the plant falls to its place. The brackets leave, the check confirms and
/// the plant sways again.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `plant`, `bracket`, `glint`, `card`
/// and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn sample_photo(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    composed("sample-photo", false, registry, theme)
}

/// Composes the scene of the photo of a labelled sample, which plays as
/// [`sample_photo`] with the name plate of the plant behind it, in the scene
/// and in the photograph.
///
/// The registry holds what [`sample_photo`] asks for and the drawing
/// `name-plate`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn labelled_sample_photo(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    composed("labelled-sample-photo", true, registry, theme)
}
