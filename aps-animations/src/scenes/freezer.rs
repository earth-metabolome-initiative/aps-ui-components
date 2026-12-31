//! What the scenes of a freezer share, the freezer with its door, the box
//! that goes on its shelf and the scanner on its display.

use core::time::Duration;

use svgoat::{AnchorPoint, BuildError, InstanceSpec, Placeholder, SceneBuilder, state::PartState};

use super::{Sample, Stage, capped_tube, cold::jolted, reading::read_out, scanner::Scanner, stage};
use crate::displays::{Celsius, Displays};

/// The box a freezer keeps.
enum Kept {
    /// The box of tubes, shut over the tube of a sample.
    Tubes(Sample),
    /// The box of vials, small and whole in the drawing `drawing`, its lines
    /// following the size it is shown at where `sized`.
    Vials {
        /// The drawing.
        drawing: &'static str,
        /// Whether the lines follow the size.
        sized: bool,
    },
}

/// A freezer, by the box it keeps.
pub(super) struct Freezer {
    /// Its key in the cast.
    key: &'static str,
    /// The box on its shelf.
    keeps: Kept,
    /// Units from the shelf up to the middle of the box.
    rise: f64,
    /// Size of the box there against its drawing.
    share: f64,
    /// The temperature its display reads.
    temperature: fn(Displays) -> Celsius,
}

/// Returns the freezer that keeps the box of tubes, which shows the tube of
/// `sample`.
pub(super) const fn samples(sample: Sample) -> Freezer {
    Freezer {
        key: "freezer",
        keeps: Kept::Tubes(sample),
        rise: 27.5,
        share: 0.4167,
        temperature: |displays| displays.freezer,
    }
}
/// The deep freezer that keeps the box of vials.
pub(super) const EXTRACTS: Freezer = Freezer {
    key: "deep-freezer",
    keeps: Kept::Vials { drawing: "shut-vial-box", sized: false },
    rise: 7.92,
    share: 1.0,
    temperature: |displays| displays.deep_freezer,
};

/// The deep freezer with the box of vials as `extract-store` leaves it, shown
/// small, which a camera closes in on.
pub(super) const STOWED: Freezer = Freezer {
    key: "deep-freezer",
    keeps: Kept::Vials { drawing: "packed-vial-box", sized: true },
    rise: 7.92,
    share: 0.18,
    temperature: |displays| displays.deep_freezer,
};

/// The size of the box of tubes against its drawing where a scene shows it
/// close, which the lines of the box are drawn for.
const BOX_SHARE: f64 = 1.2;
/// Where the middle of the tube lies from the floor of the box, and the size
/// of the tube against that of the box.
const LAID: ([f64; 2], f64) = ([14.75, -16.0833], 0.4);
/// Where a freezer stands.
const STANDS: [f64; 2] = [26.0, 22.0];
/// Units outside the code plate of a freezer that the brackets of the scanner
/// stand at.
const AROUND: f64 = 9.0;
/// Seconds between which the scanner reads the code.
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

    /// Returns the scanner on the code of the freezer, for the scene `name`.
    ///
    /// # Errors
    /// [`BuildError`] when what fills the key of the freezer lacks the corners
    /// of its code plate.
    pub(super) fn scanner(&self, name: &str, stage: Stage<'_>) -> Result<Scanner, BuildError> {
        let plate = stage.plate(name, self.key, "origin", (STANDS, 1.0))?;
        let scanner = Scanner {
            code: [0.0; 4],
            bracket: ("fine-bracket", 1.0),
            line: ("scan-bar", 1.0),
            margin: 7.0,
        };
        Ok(scanner.around(plate, AROUND))
    }

    /// Returns the scene `name` of `length` with the freezer, its box at the
    /// offset `waiting` from its place on the shelf and the door at `width` of
    /// its drawing.
    pub(super) fn staged<'a>(
        &self,
        name: &str,
        length: Duration,
        waiting: [f64; 2],
        width: f64,
        stage: Stage<'a>,
    ) -> SceneBuilder<'a> {
        let stands = AnchorPoint::new("freezer", "shelf").by([0.0, -self.rise]);
        let kept = match self.keeps {
            Kept::Tubes(_) => {
                InstanceSpec::placeholder("box", "transport-box", stands)
                    .scale(BOX_SHARE)
                    .strokes_follow_size()
                    .part_role("wall", "accent")
                    .part_role("lid", "accent")
            }
            Kept::Vials { drawing, sized } => {
                let whole = stage::fitted(
                    &["vial-box"],
                    drawing,
                    &["vial-box-empty"],
                    "The box is drawn small and whole on the shelf.",
                );
                let drawn = InstanceSpec::redraw("box", whole, stands);
                if sized { drawn.strokes_follow_size() } else { drawn }
            }
        }
        .pose(PartState {
            translate_x: waiting[0],
            translate_y: waiting[1],
            scale_x: self.share,
            scale_y: self.share,
            ..PartState::default()
        });
        let scene = stage
            .scene(name, length)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .placeholder("freezer", Placeholder::new(self.key).part("body"), STANDS)
            .instance_spec(kept);
        match self.keeps {
            Kept::Tubes(sample) => packed(scene, sample),
            Kept::Vials { .. } => scene,
        }
        .instance_spec(
            InstanceSpec::placeholder(
                "door",
                Placeholder::new(self.key).part("door"),
                AnchorPoint::new("freezer", "hinge"),
            )
            .pose(PartState { scale_x: width, ..PartState::default() }),
        )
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

/// Adds what the shut box `box` holds and shows, the tube of `sample` lying on
/// its floor and the code plate on its face.
fn packed(scene: SceneBuilder<'_>, sample: Sample) -> SceneBuilder<'_> {
    scene
        .instance_spec(
            capped_tube(LAID.0)
                .inside("box")
                .scale(LAID.1)
                .pose(PartState { rotate: 90.0, ..PartState::default() }),
        )
        .instance_spec(sample.held(sample.collected()))
        .instance_spec(
            stage::box_plate([0.0, 0.0]).attach("box", "code-start").strokes_follow_size(),
        )
}

/// Adds the steps by which the freezer, the box and the door give by `by`
/// units across at the second `struck`, and come back.
pub(super) fn shaken(scene: SceneBuilder<'_>, struck: f64, by: f64) -> SceneBuilder<'_> {
    jolted(scene, &["freezer", "box", "door"], struck, [by, 0.0])
}
