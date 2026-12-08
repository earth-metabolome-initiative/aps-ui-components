//! What the scenes of a scan share, the brackets of the scanner around a code
//! and the line that goes down it, and the frame that shows a tube whole.

use svgoat::{InstanceSpec, Params, SceneBuilder};

/// The line of the scanner, and its brackets clockwise from the top left
/// corner of the code.
const PARTS: [&str; 5] = ["beam", "bracket-0", "bracket-1", "bracket-2", "bracket-3"];
/// Units outside its place, along both axes, that a bracket at the size of its
/// drawing closes from.
const OPEN: f64 = 3.0;
/// The middle of the frame that shows a tube whole.
const MIDDLE: [f64; 2] = [120.0, 120.0];
/// Units from the middle of a tube down to what a camera on it centres on.
const FOCUS: f64 = 1.0;
/// Where the check of a tube stands in the frame that shows the tube whole,
/// and its scale.
pub(super) const CHECK: ([f64; 2], f64) = ([186.0, 44.0], 0.75);

/// A scanner, by the code it reads.
pub(super) struct Scanner {
    /// Left, top, right and bottom of the brackets around the code.
    pub(super) code: [f64; 4],
    /// The drawing of a bracket, and its scale.
    pub(super) bracket: (&'static str, f64),
    /// The drawing of the line, and its scale.
    pub(super) line: (&'static str, f64),
    /// Units between the brackets and the two ends of the way of the line.
    pub(super) margin: f64,
}

impl Scanner {
    /// The scanner on the code of a tube, in the frame that shows the tube
    /// whole.
    pub(super) const TUBE: Self = Self {
        code: [62.0, 66.0, 178.0, 112.0],
        bracket: ("scan-bracket", 1.0),
        line: ("scan-line", 1.0),
        margin: 6.0,
    };

    /// Adds the brackets and the line over what the scene holds.
    pub(super) fn placed<'a>(&self, mut scene: SceneBuilder<'a>) -> SceneBuilder<'a> {
        let [left, top, right, bottom] = self.code;
        let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
        let [line, brackets @ ..] = PARTS;
        let (drawing, scale) = self.bracket;
        for (bracket, corner) in brackets.into_iter().zip(corners) {
            scene = scene.instance_spec(InstanceSpec::new(bracket, drawing, corner).scale(scale));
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
            Params::new()
                .with("travel", bottom - top - 2.0 * self.margin)
                .with("open", OPEN * self.bracket.1),
        )
    }
}

/// The frame that shows a tube whole, as a camera shows it in a scene once it
/// has closed in on the tube.
pub(super) struct Close {
    /// The place of the scene in the middle of the frame.
    middle: [f64; 2],
    /// The size of the tube in the scene against its drawing.
    share: f64,
}

impl Close {
    /// Returns the frame around a tube whose middle stands at `stands`, at
    /// `share` of its drawing.
    pub(super) const fn on(stands: [f64; 2], share: f64) -> Self {
        Self { middle: [stands[0], stands[1] + share * FOCUS], share }
    }

    /// Returns where a place of the frame lies in the scene.
    const fn place(&self, [across, down]: [f64; 2]) -> [f64; 2] {
        [
            self.middle[0] + self.share * (across - MIDDLE[0]),
            self.middle[1] + self.share * (down - MIDDLE[1]),
        ]
    }

    /// Returns how many times closer the camera stands once it has closed in.
    pub(super) const fn zoom(&self) -> f64 {
        1.0 / self.share
    }

    /// Returns the scanner on the code of the tube.
    pub(super) const fn scanner(&self) -> Scanner {
        let Scanner { code: [left, top, right, bottom], bracket, line, margin } = Scanner::TUBE;
        let ([left, top], [right, bottom]) = (self.place([left, top]), self.place([right, bottom]));
        Scanner {
            code: [left, top, right, bottom],
            bracket: (bracket.0, self.share * bracket.1),
            line: (line.0, self.share * line.1),
            margin: self.share * margin,
        }
    }

    /// Returns where the check of the tube stands, and its scale.
    pub(super) const fn check(&self) -> ([f64; 2], f64) {
        (self.place(CHECK.0), self.share * CHECK.1)
    }
}
