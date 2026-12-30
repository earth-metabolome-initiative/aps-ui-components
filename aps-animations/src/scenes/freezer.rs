//! What the scenes of a freezer share, the freezer with its door, the box
//! that goes on its shelf and the scanner on its display.

use core::time::Duration;

use svgoat::{InstanceSpec, Placeholder, SceneBuilder, state::PartState};

use super::{Sample, Stage, cold::jolted, reading::read_out, scanner::Scanner, stage};
use crate::displays::{Celsius, Displays};

/// A freezer, by the box it keeps.
pub(super) struct Freezer {
    /// Its key in the cast.
    key: &'static str,
    /// The drawing of the box on its shelf with what the box holds.
    keeps: &'static str,
    /// The keys of what that drawing stands for.
    of: &'static [&'static str],
    /// The drawings of those that it is true of.
    fits: &'static [&'static str],
    /// The state of that drawing.
    state: Option<&'static str>,
    /// Where the box stands on the shelf.
    shelf: [f64; 2],
    /// Size of the box there against its drawing.
    share: f64,
    /// Whether the lines of the box follow the size it is shown at.
    sized: bool,
    /// The temperature its display reads.
    temperature: fn(Displays) -> Celsius,
}

/// Returns the freezer that keeps the box of tubes, which shows the tube of
/// `sample`.
pub(super) const fn samples(sample: Sample) -> Freezer {
    let (of, fits): (&[_], &[_]) = match sample {
        Sample::Filter => (&["transport-box", "container", "wrap"], &["box", "tube", "filter"]),
        Sample::Insect => (&["transport-box", "container", "sample"], &["box", "tube", "insect"]),
    };
    Freezer {
        key: "freezer",
        keeps: "packed-box",
        of,
        fits,
        state: Some(sample.state()),
        shelf: [88.0, 82.5],
        share: 0.4167,
        sized: true,
        temperature: |displays| displays.freezer,
    }
}
/// The deep freezer that keeps the box of vials.
pub(super) const EXTRACTS: Freezer = Freezer {
    key: "deep-freezer",
    keeps: "shut-vial-box",
    of: &["vial-box"],
    fits: &["vial-box-empty"],
    state: None,
    shelf: [88.0, 102.08],
    share: 1.0,
    sized: false,
    temperature: |displays| displays.deep_freezer,
};

/// The deep freezer with the box of vials as `extract-store` leaves it, shown
/// small, which a camera closes in on.
pub(super) const STOWED: Freezer = Freezer {
    key: "deep-freezer",
    keeps: "packed-vial-box",
    of: &["vial-box"],
    fits: &["vial-box-empty"],
    state: None,
    shelf: [88.0, 102.08],
    share: 0.18,
    sized: true,
    temperature: |displays| displays.deep_freezer,
};

/// Where a freezer stands.
const STANDS: [f64; 2] = [26.0, 22.0];
/// Where the hinge of the door stands.
const DOOR: [f64; 2] = [26.0, 50.0];
/// The scanner on the display of a freezer.
pub(super) const SCANNER: Scanner = Scanner {
    code: [29.0, 177.0, 71.0, 219.0],
    bracket: ("fine-bracket", 1.0),
    line: ("scan-bar", 1.0),
    margin: 7.0,
};
/// Seconds between which the scanner reads the display.
pub(super) const READING: (f64, f64) = (0.5, 1.95);
/// Offset from its place in the freezer at which the box stands outside it.
pub(super) const AWAY: [f64; 2] = [108.0, -4.0];
/// Width of the open door against its drawing, seen from behind, where it
/// rests and at the far end of its swing.
pub(super) const OPEN: (f64, f64) = (-0.11, -0.2);

impl Freezer {
    /// Returns the size at which a camera shows the box as large as its
    /// drawing.
    pub(super) const fn close(&self) -> f64 {
        1.0 / self.share
    }

    /// Returns the scene `name` of `length` with the freezer, its box at the
    /// offset `waiting` from its place on the shelf, the door at `width` of
    /// its drawing and the scanner.
    pub(super) fn staged<'a>(
        &self,
        name: &str,
        length: Duration,
        waiting: [f64; 2],
        width: f64,
        stage: Stage<'a>,
    ) -> SceneBuilder<'a> {
        let kept = InstanceSpec::redraw(
            "box",
            stage::fitted(
                self.of,
                self.keeps,
                self.fits,
                "The box is drawn small and whole on the shelf.",
            ),
            self.shelf,
        )
        .pose(PartState {
            translate_x: waiting[0],
            translate_y: waiting[1],
            scale_x: self.share,
            scale_y: self.share,
            ..PartState::default()
        });
        let kept = match self.state {
            Some(drawn) => kept.state(drawn),
            None => kept,
        };
        let scene = stage
            .scene(name, length)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .placeholder("freezer", self.key, STANDS)
            .instance_spec(if self.sized { kept.strokes_follow_size() } else { kept })
            .instance_spec(
                InstanceSpec::placeholder("door", Placeholder::new(self.key).view("door"), DOOR)
                    .pose(PartState { scale_x: width, ..PartState::default() }),
            );
        SCANNER.placed(scene)
    }

    /// Adds the reading of the temperature from `displays` on the display.
    pub(super) fn shows<'a>(
        &self,
        scene: SceneBuilder<'a>,
        displays: Displays,
        stage: Stage<'_>,
    ) -> SceneBuilder<'a> {
        read_out(scene, "reading", (self.temperature)(displays), ("freezer", "reading"), stage)
    }
}

/// Adds the steps by which the freezer, the box and the door give by `by`
/// units across at the second `struck`, and come back.
pub(super) fn shaken(scene: SceneBuilder<'_>, struck: f64, by: f64) -> SceneBuilder<'_> {
    jolted(scene, &["freezer", "box", "door"], struck, [by, 0.0])
}
