//! The sample of the cast, as a tube holds it and as the vial takes it.

use svgoat::{BuildError, InstanceSpec, Placeholder, state::PartState};

use super::{Stage, fitting, poses::Lies, vial::SHARE};

/// The name in a scene of a sample that nothing wraps, and of one that goes
/// into the vial whole.
pub(super) const WHOLE: &str = "sample";
/// The paint of the powder of the sample.
pub(super) const POWDER: &str = "paint:sample/powder";
/// The paint of what ethanol takes out of the powder of the sample.
pub(super) const EXTRACT: &str = "paint:sample/extract";
/// The paint of what wraps the sample.
pub(super) const WRAP: &str = "paint:wrap/face";
/// Size in the vial, against its [`room`](super::stage), of a sample that goes
/// in whole.
const SMALL: f64 = 0.62;
/// The state of the drawing of a sample that shows it once it is dried, where
/// it no longer looks as it was collected.
const DRIED: &str = "dried";
/// The names of the pieces of a sample that goes into the vial broken, which
/// are the views its fill has for them.
const PIECES: [&str; 3] = ["piece-0", "piece-1", "piece-2"];

/// A piece of the dried sample, or all of it where its fill has no view of
/// pieces.
#[derive(Debug, Clone)]
pub(super) struct Piece {
    /// Its name in the scene.
    pub(super) id: &'static str,
    /// What draws it.
    pub(super) drawn: Placeholder,
    /// The state its drawing is shown in, where it has several.
    state: Option<&'static str>,
    /// Size of it in the vial against its drawing.
    pub(super) size: f64,
}

impl Piece {
    /// Returns a piece drawn as this one, under the name `id`.
    pub(super) fn renamed(&self, id: &'static str) -> Self {
        Self { id, ..self.clone() }
    }

    /// Returns the piece free in the frame at `place`, at `size` of what it
    /// has in the vial.
    pub(super) fn free(&self, place: [f64; 2], size: f64) -> InstanceSpec {
        let state = self.state.map(str::to_owned);
        let piece = fitting(self.id, self.drawn.clone(), place).scale(size * self.size);
        let piece = InstanceSpec { state, ..piece };
        if self.id == WHOLE { piece.strokes_follow_size() } else { piece.role(POWDER) }
    }

    /// Returns the piece inside `holder`, at `place` among what it holds and
    /// at `size` of what it has in the vial against the holder.
    pub(super) fn held_by(&self, holder: &str, place: [f64; 2], size: f64) -> InstanceSpec {
        self.free(place, size).inside(holder)
    }

    /// Returns the piece as it lies in the vial `vial`, from its foot.
    pub(super) fn lying(&self, [across, down, turn]: Lies) -> InstanceSpec {
        self.held_by("vial", [across, down], 1.0)
            .pose(PartState { rotate: turn, ..PartState::default() })
    }

    /// Returns where tweezers hold the piece in the scene `scene`, from its
    /// place, in the units of the vial.
    ///
    /// # Errors
    /// [`BuildError`] when the drawing of the piece lacks its `grip`.
    pub(super) fn grip(&self, stage: Stage<'_>, scene: &str) -> Result<[f64; 2], BuildError> {
        let [across, down] = stage.reach(scene, self.drawn.clone(), ["origin", "grip"])?;
        Ok([self.size * across, self.size * down])
    }

    /// Returns the size of the piece in the frame while the vial holds it.
    pub(super) const fn shown(&self) -> f64 {
        self.size * SHARE
    }
}

impl Stage<'_> {
    /// Whether the cast wraps the sample, which hides it in its tube.
    fn wrapped(self) -> bool {
        self.cast.get("wrap").is_some()
    }

    /// Whether the fill of the sample has the view `view`.
    fn views(self, view: &str) -> bool {
        self.cast.get("sample").is_some_and(|fill| fill.seen(Some(view)).is_some())
    }

    /// Whether what the tube holds looks otherwise once it is dried.
    pub(super) fn shrinks(self) -> bool {
        !self.wrapped() && self.dries()
    }

    /// Whether the drawing of the sample has a state for it dried.
    fn dries(self) -> bool {
        let drawing = self.cast.get("sample").and_then(|fill| self.registry.asset(&fill.drawing));
        drawing.is_some_and(|drawing| drawing.info().has_state(DRIED))
    }

    /// Returns the name in a scene of what the tube holds.
    pub(super) fn thing(self) -> &'static str {
        if self.wrapped() { "packet" } else { WHOLE }
    }

    /// Returns what the tube holds.
    pub(super) fn content(self) -> Placeholder {
        if self.wrapped() {
            Placeholder::new("wrap").view("shut")
        } else {
            Placeholder::new("sample")
        }
    }

    /// Returns `thing`, what the tube holds, in the state that shows it dried,
    /// where it looks otherwise then.
    fn dried(self, thing: InstanceSpec) -> InstanceSpec {
        if self.shrinks() { thing.state(DRIED) } else { thing }
    }

    /// Returns what the tube holds as it was collected, at rest in the tube
    /// `tube` and as wide in its lines as the tube shows it.
    pub(super) fn held(self) -> InstanceSpec {
        let thing = fitting(self.thing(), self.content(), [0.0, 0.0]);
        let thing = thing.inside("tube").strokes_follow_size();
        if self.wrapped() { thing.role(WRAP) } else { thing }
    }

    /// Returns what the tube holds as [`held`](Self::held) does, dried.
    pub(super) fn held_dried(self) -> InstanceSpec {
        self.dried(self.held())
    }

    /// Returns what the tube held, dried, at `at` from where it rests in what
    /// holds it.
    pub(super) fn placed(self, at: [f64; 2]) -> InstanceSpec {
        let thing = self.dried(fitting(self.thing(), self.content(), at));
        if self.wrapped() { thing.role(WRAP) } else { thing.strokes_follow_size() }
    }

    /// Returns where the middle of a sample rests in a tube whose mouth stands
    /// at `mouth`, the tube at the size of its drawing, for the scene `scene`.
    ///
    /// # Errors
    /// [`BuildError`] when what fills the key of the tube lacks its mouth or
    /// the place inside it.
    pub(super) fn rests(self, scene: &str, mouth: [f64; 2]) -> Result<[f64; 2], BuildError> {
        let [across, down] = self.reach(scene, "container", ["pivot-vessel", "inside"])?;
        Ok([mouth[0] + across, mouth[1] + down])
    }

    /// Returns what of the dried sample is ground in the vial, its pieces, or
    /// all of it where its fill has no view of pieces.
    pub(super) fn pieces(self) -> Vec<Piece> {
        let pieces: Vec<Piece> = PIECES
            .into_iter()
            .filter(|view| self.views(view))
            .map(|view| {
                let drawn = Placeholder::new("sample").view(view);
                Piece { id: view, drawn, state: None, size: 1.0 }
            })
            .collect();
        if pieces.is_empty() {
            let state = self.dries().then_some(DRIED);
            return vec![Piece {
                id: WHOLE,
                drawn: Placeholder::new("sample"),
                state,
                size: SMALL,
            }];
        }
        pieces
    }
}
