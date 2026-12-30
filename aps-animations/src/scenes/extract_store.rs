//! The scene of the extract vial set in its box.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
};

use super::{
    FRAME, GLIDE, GRAVITY, SWAY, Sample,
    balance::{self, LOADED},
    dry_ice::DIP,
    extract_take,
    extract_weigh::{GIVEN, OVER, PANNED, RAISED, WEIGHED},
    scanner::Scanner,
    sized,
    vial::SHARE,
};

/// Units across from the close shot of the balance to the frame of the box,
/// far enough for neither frame to show what the other holds.
const APART: f64 = 260.0;
/// Where the corner of the frame stands that shows the vial above the rack,
/// as far above the close shot of the balance as `extract-weigh` shows it.
const ABOVE: [f64; 2] = [0.0, -RAISED];
/// Where the corner of the frame of the box stands, level with the frame
/// that shows the vial above the rack.
const BOX: [f64; 2] = [APART, -RAISED];
/// Where the first place of the box stands from the corner of its frame.
const FIRST: [f64; 2] = [39.0, 40.0];
/// Where the middle of the box stands, seen from above and from its front.
const MIDDLE: [f64; 2] = [BOX[0] + 120.0, BOX[1] + 120.0];
/// Units of its drawing from the foot of the vial up to the middle of its
/// body, the line it thins to as it turns.
const WAIST: f64 = 49.5;
/// Where the vial turns from its side to its cap, from the corner of the
/// frame of the box, the middle of its body as it waits above the rack.
const TURNS: [f64; 2] = [WEIGHED[0] - BOX[0], WEIGHED[1] - OVER - SHARE * WAIST - BOX[1]];
/// The size of the vial seen from above as near as it shows from its side,
/// against its size in its place, the width of its cap from its side over
/// the width of its cap from above.
const NEAR: f64 = SHARE * 64.0 / 14.0;
/// The size of the vial seen from above over its place, against its size in
/// it.
const LIFTED: f64 = 1.5;
/// The size of the mark at the height of its beat, against its drawing.
const BEAT: f64 = 1.3;
/// Offset from its seat at which the lid waits, and the degrees it is turned
/// by until it comes down.
const LID_AWAY: ([f64; 2], f64) = ([95.0, -160.0], -6.0);
/// Offset from its seat at which the lid hovers.
const LID_OVER: [f64; 2] = [8.0, -44.0];
/// The size of the box seen from its front against its drawing, the width of
/// the box seen from above over the width of its lid, so the box keeps its
/// width as it turns.
pub(super) const WIDE: f64 = 228.0 / 188.0;
/// Where the middle of the code plate stands from the middle of the box seen
/// from its front, and units from there out to the brackets of the scanner,
/// which stand 9 units clear of the plate.
const PLATE: ([f64; 2], f64) = ([0.0, 18.0 * WIDE], 12.0 * WIDE + 9.0);
/// The scanner on the code plate of the box.
const SCANNER: Scanner = {
    let ([across, down], reach) = PLATE;
    let middle = [MIDDLE[0] + across, MIDDLE[1] + down];
    Scanner {
        code: [middle[0] - reach, middle[1] - reach, middle[0] + reach, middle[1] + reach],
        bracket: ("fine-bracket", 1.0),
        line: ("scan-bar", 1.0),
        margin: 7.0,
    }
};
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([BOX[0] + 214.0, BOX[1] + 40.0], 0.75);

/// Seconds between which the vial rises out of the rack, the camera with it.
const RISING: (f64, f64) = (0.4, 0.9);
/// Seconds between which the vial turns from its side to its cap.
const TURNING: (f64, f64) = (0.95, 1.25);
/// Seconds between which the vial is carried to over its place, the camera
/// on its way to the box.
const CARRYING: (f64, f64) = (1.3, 2.1);
/// Seconds at which the mark of the place shows, has popped, is at the
/// height of its beat and is back at its size.
const MARKING: [f64; 4] = [1.5, 1.82, 2.0, 2.2];
/// Seconds between which the vial comes down into its place.
const LANDING: (f64, f64) = (2.15, 2.4);
/// Seconds between which the box turns from its top to its front.
const VIEWING: (f64, f64) = (2.85, 3.25);
/// Seconds between which the lid shows, comes down and the box has given
/// under it.
const SEATING: (f64, f64) = (3.3, 4.5);
/// Seconds between which the scanner reads the code of the box.
const READING: (f64, f64) = (4.65, 6.1);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (6.2, 6.52);

