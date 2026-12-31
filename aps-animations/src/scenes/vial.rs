//! What the scenes of the grinding vial share, the vial hung in its rack on
//! the loaded pan and the pieces of the dried sample it holds.

use svgoat::{InstanceSpec, Mechanics, Placeholder, SceneBuilder, state::PartState};

use super::{
    Sample,
    balance::{LOADED, PAN},
    balls_drop::SWUNG,
    stage,
};

/// Size of the vial against its drawing.
pub(super) const SHARE: f64 = 0.62;
/// Where the foot of the vial stands in its drawing.
pub(super) const FOOT: [f64; 2] = [120.0, 206.0];
/// Where the middle of the body of the vial stands in its drawing, which it
/// is placed and turned by.
const MIDDLE: [f64; 2] = [120.0, 139.0];
/// Where the mouth of the vial stands in its drawing.
pub(super) const MOUTH: [f64; 2] = [120.0, 70.0];
/// Where the room of the vessel opens under the shut cap in the drawing of
/// the vial, the mouth a liquid leaves by.
pub(super) const LIP: [f64; 2] = [120.0, 68.0];
/// Where the hinge of the cap stands in the drawing of the vial.
pub(super) const HINGE: [f64; 2] = [162.0, 70.0];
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
    /// Where it lies in the foot of the empty vial, in the drawing of the
    /// vial.
    pub(super) home: [f64; 2],
}

/// The pieces of the dried sample.
pub(super) const PIECES: [Piece; 3] = [
    Piece { id: "piece-0", broken: Some("sample-piece-0"), size: 1.0, home: [118.0, 169.5] },
    Piece { id: "piece-1", broken: Some("sample-piece-1"), size: 1.0, home: [105.0, 155.5] },
    Piece { id: "piece-2", broken: Some("sample-piece-2"), size: 1.0, home: [124.0, 140.5] },
];

/// The dried insect, which goes into the vial whole.
pub(super) const INSECT: Piece =
    Piece { id: Sample::Insect.thing(), broken: None, size: 0.62, home: [120.0, 168.0] };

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

    /// Returns the piece at `place` of the drawing of the vial `vial`.
    pub(super) fn placed(&self, place: [f64; 2]) -> InstanceSpec {
        self.held_by("vial", held(place), 1.0)
    }

    /// Returns the piece where it lies in the foot of the empty vial `vial`.
    pub(super) fn lying(&self) -> InstanceSpec {
        self.placed(self.home)
    }
}

/// Returns where a place of the drawing of the vial lies among what the vial
/// holds.
pub(super) const fn held(place: [f64; 2]) -> [f64; 2] {
    [place[0] - FOOT[0], place[1] - FOOT[1]]
}

/// Returns where a place of the drawing of the vial lies in the rack that
/// hangs the vial.
pub(super) const fn racked(place: [f64; 2]) -> [f64; 2] {
    let [across, down] = held(place);
    [SHARE * across, SHARE * down - HANGS]
}

/// Returns where a place of the drawing of the vial stands in the frame while
/// the vial hangs in its rack on the loaded pan.
pub(super) const fn stands(place: [f64; 2]) -> [f64; 2] {
    let [across, down] = racked(place);
    [PAN[0] + across, PAN[1] + LOADED + down]
}

/// Returns `drawn` of the vial as `id`, hung in the rack with `place` of the
/// drawing of the vial where the rack holds it, its lines as
/// thin as it is shown small.
pub(super) fn hung(id: &str, drawn: impl Into<Placeholder>, place: [f64; 2]) -> InstanceSpec {
    InstanceSpec::placeholder(id, drawn, racked(place))
        .inside("rack")
        .scale(SHARE)
        .strokes_follow_size()
}

/// Adds the rack `rack` on the loaded pan and the vial `vial` that hangs in
/// it, dry and drawn by `drawn`.
fn hanging(scene: SceneBuilder<'_>, drawn: InstanceSpec) -> SceneBuilder<'_> {
    scene.placeholder("rack", "rack", [PAN[0], PAN[1] + LOADED]).instance_spec(holding(drawn, 0.0))
}

/// Adds the rack `rack` on the loaded pan and the body of the vial `vial` that
/// hangs in it.
pub(super) fn bare(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    hanging(scene, hung("vial", Placeholder::new("vial").part("body"), MIDDLE))
}

/// Adds the rack `rack` on the loaded pan and the whole vial `vial` that hangs
/// in it, its cap swung back.
pub(super) fn open(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let swung = PartState { rotate: SWUNG, ..PartState::default() };
    hanging(scene, hung("vial", "vial", MIDDLE).state("open").part("cap", swung))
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
    let middle = [place[0], place[1] - SHARE * (FOOT[1] - MIDDLE[1])];
    let body = InstanceSpec::placeholder(id, Placeholder::new("vial").part("body"), middle)
        .scale(SHARE)
        .strokes_follow_size();
    holding(body, level)
}

/// Returns the vial `vial` as a vessel that bodies and a liquid meet, with
/// `foot` where its foot stands in the frame, the mechanics `walls` and
/// ethanol up to `level` of its depth.
pub(super) fn vessel(foot: [f64; 2], walls: Mechanics, level: f64) -> InstanceSpec {
    filled("vial", foot, level).mechanics(walls)
}
