//! What the scenes of the grinding vial share, the vial hung in its rack on
//! the loaded pan and the pieces of the dried sample it holds.

use svgoat::{
    AnchorPoint, BuildError, InstanceSpec, Mechanics, Placeholder, SceneBuilder, state::PartState,
};

use super::{
    Sample, Stage,
    balance::{LOADED, PAN},
    balls_drop::SWUNG,
    fitting,
    scanner::Scanner,
    stage,
};

/// Size of the vial against its drawing.
pub(super) const SHARE: f64 = 0.62;
/// Units of its drawing from the mouth of a vial as deep as its room allows
/// down to its foot, and units above the foot of its rack that the foot of
/// that vial hangs at.
const DEPTH: (f64, f64) = (138.0, 12.0);
/// Units above the foot of its rack that the mouth of any vial hangs at.
const MOUTH: f64 = DEPTH.1 + SHARE * DEPTH.0;

/// Units outside the code plate that the brackets of the scanner stand at, and
/// units from them that its line reaches to.
const AROUND: (f64, f64) = (9.0, 4.0);
/// Units that the line of the scanner is wide in its drawing.
const LINE: f64 = 34.0;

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
            None => fitting(self.id, Sample::Insect.drawn(), place).strokes_follow_size(),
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

/// Returns the depth of the vial for the scene `scene`, from its mouth down to
/// its foot, against that of a vial as deep as its room allows.
///
/// # Errors
/// [`BuildError`] when no drawing fills the vial, or the drawing lacks its
/// mouth or its foot.
pub(super) fn depth(stage: Stage<'_>, scene: &str) -> Result<f64, BuildError> {
    let [_, depth] = stage.reach(scene, "vial", ["mouth", "foot"])?;
    Ok(depth / DEPTH.0)
}

/// Returns the units above the foot of its rack that the foot of the vial
/// hangs at for the scene `scene`, the higher the shallower the vial, since
/// the rack holds it by its rim.
///
/// # Errors
/// [`BuildError`] when no drawing fills the vial, or the drawing lacks its
/// mouth or its foot.
pub(super) fn hangs(stage: Stage<'_>, scene: &str) -> Result<f64, BuildError> {
    Ok(DEPTH.1 + SHARE * DEPTH.0 * (1.0 - depth(stage, scene)?))
}

/// Returns where a place, given from the foot of the vial in the units of its
/// drawing, lies in the rack that hangs the foot of the vial at `hangs`.
pub(super) const fn racked(hangs: f64, [across, down]: [f64; 2]) -> [f64; 2] {
    [SHARE * across, SHARE * down - hangs]
}

/// Returns where a place, given from the foot of the vial in the units of its
/// drawing, stands in the frame while the foot of the vial hangs at `hangs` in
/// its rack on the loaded pan.
pub(super) const fn stands(hangs: f64, place: [f64; 2]) -> [f64; 2] {
    let [across, down] = racked(hangs, place);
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
    let [across, _] = stage.reach(scene, "vial", ["foot", "mouth"])?;
    Ok([PAN[0] + SHARE * across, PAN[1] + LOADED - MOUTH])
}

/// Returns the scanner on the code of the vial for the scene `scene`, while
/// the foot of the vial hangs at `hangs` in its rack on the loaded pan.
///
/// # Errors
/// [`BuildError`] when no drawing fills the vial, or the drawing lacks its
/// foot or a corner of its code plate.
pub(super) fn scanner(stage: Stage<'_>, scene: &str, hangs: f64) -> Result<Scanner, BuildError> {
    let plate = stage.plate(scene, "vial", "foot", (stands(hangs, [0.0; 2]), SHARE))?;
    let [[left, _], [right, _]] = plate;
    let scanner = Scanner {
        code: [0.0; 4],
        bracket: ("fine-bracket", 1.0),
        line: ("scan-bar", (right - left + 2.0 * (AROUND.0 - AROUND.1)) / LINE),
        margin: 7.0,
    };
    Ok(scanner.around(plate, AROUND.0))
}

/// Returns `part` of the vial as `id`, which rides the vial `vial` at
/// `anchor`.
pub(super) fn riding(id: &str, part: &str, (vial, anchor): (&str, &str)) -> InstanceSpec {
    fitting(id, Placeholder::new("vial").part(part), [0.0; 2])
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
    fitting(id, drawn, AnchorPoint::new("vial", anchor)).scale(SHARE).strokes_follow_size()
}

/// Returns `drawn` of the vial as `id`, its foot at `foot`, its lines as thin
/// as it is shown small.
fn footed(id: &str, drawn: impl Into<Placeholder>, foot: [f64; 2]) -> InstanceSpec {
    fitting(id, drawn, foot).aligned_x("foot").aligned_y("foot").scale(SHARE).strokes_follow_size()
}

/// Returns `drawn` of the vial as `vial`, hung in the rack.
fn hung(drawn: impl Into<Placeholder>) -> InstanceSpec {
    footed("vial", drawn, [0.0, -MOUTH]).aligned_y("mouth").inside("rack")
}

/// Adds the rack `rack` on the loaded pan and the vial `vial` that hangs in
/// it, dry and drawn by `drawn`.
fn hanging(scene: SceneBuilder<'_>, drawn: InstanceSpec) -> SceneBuilder<'_> {
    scene
        .instance_spec(fitting("rack", "rack", [PAN[0], PAN[1] + LOADED]))
        .instance_spec(holding(drawn, 0.0))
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