/// Adds the box seen from above with the mark of its first place and the
/// vial seen from above, which ride it, the vial where it turns and as near
/// as it shows from its side, and the box seen from its front with its lid.
fn boxed(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    scene
        .instance("box", "vial-box-empty", BOX)
        .instance_spec(InstanceSpec::new("mark", "place-mark", FIRST).attach("box", "origin"))
        .instance_spec(
            InstanceSpec::new("top", "extract-top", TURNS).attach("box", "origin").scale(NEAR),
        )
        .instance_spec(
            InstanceSpec::new("front", "vial-box-body", MIDDLE).scale(WIDE).strokes_follow_size(),
        )
        .instance_spec(
            InstanceSpec::new("lid", "vial-box-lid", MIDDLE).scale(WIDE).strokes_follow_size(),
        )
}

/// Adds the steps by which the vial rises out of the rack on the pan, the
/// camera with it as far as shows the vial whole, and turns from its side to
/// its cap. The pan springs up as the vial leaves the rack and comes back to
/// where it rests, while the display swings and settles.
fn turned(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let scene = scene
        .step(
            "tween",
            &["extract-vial"],
            RISING.0,
            RISING.1,
            Params::new().with("translate", [0.0, -OVER]).with("easing", SWAY),
        )
        .step("camera", &["above"], RISING.0, RISING.1, Params::new().with("easing", GLIDE))
        .step("flip", &["extract-vial", "top"], TURNING.0, TURNING.1, Params::new());
    balance::lightened(scene, &["rack"], LOADED, RISING.0)
}

/// Adds the steps by which the vial seen from above is carried to over the
/// first place of the box while the camera travels to the box, the mark of
/// the place pops and beats, and the vial comes down into the place.
fn placed(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [pops, popped, beats, back] = MARKING;
    let scene = scene
        .step("camera", &["box"], CARRYING.0, CARRYING.1, Params::new().with("easing", GLIDE))
        .step(
            "tween",
            &["top"],
            CARRYING.0,
            CARRYING.1,
            Params::new()
                .with("translate", [FIRST[0] - TURNS[0], FIRST[1] - TURNS[1]])
                .with("scale", [LIFTED / NEAR, LIFTED / NEAR])
                .with("easing", GLIDE),
        )
        .step("pop", &["mark"], pops, popped, Params::new());
    let scene = sized(scene, "mark", (popped, beats), [1.0, BEAT], SWAY);
    let scene = sized(scene, "mark", (beats, back), [BEAT, 1.0], SWAY);
    sized(scene, "top", LANDING, [LIFTED, 1.0], GRAVITY)
}

/// Composes the scene of the extract vial set in its box. The camera opens
/// on the balance as `extract-weigh` leaves it, the shut vial hung in the
/// rack on the pan. The vial rises out of the rack, the camera with it, and
/// turns from its side to its cap. The camera travels to the open box seen
/// from above and the vial with it, to over the first place, whose mark pops
/// and beats, and the vial comes down into the place. The box turns from its
/// top to its front, the lid comes in from the top right and comes down
/// level onto the body, which gives under it, the scanner reads the code on
/// the front of the box and the check confirms.
///
/// The mark and the vial seen from above ride the box, which takes them
/// along as it turns.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `balance-pan`, `balance`,
/// `balance-level`, `balance-wave`, `extract-vial`, `extract-cap`,
/// `extract-strap`, `pan-rack`, `frame`, `vial-box-empty`, `place-mark`,
/// `extract-top`, `vial-box-body`, `vial-box-lid`, `fine-bracket`,
/// `scan-bar` and `check`. The theme holds the role `bloom`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn extract_store(
    registry: &Registry,
    theme: &Theme,
    sample: Sample,
) -> Result<Built<StandardScene>, BuildError> {
    let scene =
        SceneBuilder::new("extract-store", FRAME, Duration::from_millis(7020), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .camera("balance", 1.0);
    let scene =
        extract_take::capped(balance::weighing(scene, LOADED), sample, WEIGHED, GIVEN, true)
            .instance("rack", "pan-rack", PANNED)
            .instance("above", "frame", ABOVE);
    let scene = SCANNER
        .placed(boxed(scene))
        .instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1));
    let scene = placed(turned(scene))
        .step("flip", &["box", "front"], VIEWING.0, VIEWING.1, Params::new())
        .step(
            "seat",
            &["lid", "front"],
            SEATING.0,
            SEATING.1,
            Params::new()
                .with("from", LID_AWAY.0)
                .with("hover", LID_OVER)
                .with("turn", LID_AWAY.1)
                .with("give", DIP),
        );
    SCANNER
        .reads(scene, READING.0, READING.1)
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
