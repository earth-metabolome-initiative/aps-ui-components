//! The scene of the label photo, of the name plate of the plant seen close.

use svgoat::{BuildError, Built, InstanceSpec, StandardScene};

use super::{
    Stage,
    photograph::{self, Viewfinder},
    plant::{self, PLANT, PLATE},
};

/// Left, top, right and bottom of the viewfinder on the name plate, its bottom
/// below where the mound of the plant hides the post.
const VIEW: [f64; 4] = [19.0, 111.0, 53.0, 156.215_902];
/// Size of the name plate inside the card, against its drawing.
const SIZE: f64 = 1.1625;
/// Units from the foot of the name plate up to its middle.
const MIDDLE: f64 = 18.0;

/// Composes the scene of the label photo. The plant sways by its name plate,
/// the fine brackets of a viewfinder appear around the plate and shut, a glint
/// pops at the shot, and a photograph of the plate falls to its place. The
/// brackets shrink away and the check confirms.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn label_photo(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    let viewfinder = Viewfinder::fine(VIEW);
    let scene = photograph::opened("label-photo", photograph::LENGTH, stage)
        .redraw("plate", plant::name_plate(), PLATE)
        .instance_spec(plant::growing("plant", PLANT));
    let picture = InstanceSpec::redraw("picture", plant::name_plate(), [0.0, SIZE * MIDDLE]);
    let scene =
        photograph::marked(scene, &viewfinder).instance_spec(photograph::held(picture, SIZE));
    photograph::shot(plant::swayed(scene), &viewfinder, &[]).build()
}
