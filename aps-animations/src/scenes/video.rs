//! The scenes of a video, of the site and of the sample. The camera travels
//! past what it films, so that what lies far passes slowly and what lies near
//! passes fast.

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Placeholder, Position, SceneBuilder, StandardScene,
};

use super::{
    FRAME, GLIDE, Stage, after,
    photograph::{self, BRACKETS, CHECK, REST},
    sized,
    stage::fitted,
};
use crate::habitat::FILMED;

/// The card of the taped video, which plays it again inside its window.
pub(super) const CARD: &str = "video";
/// The red mark of the recording.
const RECORDING: (&str, [f64; 2]) = ("recording", [203.0, 37.0]);
/// Seconds between which the brackets come from outside the frame and leave it.
const FRAMING: (f64, f64) = (0.5, 5.0);
/// Second at which the red mark pops, seconds of half a beat of it, half beats
/// it makes, and the share of its size it shrinks to in a beat.
const BEATING: (f64, f64, u32, f64) = (1.1, 0.48, 6, 0.68);
/// Seconds between which the camera travels.
const TRAVEL: (f64, f64) = (1.35, 4.25);
/// The curve the camera travels on, slower at its start and at its end.
const PACE: &str = "bezier(0.35,0.14,0.65,0.86)";
/// Seconds between which the red mark shrinks away.
const STOPPING: (f64, f64) = (4.32, 4.5);
/// Seconds between which the card falls.
const TAPING: (f64, f64) = (4.4, 5.2);
/// Seconds between which the video plays again inside the card.
const REPLAY: (f64, f64) = (4.4, 6.333);
/// Seconds between which the view slides aside for the card.
const CLEARING: (f64, f64) = (4.45, 5.15);
/// Second at which the check pops.
const CONFIRMING: f64 = 5.75;
/// Seconds a pop takes.
const POP: f64 = 0.32;
/// Elements the scene may draw, each thing filmed being drawn again inside the
/// card.
const ELEMENTS: usize = 1300;
/// Size of the video inside the card, and where the corner of its frame lies
/// from the middle of the card.
const PICTURE: (f64, [f64; 2]) = (0.22, [-26.4, -27.0]);

/// How a thing the camera passes moves by itself.
#[derive(Clone, Copy)]
enum Moves {
    /// It keeps still.
    Still,
    /// It sways, by some degrees, once in some seconds and some seconds late.
    Sways(f64, f64, f64),
    /// It goes across and down by some units over the scene, and rocks by some
    /// degrees once in some seconds on the way.
    Goes([f64; 2], f64, f64),
}

/// A thing the camera passes.
struct Thing {
    /// Its id in the scene.
    id: &'static str,
    /// Its drawing.
    drawing: &'static str,
    /// Where its foot shows once the camera has made its way.
    at: [f64; 2],
    /// Its size against its drawing.
    size: f64,
    /// How far away it lies.
    depth: f64,
    /// How it moves by itself.
    moves: Moves,
}

/// Returns a thing the camera passes.
const fn thing(
    id: &'static str,
    drawing: &'static str,
    at: [f64; 2],
    size: f64,
    depth: f64,
    moves: Moves,
) -> Thing {
    Thing { id, drawing, at, size, depth, moves }
}

