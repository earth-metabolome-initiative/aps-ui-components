//! The scene of the sample photo.

use svgoat::{BuildError, Built, InstanceSpec, Params, Registry, StandardScene, Theme};

use super::photograph;

/// Where the foot of the plant stands.
const PLANT: [f64; 2] = [64.0, 151.4];
/// Size of the plant against its drawing.
const SCALE: f64 = 0.85;
/// Where the plant stands inside the card, which puts the middle of what it
/// paints on the middle of the card.
const PICTURED: [f64; 2] = [-11.025, 61.6];
/// The breaths of wind the plant sways in, before the brackets close and after
/// the check, each the seconds it lasts between and the degrees it leans by.
const BREATHS: [(f64, f64, f64); 2] = [(0.0, 1.1, 1.2), (4.4, 5.0, -1.0)];

/// Returns a plant named `id`, its leaf in the role of the sample.
fn plant(id: &str, at: [f64; 2]) -> InstanceSpec {
    InstanceSpec::new(id, "plant", at).scale(SCALE).part_role("leaf", "sample")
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
    let scene =
        photograph::opened("sample-photo", registry, theme).instance_spec(plant("plant", PLANT));
    let mut scene =
        photograph::marked(scene).instance_spec(photograph::pictured(plant("picture", PICTURED)));
    for (start, end, lean) in BREATHS {
        scene = scene.step(
            "sway",
            &["plant"],
            start,
            end,
            Params::new().with("part", "top").with("lean", lean),
        );
    }
    photograph::shot(scene, &[("picture", "plant")]).build()
}
