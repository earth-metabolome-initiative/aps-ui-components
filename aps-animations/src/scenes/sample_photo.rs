//! The scenes of the sample photo, of the plant alone and of the plant with
//! its name plate.

use svgoat::{BuildError, Built, InstanceSpec, StandardScene};

use super::{
    Stage,
    photograph::{self, Shot},
    plant::{self, FOOT, PLANT, PLATE, SCALE},
};

/// The middle of what the plant paints in its drawing, which the card holds
/// on its own middle.
const PAINTED: [f64; 2] = [132.0, 132.5];
/// Size of the picture against the drawing of the plant.
const PICTURE: f64 = 0.3;
/// Where the plant stands inside the card, which puts the middle of what it
/// paints on the middle of the card.
const PICTURED: [f64; 2] = [-11.025, 61.6];

/// The shot of the plant.
const SHOT: Shot = Shot::whole((0.8, -38.0));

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
    stage: Stage<'_>,
) -> Result<Built<StandardScene>, BuildError> {
    let mut scene = photograph::opened(name, photograph::LENGTH, stage);
    if labelled {
        scene = scene.instance_spec(plant::labelling());
    }
    scene = scene.instance_spec(plant::growing("plant", PLANT));
    scene = photograph::marked(photograph::filmed(scene, &SHOT, false));
    if labelled {
        let plate = InstanceSpec::redraw("picture-plate", plant::name_plate(), in_picture(PLATE));
        scene = scene.instance_spec(photograph::pictured(plate));
    }
    scene = scene.instance_spec(photograph::pictured(plant::standing("picture", PICTURED)));
    photograph::shot(plant::swayed(scene), &[("picture", "plant")]).build()
}

/// Composes the scene of the sample photo, seen through the camera. The plant
/// sways, the brackets of the viewfinder close at the edges of the frame and
/// shut, and a glint pops at the shot. The plant draws back and a photograph of
/// it falls beside it. The brackets leave and the check confirms.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn sample_photo(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    composed("sample-photo", false, stage)
}

/// Composes the scene of the photo of a labelled sample, which plays as
/// [`sample_photo`] with the name plate of the plant behind it, in the scene
/// and in the photograph.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn labelled_sample_photo(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    composed("labelled-sample-photo", true, stage)
}
