//! Where the scenes of the lab leave the balls and what is ground of a sample,
//! which the scenes after them open on.

use serde::{Deserialize, Serialize};
use svgoat::{
    BuildError, Cast, Registry, Scene, StandardScene, Theme,
    liquid::{Deposit, Sediment},
};

use super::{Sample, Stage, centrifuge_spin, ethanol_dose, vial::SHARE, vial_grind, wet_grind};

/// The names of the balls in a scene, in the order the poses give them.
pub(super) const BALLS: [&str; 3] = ["ball-0", "ball-1", "ball-2"];

/// Where each scene of the lab that the balls or the powder move in leaves
/// them, for one sample. Playing those scenes takes far longer than showing
/// one, so their ends are computed once and kept.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Poses {
    /// The end of `vial-grind`.
    pub ground: Ground,
    /// The end of `ethanol-dose`, under the ethanol.
    pub dosed: Ground,
    /// The end of `wet-grind`.
    pub mixed: Mixed,
    /// The end of `centrifuge-spin`.
    pub packed: Packed,
}

/// How a ball lies, across and down from the foot of the vial in the units of
/// the vial, and the degrees it is turned by.
pub type Lies = [f64; 3];

/// A grain of the powder, by where it lies from the foot of the vial, across
/// and down in the units of the vial, and its size against its drawing.
pub type Grain = [f64; 3];

/// The balls over the powder in the vial.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    /// The balls on the powder.
    pub balls: [Lies; 3],
    /// The grains of the powder.
    pub heap: Vec<Grain>,
}

/// The balls in the ethanol that carries the powder.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mixed {
    /// The balls in the ethanol.
    pub balls: [Lies; 3],
    /// Share of its amount the ethanol carries as powder, which is the share
    /// it is tinted by.
    pub taken_up: f64,
}

/// The powder packed against the wall of the vial.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Packed {
    /// Amount of the pellet, as a share of the liquid the vial holds when
    /// full.
    pub pellet: f64,
    /// Way into the pellet from the extract, in radians.
    pub towards: f64,
}

impl Poses {
    /// Plays the scenes of the lab one after the other, each opened on the end
    /// of the one before, and returns where they leave `sample`, the sample of
    /// `cast`. This takes a minute or more.
    ///
    /// # Errors
    /// [`BuildError`] when a scene fails, as each of them says.
    pub fn played(
        registry: &Registry,
        theme: &Theme,
        cast: &Cast,
        sample: Sample,
    ) -> Result<Self, BuildError> {
        let mut poses = Self {
            ground: Ground { balls: [[0.0; 3]; 3], heap: Vec::new() },
            dosed: Ground { balls: [[0.0; 3]; 3], heap: Vec::new() },
            mixed: Mixed { balls: [[0.0; 3]; 3], taken_up: 0.0 },
            packed: Packed { pellet: 0.0, towards: 0.0 },
        };
        let foot = Stage { registry, theme, cast, poses: &poses }.reach(
            "vial-grind",
            "vial",
            ["origin", "foot"],
        )?;
        let grind = vial_grind(Stage { registry, theme, cast, poses: &poses }, sample)?;
        poses.ground = Ground::left_by(&grind.output, foot);
        let dose = ethanol_dose(Stage { registry, theme, cast, poses: &poses }, sample)?;
        poses.dosed = Ground::left_by(&dose.output, foot);
        let mix = wet_grind(Stage { registry, theme, cast, poses: &poses }, sample)?;
        poses.mixed = Mixed::left_by(&mix.output, foot);
        let spin = centrifuge_spin(Stage { registry, theme, cast, poses: &poses }, sample)?;
        poses.packed = Packed::left_by(&spin.output);
        Ok(poses)
    }
}

/// Returns `value` to `places` decimals.
fn rounded(value: f64, places: i32) -> f64 {
    let scale = 10.0_f64.powi(places);
    (value * scale).round() / scale
}

/// Returns how each of [`BALLS`] lies in the vial as `scene` ends, the foot of
/// the vial at `foot` from the origin of its drawing.
fn lying(scene: &StandardScene, foot: [f64; 2]) -> [Lies; 3] {
    let left = &scene.exit_state().instances;
    let vial = &left["vial"];
    BALLS.map(|ball| {
        let ball = &left[ball];
        [
            rounded((ball.x - vial.x) / SHARE - foot[0], 3),
            rounded((ball.y - vial.y) / SHARE - foot[1], 3),
            rounded(ball.rotate.rem_euclid(360.0), 2),
        ]
    })
}

impl Ground {
    /// Returns the balls and the powder as `scene` ends, the foot of the vial
    /// at `foot` from the origin of its drawing.
    fn left_by(scene: &StandardScene, foot: [f64; 2]) -> Self {
        let heap = scene.exit_state().instances["powder"].heap.iter();
        let grains = heap.flat_map(|heap| &heap.grains);
        Self {
            balls: lying(scene, foot),
            heap: grains
                .map(|grain| [grain.at[0], grain.at[1], grain.size].map(|side| rounded(side, 3)))
                .collect(),
        }
    }
}

impl Mixed {
    /// Returns the balls and the ethanol as `scene` ends, the foot of the vial
    /// at `foot` from the origin of its drawing.
    fn left_by(scene: &StandardScene, foot: [f64; 2]) -> Self {
        let carries = &scene.exit_state().instances["vial"].carries;
        let taken_up = carries.first().map_or(0.0, |powder| rounded(powder.share, 4));
        Self { balls: lying(scene, foot), taken_up }
    }
}

impl Packed {
    /// Returns the pellet as `scene` ends.
    fn left_by(scene: &StandardScene) -> Self {
        let sediment = scene.exit_state().instances["vial"].sediment.as_ref();
        let pellet = sediment.and_then(|sediment| sediment.layers.first());
        Self {
            pellet: pellet.map_or(0.0, |layer| rounded(layer.pellet, 4)),
            towards: sediment.map_or(0.0, |sediment| rounded(sediment.towards, 4)),
        }
    }

    /// Returns the pellet as the sediment of the extract over it.
    pub(super) fn sediment(&self) -> Sediment {
        Sediment {
            layers: vec![Deposit { pellet: self.pellet, afloat: 0.0 }],
            towards: self.towards,
        }
    }
}
