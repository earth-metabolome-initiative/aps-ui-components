//! What the scenes of a scan share, the brackets of the scanner around a code
//! and the line that goes down it.

use svgoat::{InstanceSpec, Params, SceneBuilder};

/// The line of the scanner, and its brackets clockwise from the top left
/// corner of the code.
const PARTS: [&str; 5] = ["beam", "bracket-0", "bracket-1", "bracket-2", "bracket-3"];

/// A scanner, by the code it reads.
pub(super) struct Scanner {
    /// Left, top, right and bottom of the brackets around the code.
    pub(super) code: [f64; 4],
    /// The drawing of a bracket.
    pub(super) bracket: &'static str,
    /// The drawing of the line, and its scale.
    pub(super) line: (&'static str, f64),
    /// Units between the brackets and the two ends of the way of the line.
    pub(super) margin: f64,
}

impl Scanner {
    /// Adds the brackets and the line over what the scene holds.
    pub(super) fn placed<'a>(&self, mut scene: SceneBuilder<'a>) -> SceneBuilder<'a> {
        let [left, top, right, bottom] = self.code;
        let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
        let [line, brackets @ ..] = PARTS;
        for (bracket, corner) in brackets.into_iter().zip(corners) {
            scene = scene.instance(bracket, self.bracket, corner);
        }
        let (drawing, scale) = self.line;
        scene.instance_spec(
            InstanceSpec::new(line, drawing, [f64::midpoint(left, right), top + self.margin])
                .scale(scale),
        )
    }

    /// Adds the step that reads the code between the seconds `start` and
    /// `end`.
    pub(super) fn reads<'a>(
        &self,
        scene: SceneBuilder<'a>,
        start: f64,
        end: f64,
    ) -> SceneBuilder<'a> {
        let [_, top, _, bottom] = self.code;
        scene.step(
            "read-code",
            &PARTS,
            start,
            end,
            Params::new().with("travel", bottom - top - 2.0 * self.margin),
        )
    }
}
