//! What the scenes of the transport box share, the box with its code plate,
//! the tube that lies in it, the lid and the dry ice.

use core::time::Duration;

use svgoat::{
    GrainState, Grains, Heap, InstanceSpec, Mechanics, Placeholder, SceneBuilder, state::PartState,
};

use super::{Sample, Stage, loaded_tube, stage};

/// Where the mouth of the box stands, and the scale of the box.
const BOX: ([f64; 2], f64) = ([102.3, 121.6], 1.2);
/// Where the code plate stands on the face of the box.
const PLATE: [f64; 2] = [42.3, 140.8];
/// Where the middle of the tube lies on the dry ice.
pub(super) const TUBE: [f64; 2] = [120.0, 162.4];
/// Units under where it lies on the dry ice that the tube lies at on the
/// floor of a box with none.
pub(super) const FLOOR: f64 = 33.5;
/// Units from where the tube stands upright above the box down to where it
/// lies on the dry ice.
pub(super) const FALL: f64 = 105.76;
/// Units above where it stands that the tube is at, and degrees it leans back
/// by, between standing and tipping over.
pub(super) const LEAN: (f64, f64) = (5.0, -6.0);
/// Degrees the tube is turned by where it lies.
pub(super) const LYING: f64 = 90.0;
/// Degrees the tube rocks by where it lies.
pub(super) const ROCK: f64 = 6.0;
/// Offset from its seat at which the lid stands outside the frame, and the
/// degrees it is turned by there.
pub(super) const LID_AWAY: ([f64; 2], f64) = ([170.0, -170.0], -12.0);
/// Offset from its seat at which the lid hovers.
pub(super) const LID_OVER: [f64; 2] = [14.4, -36.0];
/// Units the box gives by under what lands on it or pulls at it.
pub(super) const DIP: f64 = 2.0;
/// Number of grains of dry ice, one for each row of [`HEAP`].
const GRAINS: u32 = 100;
/// Where each grain of dry ice lies at rest, across and down from the middle
/// of the floor of the box in the units of its drawing, and its size as a
/// share of the drawing of a grain.
#[expect(clippy::approx_constant, reason = "A grain lies 3.14 units over the floor.")]
const HEAP: [[f64; 3]; 100] = [
    [2.23, -3.32, 1.115],
    [-4.39, -3.03, 1.02],
    [9.34, -3.06, 1.027],
    [-11.67, -2.63, 0.884],
    [15.88, -2.91, 0.979],
    [-18.56, -2.87, 0.966],
    [23.02, -3.19, 1.072],
    [-25.26, -2.88, 0.967],
    [29.29, -3.08, 1.036],
    [-31.74, -3.14, 1.055],
    [38.79, -2.56, 0.86],
    [-37.68, -2.81, 0.945],
    [45.47, -3.04, 1.024],
    [-46.46, -3.21, 1.081],
    [-1.56, -8.25, 0.975],
    [6.2, -8.23, 1.009],
    [-8.59, -7.17, 0.96],
    [12.85, -7.97, 1.001],
    [-14.78, -6.82, 0.87],
    [19.02, -8.15, 1.071],
    [-21.9, -7.35, 0.913],
    [26.34, -7.88, 0.858],
    [-28.04, -8.31, 1.084],
    [34.59, -6.7, 1.123],
    [-35.33, -8.27, 1.05],
    [41.35, -7.6, 1.04],
    [-41.61, -7.42, 1.079],
    [51.57, -3.25, 1.027],
    [-52.65, -4.09, 1.019],
    [2.25, -12.99, 1.07],
    [-5.78, -12.54, 1.048],
    [9.76, -13.41, 1.102],
    [-12.24, -12.19, 1.125],
    [15.71, -13.0, 0.902],
    [-18.59, -12.02, 1.011],
    [23.32, -12.3, 0.941],
    [-25.05, -14.16, 1.124],
    [30.53, -11.86, 1.084],
    [-31.8, -13.7, 1.125],
    [37.48, -12.63, 1.092],
    [-39.05, -12.78, 0.914],
    [47.13, -8.43, 0.871],
    [-46.15, -11.93, 1.072],
    [52.82, -9.36, 1.068],
    [-52.59, -10.53, 1.144],
    [-2.11, -17.92, 1.141],
    [5.64, -18.38, 1.069],
    [-9.02, -17.69, 0.995],
    [13.6, -17.78, 0.855],
    [-14.61, -17.68, 0.883],
    [19.84, -17.16, 1.069],
    [-20.09, -17.89, 0.96],
    [26.82, -17.42, 1.143],
    [-29.14, -19.72, 1.085],
    [33.4, -17.6, 1.071],
    [-36.53, -17.81, 0.979],
    [42.7, -16.2, 1.034],
    [-42.75, -16.77, 0.913],
    [48.28, -13.87, 0.997],
    [-50.32, -16.58, 1.026],
    [1.63, -23.32, 1.069],
    [-6.09, -22.6, 0.927],
    [10.35, -21.9, 0.909],
    [-11.85, -22.95, 1.015],
    [16.62, -22.76, 1.101],
    [-17.59, -22.88, 0.914],
    [22.96, -22.12, 0.902],
    [-23.63, -23.28, 1.119],
    [30.17, -22.33, 0.856],
    [-34.21, -23.05, 0.948],
    [38.68, -20.61, 0.971],
    [-40.28, -22.71, 1.095],
    [48.26, -19.86, 1.017],
    [-46.72, -21.76, 1.094],
    [53.22, -16.83, 0.937],
    [-52.99, -22.03, 1.013],
    [-3.03, -27.87, 1.119],
    [6.39, -27.07, 0.965],
    [-9.19, -28.16, 0.952],
    [12.26, -27.28, 1.009],
    [-15.21, -28.28, 1.072],
    [20.86, -27.44, 1.021],
    [-20.97, -28.55, 0.866],
    [26.55, -25.95, 0.861],
    [-29.3, -26.62, 1.093],
    [34.92, -25.02, 0.979],
    [-37.1, -28.41, 1.098],
    [43.7, -24.37, 1.137],
    [-44.16, -27.28, 0.922],
    [52.74, -24.27, 1.095],
    [-50.25, -27.8, 1.131],
    [2.37, -31.87, 1.141],
    [-5.24, -33.89, 1.034],
    [9.1, -32.85, 1.144],
    [-11.7, -33.85, 1.138],
    [16.44, -32.13, 1.145],
    [-18.47, -33.39, 0.965],
    [25.35, -31.18, 0.943],
    [-25.69, -32.17, 1.132],
    [30.9, -29.03, 0.928],
];

