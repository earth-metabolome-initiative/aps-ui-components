//! The scene of the label photo, of the name plate of the plant seen close.

use svgoat::{BuildError, Built, InstanceSpec, StandardScene};

use super::{
    Stage,
    photograph::{self, Shot},
    plant::{self, PLANT},
};

/// The shot of the name plate, whose bottom lies below where the mound of the
/// plant hides the post.
const SHOT: Shot = Shot::detail([19.0, 111.0, 53.0, 156.215_902], 190.0, (0.9, -42.0));
/// Size of the name plate inside the card, against its drawing.
const SIZE: f64 = 1.1625;
/// Units from the foot of the name plate up to its middle.
const MIDDLE: f64 = 18.0;

/// Composes the scene of the label photo, seen through the camera. The plant
/// sways by its name plate, the camera closes in on the plate, the brackets of
/// the viewfinder shut, and a glint pops at the shot. The plate draws back and
/// a photograph of it falls beside it. The brackets leave and the check
/// confirms.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn label_photo(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    let scene = photograph::opened("label-photo", photograph::LENGTH, stage)
        .instance_spec(plant::labelling())
        .instance_spec(plant::growing("plant", PLANT));
    let picture = InstanceSpec::redraw("picture", plant::name_plate(), [0.0, SIZE * MIDDLE]);
    let scene = photograph::marked(photograph::filmed(scene, &SHOT, true))
        .instance_spec(photograph::held(picture, SIZE));
    photograph::shot(plant::swayed(scene), &[]).build()
}
