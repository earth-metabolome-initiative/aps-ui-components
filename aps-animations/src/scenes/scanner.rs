//! What the scenes of a scan share, the brackets of the scanner around a code
//! and the line that goes down it, and the scan of the code of a tube.

use svgoat::{InstanceSpec, Params, SceneBuilder};

use super::{GLIDE, after};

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
/// The scanner on the code of a tube, in the frame that shows the tube whole.
pub(super) const TUBE: Scanner = Scanner {
    code: [62.0, 66.0, 178.0, 112.0],
    bracket: ("scan-bracket", 1.0),
    line: ("scan-line", 1.0),
    margin: 6.0,
};
/// Where the check of a tube stands in the frame that shows the tube whole,
/// and its scale.
const CHECK: ([f64; 2], f64) = ([186.0, 44.0], 0.75);
/// Seconds between which a camera closes in on a tube.
const CLOSING: (f64, f64) = (2.15, 2.85);
/// Seconds between which the scanner of a tube reads its code.
const READING: (f64, f64) = (2.9, 4.35);
/// Seconds between which the check of a tube pops.
const CONFIRMING: (f64, f64) = (4.4, 4.72);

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
    /// Returns the scanner on a code plate whose top left and bottom right
    /// corners stand at `corners`, its brackets `out` units outside the plate.
    pub(super) const fn around(
        self,
        [[left, top], [right, bottom]]: [[f64; 2]; 2],
        out: f64,
    ) -> Self {
        Self { code: [left - out, top - out, right + out, bottom + out], ..self }
    }

    /// Returns the scanner the offset `by` from where it is.
    pub(super) const fn shifted(self, [across, down]: [f64; 2]) -> Self {
        let [left, top, right, bottom] = self.code;
        Self { code: [left + across, top + down, right + across, bottom + down], ..self }
    }

    /// Adds the brackets and the line over what the scene holds.
    pub(super) fn placed<'a>(&self, mut scene: SceneBuilder<'a>) -> SceneBuilder<'a> {
        let [left, top, right, bottom] = self.code;
        let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
        let [line, brackets @ ..] = PARTS;
        let (drawing, scale) = self.bracket;
        for (bracket, corner) in brackets.into_iter().zip(corners) {
            scene = scene.instance_spec(InstanceSpec::scene(bracket, drawing, corner).scale(scale));
        }
        let (drawing, scale) = self.line;
        scene.instance_spec(
            InstanceSpec::scene(line, drawing, [f64::midpoint(left, right), top + self.margin])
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

/// The frame that shows a tube whole for the scan of its code, by where a
/// scene holds it.
pub(super) struct Framing {
    /// The place of the scene in the middle of the frame.
    middle: [f64; 2],
    /// The size of the tube in the scene against its drawing.
    share: f64,
}

impl Framing {
    /// The frame of a scene that shows the tube whole itself.
    pub(super) const WHOLE: Self = Self { middle: MIDDLE, share: 1.0 };

    /// Returns the frame a camera shows once it has closed in on a tube whose
    /// middle stands at `stands`, at `share` of its drawing.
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

    /// Returns the scanner on the code of the tube.
    const fn scanner(&self) -> Scanner {
        let Scanner { code: [left, top, right, bottom], bracket, line, margin } = TUBE;
        let ([left, top], [right, bottom]) = (self.place([left, top]), self.place([right, bottom]));
        Scanner {
            code: [left, top, right, bottom],
            bracket: (bracket.0, self.share * bracket.1),
            line: (line.0, self.share * line.1),
            margin: self.share * margin,
        }
    }

    /// Adds the scanner of the tube and its check over what the scene holds.
    pub(super) fn placed<'a>(&self, scene: SceneBuilder<'a>) -> SceneBuilder<'a> {
        self.scanner().placed(scene).instance_spec(
            InstanceSpec::scene("check", "check", self.place(CHECK.0)).scale(self.share * CHECK.1),
        )
    }

    /// Adds the steps by which the scanner reads the code of the tube and the
    /// check confirms it.
    pub(super) fn confirms<'a>(&self, scene: SceneBuilder<'a>) -> SceneBuilder<'a> {
        self.confirms_after(scene, 0.0)
    }

    /// Adds the steps of [`Self::confirms`], each `later` seconds after it has
    /// them.
    pub(super) fn confirms_after<'a>(
        &self,
        scene: SceneBuilder<'a>,
        later: f64,
    ) -> SceneBuilder<'a> {
        let [reads, read, pops, popped] =
            [READING.0, READING.1, CONFIRMING.0, CONFIRMING.1].map(|beat| after(beat, later));
        self.scanner().reads(scene, reads, read).step(
            "pop",
            &["check"],
            pops,
            popped,
            Params::new(),
        )
    }

    /// Adds the steps by which the camera closes in on the tube `tube`, the
    /// scanner reads its code and the check confirms it.
    pub(super) fn closes<'a>(&self, scene: SceneBuilder<'a>) -> SceneBuilder<'a> {
        self.confirms(scene.step(
            "camera",
            &["tube"],
            CLOSING.0,
            CLOSING.1,
            Params::new().with("zoom", 1.0 / self.share).with("easing", GLIDE),
        ))
    }
}