/// What the tube lies on in the box.
#[derive(Clone, Copy)]
pub(super) enum Bed {
    /// The dry ice the box is packed with in the field.
    DryIce,
    /// The floor of the box, once the dry ice is gone.
    Floor,
}

/// Returns the dry ice at rest in the box, a mass of grains that give way
/// under what lands on them.
fn dry_ice() -> InstanceSpec {
    let grains = HEAP
        .iter()
        .map(|&[across, down, size]| {
            GrainState { at: [across, down], size, resting: true, ..GrainState::default() }
        })
        .collect();
    InstanceSpec::placeholder("ice", "coolant", [0.0, 0.0])
        .grains(Grains::new(GRAINS))
        .heap(Heap { grains })
        .inside("box")
        .mechanics(Mechanics::default())
}

/// Returns the scene `name` of `length` with the box, the tube of `sample`
/// `above` units over where it lies on `bed` and turned by `turned` degrees,
/// the code plate and the lid.
///
/// The tube and the code plate stand beside the box, since the tube lies in
/// front of what the box holds and behind the plate, so each gives by steps
/// of its own. Over dry ice the box and the tube are bodies, which the grains
/// meet.
pub(super) fn staged<'a>(
    name: &str,
    length: Duration,
    bed: Bed,
    (above, turned): (f64, f64),
    sample: Sample,
    stage: Stage<'a>,
) -> SceneBuilder<'a> {
    let holder = InstanceSpec::placeholder("box", "transport-box", BOX.0)
        .scale(BOX.1)
        .part_role("wall", "accent");
    let pose = PartState { translate_y: -above, rotate: turned, ..PartState::default() };
    let scene = stage.scene(name, length).seam(Duration::ZERO, Duration::from_millis(200));
    let scene = match bed {
        Bed::DryIce => {
            scene
                .instance_spec(holder.mechanics(Mechanics::default()))
                .instance_spec(dry_ice())
                .instance_spec(
                    loaded_tube(sample, sample.state(), TUBE)
                        .pose(pose)
                        .mechanics(Mechanics::default()),
                )
        }
        Bed::Floor => {
            scene.instance_spec(holder).instance_spec(
                loaded_tube(sample, sample.state(), [TUBE[0], TUBE[1] + FLOOR]).pose(pose),
            )
        }
    };
    scene
        .instance_spec(
            InstanceSpec::redraw(
                "plate",
                stage::schematic(
                    &["transport-box"],
                    "code-plate",
                    "The code on the label of the box is not the recorded one.",
                ),
                PLATE,
            )
            .scale(BOX.1)
            .role("accent"),
        )
        .instance_spec(
            InstanceSpec::placeholder("lid", Placeholder::new("transport-box").view("lid"), BOX.0)
                .scale(BOX.1)
                .role("accent"),
        )
}
