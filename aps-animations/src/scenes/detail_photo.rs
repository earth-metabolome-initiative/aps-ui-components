//! The scenes of the detail photos, each of a feature of the plant seen close.

use svgoat::{BuildError, Built, InstanceSpec, Registry, StandardScene, Theme};

use super::{
    photograph::{self, Viewfinder},
    plant,
};

/// Left, top, right and bottom of the viewfinder on the flower head.
const FLOWER: [f64; 4] = [41.15, 19.75, 86.85, 65.45];

/// Composes the scene of the detail photo of a flower. The plant sways with
/// its flower head, the fine brackets of a viewfinder appear around the flower
/// head and shut, a glint pops at the shot, and a photograph of the flower
/// falls to its place. The brackets shrink away, the check confirms and the
/// plant sways again.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `plant`, `flower-head`,
/// `fine-bracket`, `fine-glint`, `card`, `detail-flower` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn detail_photo_flower(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    let viewfinder = Viewfinder::fine(FLOWER);
    let scene = photograph::opened("detail-photo-flower", registry, theme)
        .instance_spec(plant::standing("plant", plant::PLANT))
        .instance("feature", "flower-head", plant::PLANT);
    let scene = photograph::marked(scene, &viewfinder).instance_spec(
        InstanceSpec::new("picture", "detail-flower", [0.0, 0.0]).inside(photograph::CARD),
    );
    photograph::shot(plant::swayed(scene, &["feature"]), &viewfinder, &[]).build()
}
