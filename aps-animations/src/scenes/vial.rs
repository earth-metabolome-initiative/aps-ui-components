//! What the scenes of the grinding vial share, the vial hung in its rack on
//! the loaded pan and the pieces of the dried sample it holds.

use svgoat::{InstanceSpec, Mechanics, SceneBuilder, state::PartState};

use super::{
    Sample,
    balance::{LOADED, PAN},
};

/// Size of the vial against its drawing.
pub(super) const SHARE: f64 = 0.62;
/// Where the foot of the vial stands in its drawing.
pub(super) const FOOT: [f64; 2] = [120.0, 206.0];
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
    /// Its drawing.
    drawing: &'static str,
    /// Size of it in the vial against its drawing.
    size: f64,
    /// The sample it is a piece of.
    sample: Sample,
    /// Where it lies in the foot of the empty vial, in the drawing of the
    /// vial.
    pub(super) home: [f64; 2],
}

/// The pieces of the dried sample.
pub(super) const PIECES: [Piece; 3] = [
    Piece {
        id: "piece-0",
        drawing: "sample-piece-0",
        size: 1.0,
        sample: Sample::Filter,
        home: [118.0, 169.5],
    },
    Piece {
        id: "piece-1",
        drawing: "sample-piece-1",
        size: 1.0,
        sample: Sample::Filter,
        home: [105.0, 155.5],
    },
    Piece {
        id: "piece-2",
        drawing: "sample-piece-2",
        size: 1.0,
        sample: Sample::Filter,
        home: [124.0, 140.5],
    },
];

/// The dried insect, which goes into the vial whole.
pub(super) const INSECT: Piece = Piece {
    id: Sample::Insect.thing(),
    drawing: Sample::Insect.drawing(),
    size: 0.62,
    sample: Sample::Insect,
    home: [120.0, 168.0],
};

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
        let piece = InstanceSpec::new(self.id, self.drawing, place).scale(size * self.size);
        match self.sample {
            Sample::Filter => piece.role(self.sample.ground()),
            Sample::Insect => piece.strokes_follow_size(),
        }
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

/// Returns the drawing `drawing` of the vial as `id`, hung in the rack with
/// `place` of the drawing of the vial where the rack holds it, its lines as
/// thin as it is shown small.
pub(super) fn hung(id: &str, drawing: &str, place: [f64; 2]) -> InstanceSpec {
    InstanceSpec::new(id, drawing, racked(place)).inside("rack").scale(SHARE).strokes_follow_size()
}

/// Adds the rack `rack` on the loaded pan and the vial `vial` that hangs in
/// it, drawn by `drawing`.
pub(super) fn hanging<'a>(scene: SceneBuilder<'a>, drawing: &str) -> SceneBuilder<'a> {
    scene
        .instance("rack", "pan-rack", [PAN[0], PAN[1] + LOADED])
        .instance_spec(hung("vial", drawing, FOOT))
}

/// The paint of the ethanol.
pub(super) const ETHANOL: &str = "accent";

/// Returns the drawing of the vial as a vessel, as `id` at `place`, with
/// ethanol up to `level` of its depth, its lines as thin as it is shown
/// small.
pub(super) fn filled(id: &str, place: [f64; 2], level: f64) -> InstanceSpec {
    InstanceSpec::new(id, "vial-vessel", place)
        .scale(SHARE)
        .strokes_follow_size()
        .slot("liquid", ETHANOL)
        .part("liquid", PartState { scale_y: level, ..PartState::default() })
}

/// Returns the vial `vial` as a vessel that bodies and a liquid meet, with
/// `foot` where its foot stands in the frame, the mechanics `walls` and
/// ethanol up to `level` of its depth.
pub(super) fn vessel(foot: [f64; 2], walls: Mechanics, level: f64) -> InstanceSpec {
    filled("vial", foot, level).mechanics(walls)
}
