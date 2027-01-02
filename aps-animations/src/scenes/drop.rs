//! The fall of the pieces of the sample and of the balls into the vial, which
//! the mechanics lay in it.

use core::time::Duration;

use svgoat::{BuildError, Mechanics, Params, Scene, state::PartState};

use super::{
    Stage,
    ground::ball,
    poses::{BALLS, Dropped, Lies, left_in},
    sample::Piece,
    vial::{SHARE, vessel},
    vial_grind::STEEL,
};

/// Where the foot of the vial stands in the frame.
const FOOT: [f64; 2] = [120.0, 200.0];
/// How a piece starts to fall, from the foot of the vial in the units of its
/// drawing.
const PIECE_FALLS: Lies = [-2.0, -125.0, 0.0];
/// How a ball starts to fall, which is far enough to the left that the balls
/// come to rest beside each other under the code of the vial.
const BALL_FALLS: Lies = [-5.375, -125.0, 0.0];
/// Time in which a thing falls and all in the vial comes to rest.
const SETTLES: Duration = Duration::from_millis(1500);

/// Returns how `pieces` and then `balls` lie in the vial once the last of them
/// has fallen in among the others, which lay as `lies` says.
fn fallen(
    stage: Stage<'_>,
    pieces: &[Piece],
    balls: &[&str],
    lies: &[Lies],
) -> Result<Vec<Lies>, BuildError> {
    let mut scene =
        stage.scene("drop", SETTLES).instance_spec(vessel(FOOT, Mechanics::default(), 0.0));
    let falls = if balls.is_empty() { PIECE_FALLS } else { BALL_FALLS };
    let mut starts = lies.iter().copied().chain(core::iter::once(falls));
    let stands = |[across, down, _]: Lies| [FOOT[0] + SHARE * across, FOOT[1] + SHARE * down];
    for (piece, lies) in pieces.iter().zip(starts.by_ref()) {
        scene = scene
            .instance_spec(
                piece
                    .free(stands(lies), SHARE)
                    .pose(PartState { rotate: lies[2], ..PartState::default() })
                    .mechanics(Mechanics::default()),
            )
            .step("release", &[piece.id], 0.0, 0.0, Params::new());
    }
    for (&id, lies) in balls.iter().zip(starts) {
        let steel = Mechanics::default().density(STEEL);
        scene = scene.instance_spec(ball(id, stands(lies), lies[2], steel)).step(
            "release",
            &[id],
            0.0,
            0.0,
            Params::new(),
        );
    }
    let foot = stage.reach("drop", "vial", ["origin", "foot"])?;
    let played = scene.build()?.output;
    let left = played.exit_state();
    let names = pieces.iter().map(|piece| piece.id).chain(balls.iter().copied());
    Ok(names.map(|name| left_in(left, name, foot)).collect())
}

impl Dropped {
    /// Returns how the pieces and the balls lie once all are in the vial.
    pub(super) fn settled(&self) -> (&[Lies], &[Lies]) {
        let [.., all] = &self.balls;
        all.split_at(self.pieces.len())
    }

    /// Drops the pieces of the sample of `stage` and then the balls into the
    /// vial, one after the other, and returns how they lie.
    ///
    /// # Errors
    /// [`BuildError`] when the stage lacks a drawing or an animation, or what
    /// fills a key lacks what the vial uses of it.
    pub(super) fn played(stage: Stage<'_>) -> Result<Self, BuildError> {
        let pieces = stage.pieces();
        let mut lies = Vec::new();
        for count in 1..=pieces.len() {
            lies = fallen(stage, &pieces[..count], &[], &lies)?;
        }
        let first = fallen(stage, &pieces, &BALLS[..1], &lies)?;
        let second = fallen(stage, &pieces, &BALLS[..2], &first)?;
        let third = fallen(stage, &pieces, &BALLS, &second)?;
        Ok(Self { pieces: lies, balls: [first, second, third] })
    }
}
