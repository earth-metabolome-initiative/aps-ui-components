//! What the scenes of the balance share, the balance with its pan and the two
//! lines of its display, and the give of the pan under what lands on it.

use svgoat::{InstanceSpec, Params, Placeholder, SceneBuilder, state::PartState};

use super::{TUBE_MOUTH, scanner::Scanner};

/// Where the top of the empty pan stands.
pub(super) const PAN: [f64; 2] = [120.0, 144.0];
/// Where the base of the balance stands.
const BASE: [f64; 2] = [44.0, 166.0];
/// Where the lines of the display start.
const DISPLAY: [f64; 2] = [60.0, 193.0];
/// Units down from where it stands empty that the pan gives by under what
/// lands on it, is at once it has come back the most and rests at under a
/// load.
const GIVING: [f64; 3] = [6.0, 1.0, 3.0];
/// Units down from where it stands empty that the pan rests at under a load.
pub(super) const LOADED: f64 = GIVING[2];
/// Units down from where it rests under a load that the pan springs to once
/// the load is lifted off, is at once it has come back the most and stands at
/// empty.
const SPRINGING: [f64; 3] = [-4.0, -2.5, -LOADED];
/// Seconds the pan takes to settle under what lands on it.
const SETTLING: f64 = 0.55;
/// Units across from the pan to the place beside the balance, which a camera
/// travels by with what is carried between the two.
pub(super) const BESIDE: f64 = 200.0;
/// Units above where it rests on the pan that a packet hovers at.
pub(super) const HOVER: f64 = 14.0;
/// Degrees a packet leans by on its way between the pan and the place beside
/// the balance.
pub(super) const LEAN: f64 = 10.0;
/// Where the check of a scene that weighs stands, and its scale.
pub(super) const CHECK: ([f64; 2], f64) = ([214.0, 40.0], 0.75);
/// Where the mouth of the tube stands beside the balance, the place it has in
/// the frame that shows it whole, beside the balance.
pub(super) const TUBE: [f64; 2] = [TUBE_MOUTH[0] + BESIDE, TUBE_MOUTH[1]];
/// The scanner on the code of the balance. Its line reaches to 4 units from
/// the brackets, as the one of the freezer does around a code 2 units
/// narrower.
pub(super) const SCANNER: Scanner = Scanner {
    code: [155.0, 171.0, 199.0, 215.0],
    bracket: ("fine-bracket", 1.0),
    line: ("scan-bar", 18.0 / 17.0),
    margin: 7.0,
};

/// Adds the pan `down` units under where it stands empty, the base, the level
/// line of the display and `wave`, its line that swings.
fn staged(scene: SceneBuilder<'_>, down: f64, wave: InstanceSpec) -> SceneBuilder<'_> {
    scene
        .placeholder("pan", Placeholder::new("balance").part("pan"), [PAN[0], PAN[1] + down])
        .placeholder("balance", Placeholder::new("balance").part("body"), BASE)
        .placeholder("level", Placeholder::new("balance").part("level"), DISPLAY)
        .instance_spec(wave)
}

/// Adds the balance of a scene that weighs, its pan `down` units under where
/// it stands empty. A `weigh` step holds the line that swings flat until it
/// plays.
pub(super) fn weighing(scene: SceneBuilder<'_>, down: f64) -> SceneBuilder<'_> {
    staged(
        scene,
        down,
        InstanceSpec::placeholder("wave", Placeholder::new("balance").part("wave"), DISPLAY),
    )
}

/// Returns the tube `tube` that stands beside the balance, at the size of its
/// drawing.
pub(super) fn tube() -> InstanceSpec {
    InstanceSpec::placeholder("tube", Placeholder::new("container").part("vessel"), TUBE)
        .role("second")
        .strokes_follow_size()
}

/// Returns the vented cap `cap` of the tube beside the balance, on its seat.
pub(super) fn cap() -> InstanceSpec {
    InstanceSpec::placeholder("cap", Placeholder::new("container").part("cap"), TUBE)
        .role("second")
        .strokes_follow_size()
}

/// Adds the balance of a scene whose display stays level, its pan `down` units
/// under where it stands empty.
pub(super) fn level(scene: SceneBuilder<'_>, down: f64) -> SceneBuilder<'_> {
    let flat = PartState { scale_y: 0.0, ..PartState::default() };
    staged(
        scene,
        down,
        InstanceSpec::placeholder("wave", Placeholder::new("balance").part("wave"), DISPLAY)
            .pose(flat),
    )
}

/// Adds the step by which the pan and its `load` go through `depths` from the
/// second `struck`, while the display swings and settles.
fn swung<'a>(
    scene: SceneBuilder<'a>,
    load: &[&str],
    struck: f64,
    [gives, back, rests]: [f64; 3],
) -> SceneBuilder<'a> {
    let targets = [&["level", "wave", "pan"], load].concat();
    scene.step(
        "weigh",
        &targets,
        struck,
        struck + SETTLING,
        Params::new().with("gives", gives).with("back", back).with("rests", rests),
    )
}

/// Adds the step by which the pan, `down` units under where it stands empty,
/// and its `load` give under what lands on the pan at the second `lands`,
/// while the display swings and settles.
pub(super) fn weighed<'a>(
    scene: SceneBuilder<'a>,
    load: &[&str],
    down: f64,
    lands: f64,
) -> SceneBuilder<'a> {
    swung(scene, load, lands, GIVING.map(|depth| depth - down))
}

/// Adds the step by which the pan, `down` units under where it stands empty,
/// and what stays of its `load` spring up as a thing is lifted off the pan at
/// the second `lifts` and come back to where they rest, while the display
/// swings and settles.
pub(super) fn lightened<'a>(
    scene: SceneBuilder<'a>,
    load: &[&str],
    down: f64,
    lifts: f64,
) -> SceneBuilder<'a> {
    swung(scene, load, lifts, GIVING.map(|depth| down - depth))
}

/// Adds the step by which the loaded pan springs up to where it stands empty
/// once its load is lifted off at the second `lifts`, while the display swings
/// and settles.
pub(super) fn freed(scene: SceneBuilder<'_>, lifts: f64) -> SceneBuilder<'_> {
    swung(scene, &[], lifts, SPRINGING)
}

/// Adds the step by which `things` move `share` times as far as the loaded
/// pan, which gives under what lands on it at the second `lands`.
pub(super) fn given<'a>(
    scene: SceneBuilder<'a>,
    things: &[&str],
    lands: f64,
    share: f64,
) -> SceneBuilder<'a> {
    let [gives, back, rests] = GIVING.map(|depth| share * (depth - LOADED));
    scene.step(
        "give",
        things,
        lands,
        lands + SETTLING,
        Params::new().with("gives", gives).with("back", back).with("rests", rests),
    )
}
