//! What the scenes of a freezer share, the freezer with its door, the box
//! that goes on its shelf and the scanner on its display.

use core::time::Duration;

use svgoat::{InstanceSpec, Registry, SceneBuilder, Theme, state::PartState};

use super::{FRAME, Sample, cold::jolted, reading::read_out, scanner::Scanner};
use crate::displays::{Celsius, Displays};

/// A freezer, by the box it keeps.
pub(super) struct Freezer {
    /// Its drawing.
    drawing: &'static str,
    /// The drawing of the box on its shelf.
    keeps: &'static str,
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
    Freezer {
        drawing: "freezer",
        keeps: "packed-box",
        state: Some(sample.state()),
        shelf: [88.0, 82.5],
        share: 0.4167,
        sized: true,
        temperature: |displays| displays.freezer,
    }
}
/// The deep freezer that keeps the box of vials.
pub(super) const EXTRACTS: Freezer = Freezer {
    drawing: "deep-freezer",
    keeps: "shut-vial-box",
    state: None,
    shelf: [88.0, 102.08],
    share: 1.0,
    sized: false,
    temperature: |displays| displays.deep_freezer,
};

/// The deep freezer with the box of vials as `extract-store` leaves it, shown
/// small, which a camera closes in on.
pub(super) const STOWED: Freezer = Freezer {
    drawing: "deep-freezer",
    keeps: "packed-vial-box",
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
        registry: &'a Registry,
        theme: &'a Theme,
    ) -> SceneBuilder<'a> {
        let kept = InstanceSpec::new("box", self.keeps, self.shelf).pose(PartState {
            translate_x: waiting[0],
            translate_y: waiting[1],
            scale_x: self.share,
            scale_y: self.share,
            ..PartState::default()
        });
        let kept = match self.state {
            Some(state) => kept.state(state),
            None => kept,
        };
        let scene = SceneBuilder::new(name, FRAME, length, registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .instance("freezer", self.drawing, STANDS)
            .instance_spec(if self.sized { kept.strokes_follow_size() } else { kept })
            .instance_spec(
                InstanceSpec::new("door", "freezer-door", DOOR)
                    .pose(PartState { scale_x: width, ..PartState::default() }),
            );
        SCANNER.placed(scene)
    }

    /// Adds the reading of the temperature from `displays` on the display.
    pub(super) fn shows<'a>(
        &self,
        scene: SceneBuilder<'a>,
        displays: Displays,
        registry: &Registry,
    ) -> SceneBuilder<'a> {
        read_out(scene, "reading", (self.temperature)(displays), ("freezer", "reading"), registry)
    }
}

/// Adds the steps by which the freezer, the box and the door give by `by`
/// units across at the second `struck`, and come back.
pub(super) fn shaken(scene: SceneBuilder<'_>, struck: f64, by: f64) -> SceneBuilder<'_> {
    jolted(scene, &["freezer", "box", "door"], struck, [by, 0.0])
}
