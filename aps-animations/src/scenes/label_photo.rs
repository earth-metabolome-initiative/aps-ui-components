//! The scene of the label photo, of the name plate of the plant seen close.

use svgoat::{BuildError, Built, InstanceSpec, Registry, StandardScene, Theme};

use super::{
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
/// brackets shrink away, the check confirms and the plant sways again.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `plant`, `name-plate`, `fine-bracket`,
/// `fine-glint`, `card` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn label_photo(registry: &Registry, theme: &Theme) -> Result<Built<StandardScene>, BuildError> {
    let viewfinder = Viewfinder::fine(VIEW);
    let scene = photograph::opened("label-photo", registry, theme)
        .instance("plate", "name-plate", PLATE)
        .instance_spec(plant::standing("plant", PLANT));
    let picture = InstanceSpec::new("picture", "name-plate", [0.0, SIZE * MIDDLE]);
    let scene =
        photograph::marked(scene, &viewfinder).instance_spec(photograph::held(picture, SIZE));
    photograph::shot(plant::swayed(scene, &[]), &viewfinder, &[]).build()
}
