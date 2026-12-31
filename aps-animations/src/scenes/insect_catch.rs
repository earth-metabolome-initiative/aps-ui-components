//! The scene of an insect caught in its tube.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Placeholder, SceneBuilder, StandardScene,
    state::PartState,
};

use super::{
    ARRIVE, CAP_TWIST, GLIDE, GRAVITY, SWAY, Sample, Stage, TUBE_MOUTH, cold::jolted,
    scanner::Framing,
};

/// Units the camera opens above the frame that shows the tube whole.
const ABOVE: f64 = 104.0;
/// Where the tip of the leaf stands.
const TIP: [f64; 2] = [112.0, -22.0];
/// Offset from the tip of the leaf to its base, which it bends about.
const BASE: [f64; 2] = [-172.0, -62.6];
/// Degrees the leaf slopes down by from its base to its tip.
const SLOPE: f64 = 20.0;
/// Units above the middle of the leaf that the insect walks at.
const BACK: f64 = 4.0;
/// Degrees the leaf bends by with the insect at its base, and near its tip.
const BENDS: [f64; 2] = [2.0, 5.0];
/// Seconds after the insect falls at which the leaf is at each end of its
/// spring, and the degrees it is bent by there.
const SPRINGS: [(f64, f64); 3] = [(0.15, -4.0), (0.35, 2.5), (0.55, 0.0)];

/// How a thing goes along the leaf, the second it is there by, its units from
/// the tip and the curve it comes on.
type Stop = (f64, f64, &'static str);

/// Where the insect starts, in units from the tip.
const HATCHES: f64 = -106.0;
/// How the insect walks towards the tip, stops, and is pushed on by the cap.
const WALKS: [Stop; 7] = [
    (1.3, -62.0, "linear"),
    (2.0, -62.0, "linear"),
    (2.2, -52.0, ARRIVE),
    (2.55, -52.0, "linear"),
    (2.75, -36.0, ARRIVE),
    (3.0, -36.0, "linear"),
    (FALLS, 6.0, GLIDE),
];
/// How the insect looks about while it stands, the second it is turned by and
/// its degrees off the way it walks.
const LOOKS: [(f64, f64); 5] = [(1.35, 0.0), (1.5, 16.0), (1.7, 16.0), (1.85, -8.0), (2.0, 0.0)];
/// Seconds between which the legs of the insect go, the times each goes there
/// and back and the degrees it goes by.
const STRIDES: [((f64, f64), u32, f64); 5] = [
    ((0.0, 1.3), 3, 22.0),
    ((2.0, 2.4), 2, 22.0),
    ((2.55, 2.95), 2, 22.0),
    ((3.0, FALLS), 2, 22.0),
    ((FALLS, LANDS), 4, 28.0),
];

/// Second at which the insect falls off the tip.
const FALLS: f64 = 3.35;
/// Second at which the insect lands in the foot of the tube.
const LANDS: f64 = 3.95;
/// Degrees the insect tumbles by on its way down, which leaves it upright.
const TUMBLES: f64 = 360.0 - 90.0 - SLOPE - BENDS[1];
/// Units the insect hops by as it lands, and the seconds at which it is at its
/// highest and lies.
const HOPS: (f64, f64, f64) = (5.0, 4.05, 4.2);
/// Units the tube gives by under the insect.
const DIP: f64 = 3.0;
/// Seconds between which the camera goes down to the tube.
const FOLLOWS: (f64, f64) = (3.75, 4.25);

/// Where the cap starts, in units from the tip of the leaf, and the second it
/// starts at.
const COMES: (f64, f64) = (1.55, -190.0);
/// How the cap comes up behind the insect, and taps it on three times.
const TAPS: [Stop; 9] = [
    (1.95, -100.0, ARRIVE),
    (2.0, -93.0, SWAY),
    (2.2, -83.0, ARRIVE),
    (2.35, -88.0, SWAY),
    (2.52, -84.0, SWAY),
    (2.75, -67.0, ARRIVE),
    (2.88, -71.0, SWAY),
    (3.0, -67.0, SWAY),
    (FALLS, -25.0, GLIDE),
];
/// Degrees the cap is turned by behind the insect.
const TILTED: f64 = SLOPE + BENDS[1] - 90.0;
/// Offset from its seat on the tube at which the cap hovers.
const OVER: [f64; 2] = [-7.0, -18.0];
/// Seconds at which the cap has drawn back, is at its highest, hovers over the
/// mouth and sits on it.
const CAPPING: [f64; 4] = [3.6, 3.75, 4.2, 4.9];
/// Units the cap draws back by, and rises by, once the insect falls.
const PARTS: [f64; 2] = [14.0, 26.0];
/// Seconds the scan of the code comes after the one of `tube-scan`.
const LATER: f64 = 2.1;

/// Returns `from` turned by `degrees`.
fn turned([across, down]: [f64; 2], degrees: f64) -> [f64; 2] {
    let (sine, cosine) = degrees.to_radians().sin_cos();
    [across * cosine - down * sine, across * sine + down * cosine]
}

/// Returns the offset from the tip of the unbent leaf at which a thing `along`
/// units past the tip walks.
fn walked(along: f64) -> [f64; 2] {
    let [across, down] = turned([along, 0.0], SLOPE);
    [across, down - BACK]
}

/// Returns where a thing `along` units past the tip of the leaf stands while
/// the leaf bends under the insect near its tip.
fn on_leaf(along: f64) -> [f64; 2] {
    let [across, down] = walked(along);
    let [across, down] = turned([across - BASE[0], down - BASE[1]], BENDS[1]);
    [TIP[0] + BASE[0] + across, TIP[1] + BASE[1] + down]
}

/// Returns the offset from the place `from` to the place `to`.
const fn way(from: [f64; 2], to: [f64; 2]) -> [f64; 2] {
    [to[0] - from[0], to[1] - from[1]]
}

/// Adds the step by which `thing` moves by `by` between the seconds of `span`
/// on the curve `easing`.
fn moved<'a>(
    scene: SceneBuilder<'a>,
    thing: &str,
    (start, end): (f64, f64),
    by: [f64; 2],
    easing: &str,
) -> SceneBuilder<'a> {
    scene.step(
        "tween",
        &[thing],
        start,
        end,
        Params::new().with("translate", by).with("easing", easing),
    )
}

