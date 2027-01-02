//! Where the scenes of the lab leave the balls and what is ground of a sample,
//! which the scenes after them open on.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use svgoat::{
    BuildError, Cast, Registry, Scene, SceneState, StandardScene, Theme,
    liquid::{Deposit, Sediment},
};

use super::{Lab, LabScene, Stage, vial::SHARE};

/// The names of the balls in a scene, in the order the poses give them.
pub(super) const BALLS: [&str; 3] = ["ball-0", "ball-1", "ball-2"];

/// Counts the ways the crate and `svgoat` have played the scenes of the lab.
/// It goes up by one with every change after which [`Poses::played`] returns
/// other poses for the same drawings and materials.
const REVISION: u32 = 5;
/// What an error calls the scenes of the lab together.
const LAB: &str = "lab";
/// The drawing of a grain of the powder, which fills no key.
pub(super) const GRAIN: &str = "powder-grain";

/// A part of the [`Poses`], in the order in which
/// [`played`](Poses::played) finds them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Part {
    /// [`Poses::dropped`].
    Dropped,
    /// [`Poses::ground`].
    Ground,
    /// [`Poses::dosed`].
    Dosed,
    /// [`Poses::mixed`].
    Mixed,
    /// [`Poses::packed`].
    Packed,
}

/// Where each scene of the lab that the balls or the powder move in leaves
/// them, for one sample. Playing those scenes takes far longer than showing
/// one, so their ends are computed once and kept.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Poses {
    /// How the pieces of the sample and the balls fall into the vial.
    pub dropped: Dropped,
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

/// The pieces of the sample and the balls as they come to lie in the vial, one
/// falling in after the other.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dropped {
    /// The pieces before the first ball.
    pub pieces: Vec<Lies>,
    /// The pieces, and after them the balls in the vial, once each ball has
    /// landed.
    pub balls: [Vec<Lies>; 3],
}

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
    /// The keys of the assets that the scenes of [`LabScene::PLAYED`] show.
    pub const KEYS: [&str; 8] =
        ["balls", "centrifuge", "dispenser", "mill", "rack", "sample", "solvent", "vial"];

    /// Returns the SHA-256 digest of all that [`played`](Self::played) computes
    /// the poses of `cast` from. Those are the drawings that fill the keys of
    /// the scenes of the lab, the materials they name and the way the scenes
    /// play. Equal digests mean equal poses. The names of the drawings take no
    /// part, so two samples drawn alike share their poses.
    ///
    /// # Errors
    /// [`BuildError`] when `cast` leaves one of those keys open or `registry`
    /// lacks a drawing.
    pub fn inputs(registry: &Registry, cast: &Cast) -> Result<[u8; 32], BuildError> {
        let mut digest = Sha256::new();
        digest.update(REVISION.to_le_bytes());
        drawing(&mut digest, registry, GRAIN)?;
        for key in Self::KEYS {
            let fill = cast.get(key).ok_or_else(|| {
                BuildError::Unfilled {
                    scene: LAB.to_owned(),
                    instance: key.to_owned(),
                    key: key.to_owned(),
                }
            })?;
            field(&mut digest, key.as_bytes());
            drawing(&mut digest, registry, &fill.drawing)?;
            digest.update((fill.views.len() as u64).to_le_bytes());
            for (view, drawn) in &fill.views {
                field(&mut digest, view.as_bytes());
                drawing(&mut digest, registry, drawn)?;
            }
        }
        Ok(digest.finalize().into())
    }

    /// Returns the parts up to `part`.
    #[must_use]
    pub fn up_to(&self, part: Part) -> impl Serialize {
        let from = |first: Part| part >= first;
        (
            &self.dropped,
            from(Part::Ground).then_some(&self.ground),
            from(Part::Dosed).then_some(&self.dosed),
            from(Part::Mixed).then_some(&self.mixed),
            from(Part::Packed).then_some(&self.packed),
        )
    }

    /// Plays the scenes of the lab one after the other, each opened on the end
    /// of the one before, and returns where they leave the sample of `cast`.
    /// This takes about ten seconds on a recent phone.
    ///
    /// `reached` is told of each part as it is found, with the poses, whose
    /// later parts are still empty, and the scene of [`LabScene::PLAYED`] that
    /// ends on it. No scene ends on [`Part::Dropped`].
    ///
    /// # Errors
    /// [`BuildError`] when a scene fails, as each of them says.
    pub fn played(
        registry: &Registry,
        theme: &Theme,
        cast: &Cast,
        mut reached: impl FnMut(Part, &Self, Option<(LabScene, &StandardScene)>),
    ) -> Result<Self, BuildError> {
        let mut poses = Self {
            dropped: Dropped { pieces: Vec::new(), balls: [const { Vec::new() }; 3] },
            ground: Ground { balls: [[0.0; 3]; 3], heap: Vec::new() },
            dosed: Ground { balls: [[0.0; 3]; 3], heap: Vec::new() },
            mixed: Mixed { balls: [[0.0; 3]; 3], taken_up: 0.0 },
            packed: Packed { pellet: 0.0, towards: 0.0 },
        };
        let stage = Stage { registry, theme, cast };
        let foot = stage.reach("vial-grind", "vial", ["origin", "foot"])?;
        poses.dropped = Dropped::played(stage)?;
        reached(Part::Dropped, &poses, None);
        for scene in LabScene::PLAYED {
            let left = scene.compose(Lab { stage, poses: &poses })?.output;
            let part = match scene {
                LabScene::VialGrind => {
                    poses.ground = Ground::left_by(&left, foot);
                    Part::Ground
                }
                LabScene::EthanolDose => {
                    poses.dosed = Ground::left_by(&left, foot);
                    Part::Dosed
                }
                LabScene::WetGrind => {
                    poses.mixed = Mixed::left_by(&left, foot);
                    Part::Mixed
                }
                _ => {
                    poses.packed = Packed::left_by(&left);
                    Part::Packed
                }
            };
            reached(part, &poses, Some((scene, &left)));
        }
        Ok(poses)
    }
}