/// What a video films.
struct Filming {
    /// The name of its scene.
    name: &'static str,
    /// Units the camera travels by at the depth of its subject.
    reach: f64,
    /// Units the view slides aside by for the card.
    aside: f64,
    /// The things behind the subject, back to front.
    behind: &'static [Thing],
    /// The subject, back to front.
    subject: fn() -> Vec<InstanceSpec>,
    /// Adds the steps the subject lives by.
    lives: fn(SceneBuilder<'_>) -> SceneBuilder<'_>,
    /// The things before the subject, back to front.
    before: &'static [Thing],
}

/// Depth of what the camera films.
const HERE: f64 = 1.0;
/// Depth of what passes close to the camera in the video of the site.
const CLOSE: f64 = 0.55;
/// Depth of what passes close to the camera in the video of the sample.
const CLOSER: f64 = 0.5;

/// The video of the site.
const SITE: Filming = Filming {
    name: "site-video",
    reach: 195.0,
    aside: 7.0,
    behind: &[
        thing("cloud-0", "sky-cloud", [112.0, 31.2], 1.04, 9.0, Moves::Still),
        thing("cloud-1", "sky-cloud", [188.0, 72.0], 0.65, 9.0, Moves::Still),
        thing("bird-0", "bird", [159.0, 108.0], 1.0, 7.0, Moves::Goes([-20.0, 0.0], 7.0, 1.3)),
        thing("bird-1", "bird", [181.0, 98.0], 0.85, 7.0, Moves::Goes([-20.0, 0.0], 7.0, 1.1)),
        thing("bird-2", "bird", [192.0, 114.0], 0.75, 7.0, Moves::Goes([-20.0, 0.0], 7.0, 0.95)),
        thing("hills-0", "hills", [70.0, 207.0], 0.95, 5.0, Moves::Still),
        thing("hills-1", "hills", [196.0, 207.0], 0.8, 5.0, Moves::Still),
        thing("conifer-0", "conifer", [142.0, 207.0], 0.85, 3.2, Moves::Still),
        thing("conifer-1", "conifer", [236.0, 207.0], 1.0, 3.2, Moves::Still),
        thing("conifer-2", "conifer", [254.0, 207.0], 0.75, 3.2, Moves::Still),
        thing("broad-tree", "broad-tree", [188.0, 207.0], 1.1, 2.0, Moves::Still),
    ],
    subject: habitat,
    lives: |scene| {
        scene.step(
            "habitat-filmed",
            &["habitat-back", "habitat-plant", "habitat-front", "edge"],
            0.0,
            FILMED,
            Params::new(),
        )
    },
    before: &[
        thing("reeds", "reeds", [424.0, 204.0], 0.82, HERE, Moves::Sways(1.4, 3.1, 0.0)),
        thing("horsetail", "horsetail", [374.0, 206.5], 0.74, HERE, Moves::Sways(1.0, 3.1, 0.2)),
        thing("fern-1", "fern", [324.0, 204.0], 0.74, HERE, Moves::Sways(1.2, 3.1, 0.4)),
        thing("log", "log", [214.0, 206.5], 0.72, HERE, Moves::Still),
        thing("lizard", "lizard", [233.0, 190.5], 0.36, HERE, Moves::Still),
        thing(
            "hedgehog",
            "hedgehog",
            [262.0, 206.5],
            0.5,
            HERE,
            Moves::Goes([27.0, -1.0], 1.3, 0.9),
        ),
        thing("snail", "snail", [160.0, 204.5], 0.32, HERE, Moves::Goes([4.8, 0.0], 0.0, 1.0)),
        thing("ground", "site-ground", [0.0, 0.0], 1.0, HERE, Moves::Still),
        thing("grass", "near-grass", [14.0, 243.0], 1.0, CLOSE, Moves::Sways(2.0, 3.1, 0.0)),
        thing("dandelion-0", "dandelion", [226.0, 243.0], 0.74, CLOSE, Moves::Sways(2.0, 3.1, 0.3)),
        thing("fern-0", "fern", [350.0, 243.0], 0.8, CLOSE, Moves::Sways(1.6, 3.1, 0.1)),
        thing("dandelion-1", "dandelion", [478.0, 243.0], 0.66, CLOSE, Moves::Sways(2.0, 3.1, 0.6)),
    ],
};

/// The video of the sample.
const SAMPLE: Filming = Filming {
    name: "sample-video",
    reach: 56.0,
    aside: 16.0,
    behind: &[
        thing("cloud-0", "sky-cloud", [150.0, 31.2], 1.04, 9.0, Moves::Still),
        thing("cloud-1", "sky-cloud", [206.0, 80.0], 0.65, 9.0, Moves::Still),
        thing("hills-0", "hills", [176.0, 211.0], 1.05, 5.0, Moves::Still),
        thing("hills-1", "hills", [40.0, 211.0], 0.8, 5.0, Moves::Still),
        thing("conifer-0", "conifer", [14.0, 211.0], 1.05, 3.2, Moves::Still),
        thing("conifer-1", "conifer", [34.0, 211.0], 0.75, 3.2, Moves::Still),
        thing("conifer-2", "conifer", [226.0, 211.0], 1.1, 3.2, Moves::Still),
        thing("broad-tree", "broad-tree", [168.0, 211.0], 1.35, 2.0, Moves::Still),
        thing("fern", "fern", [12.0, 209.0], 0.7, HERE, Moves::Sways(1.2, 3.1, 0.0)),
        thing("log", "log", [236.0, 210.0], 0.8, HERE, Moves::Still),
        thing("lizard", "lizard", [257.0, 192.2], 0.4, HERE, Moves::Still),
        thing("weeds", "near-grass", [166.0, 208.0], 0.64, HERE, Moves::Sways(1.5, 3.1, 0.2)),
    ],
    subject: plant,
    lives: |scene| {
        scene.step("bee-visit", &["bee"], 0.0, FILMED, Params::new()).step(
            "sway",
            &["plant", "edge"],
            0.0,
            FILMED,
            wind(1.1, 3.1, 0.0),
        )
    },
    before: &[
        thing("snail", "snail", [136.0, 208.6], 0.38, HERE, Moves::Goes([4.8, 0.0], 0.0, 1.0)),
        thing("ground", "sample-ground", [0.0, 0.0], 1.0, HERE, Moves::Still),
        thing("grass", "near-grass", [16.0, 243.0], 0.92, CLOSER, Moves::Sways(2.0, 3.1, 0.0)),
        thing("dandelion-0", "dandelion", [206.0, 243.0], 0.7, CLOSER, Moves::Sways(2.0, 3.1, 0.3)),
        thing("dandelion-1", "dandelion", [330.0, 243.0], 0.8, CLOSER, Moves::Sways(2.0, 3.1, 0.6)),
    ],
};

/// Returns the measures of a `sway` step.
fn wind(by: f64, period: f64, late: f64) -> Params {
    Params::new().with("by", by).with("period", period).with("late", late)
}

/// Returns the paper edge `drawing` that parts the subject from what lies far.
fn edge(drawing: &str, at: [f64; 2]) -> InstanceSpec {
    let reason = "The paper edge that parts the subject from what lies far.";
    InstanceSpec::redraw("edge", fitted(&["source"], drawing, &["plant"], reason), at)
}

/// Returns the habitat, the leaf of its plant in the role of the sample.
fn habitat() -> Vec<InstanceSpec> {
    /// Where the middle of the habitat stands, and its size.
    const HABITAT: ([f64; 2], f64) = ([82.52, 126.63], 1.22);
    let (at, size) = HABITAT;
    let source = Placeholder::new("source").view("habitat");
    [
        edge("habitat-edge", at),
        InstanceSpec::scene("habitat-back", "habitat-back", at),
        InstanceSpec::placeholder("habitat-plant", source, at).part_role("leaf", "sample"),
        InstanceSpec::scene("habitat-front", "habitat-front", at),
    ]
    .map(|layer| layer.scale(size))
    .into()
}

/// Returns the plant to collect, its leaf in the role of the sample, and the
/// bee that visits it.
fn plant() -> Vec<InstanceSpec> {
    /// Where the foot of the plant stands, and its size.
    const PLANT: ([f64; 2], f64) = ([84.0, 208.4], 0.92);
    /// Where the bee flies before it visits the flower, and its size.
    const BEE: ([f64; 2], f64) = ([93.1, 56.2], 1.25);
    let (at, size) = PLANT;
    vec![
        edge("plant-edge", at).scale(size),
        InstanceSpec::placeholder("plant", "source", at).scale(size).part_role("leaf", "sample"),
        InstanceSpec::scene("bee", "bee", BEE.0).scale(BEE.1),
    ]
}

impl Filming {
    /// Returns everything the camera passes, back to front.
    fn filmed(&self) -> Vec<InstanceSpec> {
        let placed = |thing: &Thing| {
            InstanceSpec::scene(thing.id, thing.drawing, thing.at)
                .scale(thing.size)
                .depth(thing.depth)
        };
        let behind = self.behind.iter().map(placed);
        let before = self.before.iter().map(placed);
        behind
            .chain((self.subject)())
            .chain(before)
            .map(|instance| instance.strokes_follow_size().enters().exits())
            .collect()
    }