/// Adds the step by which `thing` turns by `by` degrees between the seconds of
/// `span` on the curve `easing`.
fn rolled<'a>(
    scene: SceneBuilder<'a>,
    thing: &str,
    (start, end): (f64, f64),
    by: f64,
    easing: &str,
) -> SceneBuilder<'a> {
    scene.step(
        "tween",
        &[thing],
        start,
        end,
        Params::new().with("rotate", by).with("easing", easing),
    )
}

/// Adds the steps by which `thing`, which stands `from` units past the tip at
/// the second `starts`, goes through `stops`, `place` telling where it stands
/// for its units past the tip.
fn along<'a>(
    mut scene: SceneBuilder<'a>,
    thing: &str,
    (mut starts, mut from): (f64, f64),
    stops: &[Stop],
    place: fn(f64) -> [f64; 2],
) -> SceneBuilder<'a> {
    for &(until, to, easing) in stops {
        if (to - from).abs() > f64::EPSILON {
            scene = moved(scene, thing, (starts, until), way(place(from), place(to)), easing);
        }
        (starts, from) = (until, to);
    }
    scene
}

/// Adds the leaf with the insect on it, the open tube under its tip and the
/// cap outside the frame.
fn staged(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let waits = on_leaf(COMES.1);
    scene
        .scene("frame", "frame", [0.0, -ABOVE])
        .instance_spec(
            InstanceSpec::scene("perch", "perch", TIP)
                .pose(PartState { rotate: BENDS[0], ..PartState::default() }),
        )
        .instance_spec(
            InstanceSpec::placeholder(Sample::Insect.thing(), "sample", walked(HATCHES))
                .strokes_follow_size()
                .attach("perch", "origin")
                .pose(PartState { rotate: 90.0 + SLOPE, ..PartState::default() }),
        )
        .instance_spec(
            InstanceSpec::placeholder(
                "tube",
                Placeholder::new("container").part("vessel"),
                TUBE_MOUTH,
            )
            .role("second")
            .strokes_follow_size(),
        )
        .instance_spec(
            InstanceSpec::placeholder("cap", Placeholder::new("container").part("cap"), TUBE_MOUTH)
                .role("second")
                .strokes_follow_size()
                .pose(PartState {
                    translate_x: waits[0] - TUBE_MOUTH[0],
                    translate_y: waits[1] - TUBE_MOUTH[1],
                    rotate: TILTED,
                    ..PartState::default()
                }),
        )
}

