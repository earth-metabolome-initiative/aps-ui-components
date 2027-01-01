//! What is ground of the sample as the grind leaves it in the vial, the balls
//! on the powder and every grain of the powder.

use svgoat::{GrainState, Grains, Heap, InstanceSpec, Mechanics, Redraw, state::PartState};

use super::{
    fitting,
    poses::{GRAIN, Ground},
    sample::POWDER,
    stage,
    vial::SHARE,
};

/// Returns a grain of the powder of the sample.
pub(super) fn grain() -> Redraw {
    stage::schematic(&["sample"], GRAIN, "A grain of powder shows nothing of the sample.")
}

impl Ground {
    /// Returns the powder `powder` of `sample` at rest in the foot of the vial
    /// `vial`, a mass of grains that give way under what meets them.
    pub(super) fn powder(&self) -> InstanceSpec {
        let grains: Vec<GrainState> = self
            .heap
            .iter()
            .map(|&[across, down, size]| {
                GrainState { at: [across, down], size, resting: true, ..GrainState::default() }
            })
            .collect();
        let count = u32::try_from(grains.len()).unwrap_or(u32::MAX);
        InstanceSpec::redraw("powder", grain(), [0.0, 0.0])
            .grains(Grains::new(count))
            .heap(Heap { grains })
            .inside("vial")
            .role(POWDER)
            .mechanics(Mechanics::default())
    }
}

/// Returns the ball `id` as a body with its middle at `stands` in the frame,
/// turned by `turn` degrees, with the mechanics `thrown`.
pub(super) fn ball(id: &str, stands: [f64; 2], turn: f64, thrown: Mechanics) -> InstanceSpec {
    fitting(id, "balls", stands)
        .scale(SHARE)
        .strokes_follow_size()
        .pose(PartState { rotate: turn, ..PartState::default() })
        .mechanics(thrown)
}