/// Adds `bytes` to `digest` after their number, which keeps two fields apart.
fn field(digest: &mut Sha256, bytes: &[u8]) {
    digest.update((bytes.len() as u64).to_le_bytes());
    digest.update(bytes);
}

/// Adds `value` to `digest` as JSON.
fn stated(digest: &mut Sha256, value: &impl Serialize) {
    let text = serde_json::to_vec(value).expect("A drawing and a material have names as keys.");
    field(digest, &text);
}

/// Adds the drawing named `name` to `digest`, with what it states besides its
/// shapes and the material it names. A part of a drawing is of the material the
/// whole names.
///
/// # Errors
/// [`BuildError::UnknownAsset`] when `registry` lacks the drawing.
fn drawing(digest: &mut Sha256, registry: &Registry, name: &str) -> Result<(), BuildError> {
    let asset = registry
        .asset(name)
        .ok_or_else(|| BuildError::UnknownAsset { scene: LAB.to_owned(), name: name.to_owned() })?;
    let info = asset.info();
    field(digest, asset.render().to_string().as_bytes());
    stated(digest, info);
    let whole = name.rsplit_once('/').and_then(|(whole, _)| registry.asset(whole));
    let material = info.material.as_deref().or_else(|| whole?.info().material.as_deref());
    stated(digest, &material.and_then(|material| registry.material(material)));
    Ok(())
}

/// Returns `value` to `places` decimals.
fn rounded(value: f64, places: i32) -> f64 {
    let scale = 10.0_f64.powi(places);
    (value * scale).round() / scale
}

/// Returns how each of [`BALLS`] lies in the vial as `scene` ends, the foot of
/// the vial at `foot` from the origin of its drawing.
fn lying(scene: &StandardScene, foot: [f64; 2]) -> [Lies; 3] {
    BALLS.map(|ball| {
        let [across, down, turn] = left_in(scene.exit_state(), ball, foot);
        [across, down, rounded(turn.rem_euclid(360.0), 2)]
    })
}

/// Returns the turn by `degrees` the short way round, from -180 to 180 degrees.
pub(super) fn short_way(degrees: f64) -> f64 {
    (degrees + 180.0).rem_euclid(360.0) - 180.0
}

/// Returns how `thing` lies in the vial in `left`, the end of a scene, the foot
/// of the vial at `foot` from the origin of its drawing. It is turned the short
/// way round.
pub(super) fn left_in(left: &SceneState, thing: &str, foot: [f64; 2]) -> Lies {
    let (vial, thing) = (&left.instances["vial"], &left.instances[thing]);
    [
        rounded((thing.x - vial.x) / SHARE - foot[0], 3),
        rounded((thing.y - vial.y) / SHARE - foot[1], 3),
        rounded(short_way(thing.rotate), 2),
    ]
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
