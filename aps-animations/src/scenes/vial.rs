//! What the scenes of the grinding vial share, the vial hung in its rack on
//! the loaded pan and the pieces of the dried sample it holds.

use svgoat::{
    AnchorPoint, BuildError, InstanceSpec, Mechanics, Placeholder, SceneBuilder, state::PartState,
};

use super::{
    Sample, Stage,
    balance::{LOADED, PAN},
    balls_drop::SWUNG,
    stage,
};

/// Size of the vial against its drawing.
pub(super) const SHARE: f64 = 0.62;
/// Units above the pan that the foot of the vial hangs at in its rack.
const HANGS: f64 = 12.0;

/// A piece of the dried sample.
pub(super) struct Piece {
    /// Its name in the scene.
    pub(super) id: &'static str,
    /// The drawing of it as a broken part of a plant, none for a sample that
    /// goes in whole.
    broken: Option<&'static str>,
    /// Size of it in the vial against its drawing.
    size: f64,
    /// Where it lies in the foot of the empty vial, from the foot in the units
    /// of the drawing of the vial.
    pub(super) home: [f64; 2],
}

/// The pieces of the dried sample.
pub(super) const PIECES: [Piece; 3] = [
    Piece { id: "piece-0", broken: Some("sample-piece-0"), size: 1.0, home: [-2.0, -36.5] },
    Piece { id: "piece-1", broken: Some("sample-piece-1"), size: 1.0, home: [-15.0, -50.5] },
    Piece { id: "piece-2", broken: Some("sample-piece-2"), size: 1.0, home: [4.0, -65.5] },
];

/// The dried insect, which goes into the vial whole.
pub(super) const INSECT: Piece =
    Piece { id: Sample::Insect.thing(), broken: None, size: 0.62, home: [0.0, -38.0] };

/// Returns what of `sample` is ground in the vial.
pub(super) const fn pieces(sample: Sample) -> &'static [Piece] {
    match sample {
        Sample::Filter => &PIECES,
        Sample::Insect => &[INSECT],
    }
}

impl Piece {
    /// Returns a piece drawn as this one, under the name `id`.
    pub(super) const fn renamed(&self, id: &'static str) -> Self {
        Self { id, ..*self }
    }

    /// Returns the piece free in the frame at `place`, at `size` of
    /// what it has in the vial.
    pub(super) fn free(&self, place: [f64; 2], size: f64) -> InstanceSpec {
        let piece = match self.broken {
            Some(drawing) => {
                let piece = stage::fitted(
                    &["sample"],
                    drawing,
                    &["plant/leaf"],
                    "The dried part is broken into pieces.",
                );
                InstanceSpec::redraw(self.id, piece, place).role(Sample::Filter.ground())
            }
            None => {
                InstanceSpec::placeholder(self.id, Sample::Insect.drawn(), place)
                    .strokes_follow_size()
            }
        };
        piece.scale(size * self.size)
    }

    /// Returns the piece inside `holder`, at `place` among what it holds and
    /// at `size` of what it has in the vial against the holder.
    pub(super) fn held_by(&self, holder: &str, place: [f64; 2], size: f64) -> InstanceSpec {
        self.free(place, size).inside(holder)
    }

    /// Returns the piece at `place` from the foot of the vial `vial`.
    pub(super) fn placed(&self, place: [f64; 2]) -> InstanceSpec {
        self.held_by("vial", place, 1.0)
    }

    /// Returns the piece where it lies in the foot of the empty vial `vial`.
    pub(super) fn lying(&self) -> InstanceSpec {
        self.placed(self.home)
    }
}

/// Returns where a place, given from the foot of the vial in the units of its
/// drawing, lies in the rack that hangs the vial.
pub(super) const fn racked([across, down]: [f64; 2]) -> [f64; 2] {
    [SHARE * across, SHARE * down - HANGS]
}

/// Returns where a place, given from the foot of the vial in the units of its
/// drawing, stands in the frame while the vial hangs in its rack on the
/// loaded pan.
pub(super) const fn stands(place: [f64; 2]) -> [f64; 2] {
    let [across, down] = racked(place);
    [PAN[0] + across, PAN[1] + LOADED + down]
}

/// Returns `reach` turned by `turn` degrees.
pub(super) fn turned([across, down]: [f64; 2], turn: f64) -> [f64; 2] {
    let (sine, cosine) = turn.to_radians().sin_cos();
    [across * cosine - down * sine, across * sine + down * cosine]
}