/// Adds the steps by which the insect walks out on the leaf, which bends under
/// it, stops and looks about, and the cap comes up behind it and taps it on
/// until it is over the tip.
fn chased(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let insect = Sample::Insect.thing();
    let [stands, ..] = WALKS;
    let mut scene = rolled(scene, "perch", (0.0, stands.0), BENDS[1] - BENDS[0], SWAY);
    scene = along(scene, insect, (0.0, HATCHES), &WALKS, walked);
    for pair in LOOKS.windows(2) {
        if let &[(from, was), (until, is)] = pair
            && (is - was).abs() > f64::EPSILON
        {
            scene = rolled(scene, insect, (from, until), is - was, SWAY);
        }
    }
    along(scene, "cap", COMES, &TAPS, on_leaf)
}

/// Adds the steps by which the insect tumbles off the tip into the tube, which
/// gives under it, while the leaf springs back and the camera goes down to the
/// tube. The middle of the insect comes to rest at `rests`.
fn dropped(scene: SceneBuilder<'_>, rests: [f64; 2]) -> SceneBuilder<'_> {
    let insect = Sample::Insect.thing();
    let (hop, highest, lies) = HOPS;
    let [across, down] = way(on_leaf(WALKS[WALKS.len() - 1].1), rests);
    let mut scene = scene.step("release", &[insect], FALLS, FALLS, Params::new()).step(
        "contain",
        &[insect, "tube"],
        FALLS,
        FALLS,
        Params::new(),
    );
    scene = moved(scene, insect, (FALLS, LANDS), [across, 0.0], ARRIVE);
    scene = moved(scene, insect, (FALLS, LANDS), [0.0, down], GRAVITY);
    scene = rolled(scene, insect, (FALLS, LANDS), TUMBLES, GLIDE);
    scene = moved(scene, insect, (LANDS, highest), [0.0, -hop], ARRIVE);
    scene = moved(scene, insect, (highest, lies), [0.0, hop], GRAVITY);
    scene = jolted(scene, &["tube"], LANDS, [0.0, DIP]);
    let (mut from, mut bent) = (FALLS, BENDS[1]);
    for (after, bends) in SPRINGS {
        scene = rolled(scene, "perch", (from, FALLS + after), bends - bent, SWAY);
        (from, bent) = (FALLS + after, bends);
    }
    scene.step("camera", &["tube"], FOLLOWS.0, FOLLOWS.1, Params::new().with("easing", GLIDE))
}

/// Adds the steps by which the cap that pushed the insect draws back, rises,
/// comes down over the mouth of the tube and is screwed on.
fn capped(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [back, highest, hovers, seated] = CAPPING;
    let [away, up] = PARTS;
    let from = on_leaf(TAPS[TAPS.len() - 1].1);
    let to = [TUBE_MOUTH[0] + OVER[0], TUBE_MOUTH[1] + OVER[1]];
    let [across, down] = way(from, to);
    let scene = moved(scene, "cap", (FALLS, back), [-away, 0.0], SWAY);
    let scene = moved(scene, "cap", (back, hovers), [across + away, 0.0], GLIDE);
    let scene = moved(scene, "cap", (FALLS, highest), [0.0, -up], SWAY);
    let scene = moved(scene, "cap", (highest, hovers), [0.0, down + up], GLIDE);
    rolled(scene, "cap", (FALLS, hovers), -TILTED, GLIDE).step(
        "cap-on",
        &["cap"],
        hovers,
        seated,
        Params::new().with("turns", CAP_TWIST),
    )
}

/// Composes the scene of an insect caught in its tube. The camera opens above
/// the tube, on a leaf an insect walks out on. The insect stops and looks
/// about, and the cap of the tube comes up behind it and taps it on until it
/// tumbles off the tip. It lands in the tube, the camera going down with it.
/// The same cap is screwed on, the scanner reads the code of the tube and the
/// check confirms it.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn insect_catch(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    let framing = Framing::WHOLE;
    let rests = Sample::rests(stage, "insect-catch", TUBE_MOUTH)?;
    let scene = stage
        .scene("insect-catch", Duration::from_millis(7320))
        .seam(Duration::ZERO, Duration::from_millis(200))
        .camera("frame", 1.0);
    let mut scene = capped(dropped(chased(framing.placed(staged(scene))), rests));
    for ((from, until), cycles, swing) in STRIDES {
        scene = scene.step(
            "walk",
            &[Sample::Insect.thing()],
            from,
            until,
            Params::new().with("strides", f64::from(cycles)).with("swing", swing),
        );
    }
    framing.confirms_after(scene, LATER).build()
}
