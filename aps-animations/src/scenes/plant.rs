//! The plant the photographs are taken of, and the wind it sways in.

use svgoat::{Hinge, InstanceSpec, Mechanics, Params, Redraw, SceneBuilder};

use super::stage;

/// Where the foot of the plant stands.
pub(super) const PLANT: [f64; 2] = [64.0, 151.4];
/// The foot of the plant in its drawing.
pub(super) const FOOT: [f64; 2] = [120.0, 204.0];
/// Size of the plant against its drawing.
pub(super) const SCALE: f64 = 0.85;
/// Where the foot of the name plate stands, behind the plant.
pub(super) const PLATE: [f64; 2] = [36.0, 154.0];
/// Seconds the breath of wind lasts that the plant sways in as a scene opens.
const BREATH: f64 = 1.1;
/// Push of the wind on each square unit of the plant.
const WIND: f64 = 650.0;
/// Share of the damping that would stop a swing of the plant without
/// overshoot.
const DAMPING: f64 = 0.12;
/// Swings a second of the left leaf on its base.
const LEAF_RING: f64 = 3.0;

/// Returns a plant named `id` whose foot stands at `at`, its leaf in the role
/// of the sample.
pub(super) fn standing(id: &str, at: [f64; 2]) -> InstanceSpec {
    InstanceSpec::placeholder(id, "source", at).scale(SCALE).part_role("leaf", "sample")
}

/// Returns the plate with the name of the plant.
pub(super) fn name_plate() -> Redraw {
    stage::schematic(&["source"], "name-plate", "The lines on the plate stand for any name.")
}

/// Returns the plate with the name of the plant where it stands behind the
/// plant of the scene.
pub(super) fn labelling() -> InstanceSpec {
    InstanceSpec::redraw("plate", name_plate(), PLATE).strokes_follow_size()
}

/// Returns how a plant answers the wind and what it bears. Its stem and right
/// stalk bend and its left leaf swings on its base.
pub(super) fn mechanics() -> Mechanics {
    Mechanics::default().damping(DAMPING).hinge("left", Hinge::new(LEAF_RING))
}

/// Returns a plant as [`standing`] that answers as [`mechanics`] states, whose
/// lines grow with it as the camera nears.
pub(super) fn growing(id: &str, at: [f64; 2]) -> InstanceSpec {
    standing(id, at).strokes_follow_size().mechanics(mechanics())
}

/// Returns `thing`, which stands on the foot of the
/// instance `plant` at the size of its own drawing and moves with the named
/// point `bearer` of the plant, which lies at `point` of the drawing of the
/// plant.
pub(super) fn borne(thing: InstanceSpec, bearer: &str, point: [f64; 2]) -> InstanceSpec {
    let from_bearer = core::array::from_fn(|axis| FOOT[axis] - point[axis]);
    InstanceSpec { at: from_bearer.into(), ..thing }.scale(1.0 / SCALE).attach("plant", bearer)
}

/// Adds the breath of wind the instance `plant` sways in as the scene opens.
pub(super) fn swayed(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    scene.step("wind", &["plant"], 0.0, BREATH, Params::new().with("strength", WIND))
}