/// Returns where `anchor` of the drawing of the vial lies in the scene `scene`
/// from the point its body is placed and turned by, at the size the vial is
/// shown at.
pub(super) fn reach(stage: Stage<'_>, scene: &str, anchor: &str) -> Result<[f64; 2], BuildError> {
    let [across, down] = stage.reach(scene, "vial", ["pivot-body", anchor])?;
    Ok([SHARE * across, SHARE * down])
}

/// Returns where the mouth of the vial stands in the frame of the scene
/// `scene` while the vial hangs in its rack on the loaded pan.
pub(super) fn mouth(stage: Stage<'_>, scene: &str) -> Result<[f64; 2], BuildError> {
    let ([across, down], foot) = (stands([0.0; 2]), reach(stage, scene, "foot")?);
    let mouth = reach(stage, scene, "mouth")?;
    Ok([across + mouth[0] - foot[0], down + mouth[1] - foot[1]])
}

/// Returns `part` of the vial as `id`, which rides the vial `vial` at
/// `anchor`.
pub(super) fn riding(id: &str, part: &str, (vial, anchor): (&str, &str)) -> InstanceSpec {
    InstanceSpec::placeholder(id, Placeholder::new("vial").part(part), [0.0; 2])
        .attach(vial, anchor)
        .strokes_follow_size()
}

/// Returns the strap of the vial `vial` as `id`, which hangs from the mouth
/// it shuts and lies about the foot.
pub(super) fn shutting(id: &str, vial: &str) -> InstanceSpec {
    InstanceSpec {
        at: AnchorPoint::new(vial, "foot").into(),
        ..riding(id, "strap", (vial, "mouth"))
    }
}

/// Returns `part` of the vial as `id`, which starts at `anchor` of the vial
/// `vial` and does not ride it.
pub(super) fn beside(id: &str, part: &str, anchor: &str) -> InstanceSpec {
    let drawn = Placeholder::new("vial").part(part);
    InstanceSpec::placeholder(id, drawn, AnchorPoint::new("vial", anchor))
        .scale(SHARE)
        .strokes_follow_size()
}

/// Returns `drawn` of the vial as `id`, its foot at `foot`, its lines as thin
/// as it is shown small.
fn footed(id: &str, drawn: impl Into<Placeholder>, foot: [f64; 2]) -> InstanceSpec {
    InstanceSpec::placeholder(id, drawn, foot)
        .aligned_x("foot")
        .aligned_y("foot")
        .scale(SHARE)
        .strokes_follow_size()
}

/// Returns `drawn` of the vial as `vial`, hung in the rack.
fn hung(drawn: impl Into<Placeholder>) -> InstanceSpec {
    footed("vial", drawn, racked([0.0; 2])).inside("rack")
}

/// Adds the rack `rack` on the loaded pan and the vial `vial` that hangs in
/// it, dry and drawn by `drawn`.
fn hanging(scene: SceneBuilder<'_>, drawn: InstanceSpec) -> SceneBuilder<'_> {
    scene.placeholder("rack", "rack", [PAN[0], PAN[1] + LOADED]).instance_spec(holding(drawn, 0.0))
}

/// Adds the rack `rack` on the loaded pan and the body of the vial `vial` that
/// hangs in it.
pub(super) fn bare(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    hanging(scene, hung(Placeholder::new("vial").part("body")))
}

/// Adds the rack `rack` on the loaded pan and the whole vial `vial` that hangs
/// in it, its cap swung back.
pub(super) fn open(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let swung = PartState { rotate: SWUNG, ..PartState::default() };
    hanging(scene, hung("vial").state("open").part("cap", swung))
}

/// The paint of the ethanol.
pub(super) const ETHANOL: &str = "accent";

/// Returns `vial` with ethanol up to `level` of its depth.
fn holding(vial: InstanceSpec, level: f64) -> InstanceSpec {
    vial.slot("liquid", ETHANOL)
        .part("liquid", PartState { scale_y: level, ..PartState::default() })
}

/// Returns the body of the vial as `id`, its foot at `place`, with ethanol up
/// to `level` of its depth, its lines as thin as it is shown small.
pub(super) fn filled(id: &str, place: [f64; 2], level: f64) -> InstanceSpec {
    holding(footed(id, Placeholder::new("vial").part("body"), place), level)
}

/// Returns the vial `vial` as a vessel that bodies and a liquid meet, with
/// `foot` where its foot stands in the frame, the mechanics `walls` and
/// ethanol up to `level` of its depth.
pub(super) fn vessel(foot: [f64; 2], walls: Mechanics, level: f64) -> InstanceSpec {
    filled("vial", foot, level).mechanics(walls)
}
