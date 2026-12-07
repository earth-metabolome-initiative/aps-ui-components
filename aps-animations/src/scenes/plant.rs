//! The plant the photographs are taken of, and the wind it sways in.

use svgoat::{InstanceSpec, Params, SceneBuilder};

/// Where the foot of the plant stands.
pub(super) const PLANT: [f64; 2] = [64.0, 151.4];
/// Size of the plant against its drawing.
pub(super) const SCALE: f64 = 0.85;
/// Where the foot of the name plate stands, behind the plant.
pub(super) const PLATE: [f64; 2] = [36.0, 154.0];
/// The breaths of wind the plant sways in, before the brackets close and after
/// the check, each the seconds it lasts between and the degrees it leans by.
const BREATHS: [(f64, f64, f64); 2] = [(0.0, 1.1, 1.2), (4.4, 5.0, -1.0)];

/// Returns a plant named `id` whose foot stands at `at`, its leaf in the role
/// of the sample.
pub(super) fn standing(id: &str, at: [f64; 2]) -> InstanceSpec {
    InstanceSpec::new(id, "plant", at).scale(SCALE).part_role("leaf", "sample")
}

/// Adds the steps that sway the top of the instance `plant` in the wind, and
/// with it the whole of each thing of `borne`, which the top of the plant
/// bears.
pub(super) fn swayed<'a>(mut scene: SceneBuilder<'a>, borne: &[&str]) -> SceneBuilder<'a> {
    for (start, end, lean) in BREATHS {
        scene = scene.step(
            "sway",
            &["plant"],
            start,
            end,
            Params::new().with("part", "top").with("lean", lean),
        );
        for &thing in borne {
            scene = scene.step("sway", &[thing], start, end, Params::new().with("lean", lean));
        }
    }
    scene
}