    /// Returns `instance` as the video inside the card shows it at its start,
    /// and the units it goes across by as the video plays.
    fn taped(&self, instance: &InstanceSpec) -> (InstanceSpec, f64) {
        let (size, corner) = PICTURE;
        let passed = self.reach / instance.depth.unwrap_or(HERE);
        let Position::At([across, down]) = instance.at else {
            unreachable!("what the camera passes stands at stated places");
        };
        let mut picture = instance.clone();
        picture.id = format!("taped-{}", instance.id);
        picture.at = [(across - passed) * size + corner[0], down * size + corner[1]].into();
        picture.scale *= size;
        picture.depth = None;
        (picture.inside(CARD), passed * size)
    }

    /// Adds the steps of what moves by itself.
    fn moved<'a>(&self, scene: SceneBuilder<'a>) -> SceneBuilder<'a> {
        self.behind.iter().chain(self.before).fold(scene, |scene, thing| {
            match thing.moves {
                Moves::Still => scene,
                Moves::Sways(by, period, late) => {
                    scene.aesthetic_step("sway", &[thing.id], 0.0, FILMED, wind(by, period, late))
                }
                Moves::Goes(way, by, period) => {
                    let going = Params::new().with("by", way).with("easing", "linear");
                    let scene = scene.aesthetic_step("move", &[thing.id], 0.0, FILMED, going);
                    if by > 0.0 {
                        let rocks = wind(by, period, 0.0);
                        scene.aesthetic_step("sway", &[thing.id], 0.0, FILMED, rocks)
                    } else {
                        scene
                    }
                }
            }
        })
    }

    /// Composes the scene.
    fn composed(&self, stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
        let filmed = self.filmed();
        let [across, down] = [FRAME.width / 2.0, FRAME.height / 2.0];
        let mut scene = photograph::opened(self.name, FILMED, stage).element_limit(ELEMENTS);
        for (sight, aside) in [("start", self.reach), ("view", 0.0), ("beside", self.aside)] {
            scene = photograph::sighted(scene, sight, [across + aside, down]);
        }
        scene =
            filmed.iter().cloned().fold(scene.camera("start", 1.0), SceneBuilder::instance_spec);
        let (mark, place) = RECORDING;
        let (check, scale) = CHECK;
        scene = photograph::bracketed(scene)
            .instance_spec(InstanceSpec::scene(mark, mark, place).fixed())
            .instance_spec(InstanceSpec::scene(CARD, "film-card", REST).fixed());
        let taped: Vec<_> = filmed.iter().map(|instance| self.taped(instance)).collect();
        for (picture, _) in &taped {
            scene = scene.instance_spec(picture.clone());
        }
        let panned = |easing: &str| Params::new().with("zoom", 1.0).with("easing", easing);
        scene = scene
            .instance_spec(InstanceSpec::scene("check", "check", check).scale(scale).fixed())
            .step("camera", &["view"], TRAVEL.0, TRAVEL.1, panned(PACE))
            .step("camera", &["beside"], CLEARING.0, CLEARING.1, panned(GLIDE))
            .step("frame", &BRACKETS, FRAMING.0, FRAMING.1, Params::new());
        scene = self.moved((self.lives)(scene));
        for (picture, passed) in &taped {
            let passing = Params::new().with("by", [*passed, 0.0]).with("easing", PACE);
            scene = scene.aesthetic_step("move", &[&picture.id], REPLAY.0, REPLAY.1, passing);
        }
        let from = [place[0] - REST[0], place[1] - REST[1]];
        recorded(scene)
            .step("print", &[CARD], TAPING.0, TAPING.1, Params::new().with("from", from))
            .step("pop", &["check"], CONFIRMING, after(CONFIRMING, POP), Params::new())
            .build()
    }
}

/// Adds the steps of the red mark, which pops, beats while the camera travels
/// and shrinks away.
fn recorded(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let (mark, _) = RECORDING;
    let (start, half, beats, small) = BEATING;
    let popped = after(start, POP);
    let mut scene = scene.step("pop", &[mark], start, popped, Params::new());
    for beat in 0..beats {
        let from = after(popped, f64::from(beat) * half);
        let sizes = if beat % 2 == 0 { [1.0, small] } else { [small, 1.0] };
        scene = sized(scene, mark, (from, after(from, half)), sizes, "quad-in-out");
    }
    sized(scene, mark, STOPPING, [1.0, 0.001], "quad-in")
}

/// Composes the scene of the video of the site, seen through the camera. The
/// camera travels from the reeds past the fern, the hedgehog and the log to the
/// tree and the plant, under a red mark that beats while it records. The taped
/// video falls beside the plant on a card of film and plays again inside it,
/// and the check confirms.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn site_video(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    SITE.composed(stage)
}

/// Composes the scene of the video of the sample, which plays as
/// [`site_video`] with a short way past the plant to collect.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn sample_video(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    SAMPLE.composed(stage)
}
