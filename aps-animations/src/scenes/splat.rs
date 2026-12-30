//! The scene of the recording for gaussian splatting.

use core::time::Duration;

use svgoat::{BuildError, Built, InstanceSpec, Params, SceneBuilder, StandardScene};

use super::{Stage, after, sized, stage};

/// Seconds the scene lasts.
const LENGTH: f64 = 8.0;
/// Elements the scene may hold, most of them the ellipses of the plant.
const ELEMENTS: usize = 1100;
/// Seconds between which the camera frames the plant.
const FRAMING: (f64, f64) = (0.4, 5.6);
/// Seconds between which the camera goes round the plant.
const ROUND: (f64, f64) = (1.2, 5.2);
/// Second at which the marks of the filmed directions pop, and seconds between
/// which they shrink away.
const MARKING: (f64, (f64, f64)) = (1.0, (5.3, 5.6));
/// Seconds between which what stands around the plant fades.
const FADING: (f64, f64) = (5.45, 6.0);
/// Seconds between which the plant turns into its ellipses and they turn.
const RENDERING: (f64, f64) = (5.5, 7.3);
/// Seconds between which the drawn plant leaves for its ellipses.
const LEAVING: (f64, f64) = (5.75, 5.95);
/// Second at which the check pops.
const CONFIRMING: f64 = 7.35;
/// Seconds a pop takes.
const POP: f64 = 0.32;

/// Where the foot of the plant stands, and the size of the plant.
const PLANT: ([f64; 2], f64) = ([120.0, 206.0], 0.84);
/// Units from the edges of the frame to the brackets.
const INSET: f64 = 14.0;
/// The brackets of the viewfinder, clockwise from its top left corner.
const BRACKETS: [&str; 4] = ["bracket-0", "bracket-1", "bracket-2", "bracket-3"];
/// Where the directions stand.
const DIRECTIONS: [f64; 2] = [48.0, 48.0];
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([206.0, 60.0], 0.75);

/// A ring of things round the plant.
struct Ring {
    /// Start of the ids of its things.
    name: &'static str,
    /// The drawings of its things, one after the other round the ring.
    drawings: &'static [&'static str],
    /// How far down the frame a thing abreast of the plant stands.
    level: f64,
    /// Units from the plant to the ring.
    reach: f64,
    /// Units a thing before the plant sinks by as it grows twofold, absent when
    /// the camera stands inside the ring and sees it behind the plant alone.
    sink: Option<f64>,
}

/// Things on a ring.
const THINGS: u32 = 6;
/// Size of a thing abreast of the plant.
const SIZE: f64 = 0.62;
/// Units a thing behind the plant would rise by as it shrinks to none.
const RISE: f64 = 35.0;
/// The trees round the plant.
const FAR: Ring =
    Ring { name: "tree", drawings: &["tree"], level: 184.0, reach: 285.0, sink: None };
/// The low plants round the plant, which pass before it without hiding it.
const NEAR: Ring = Ring {
    name: "low",
    drawings: &["fern", "grasses", "horsetail"],
    level: 200.0,
    reach: 165.0,
    sink: Some(95.0),
};

impl Ring {
    /// Returns every thing of the ring as its place, a share of the way round,
    /// its id behind the plant, its id before it and its drawing.
    fn things(&self) -> impl Iterator<Item = (f64, String, String, &'static str)> {
        let kinds = self.drawings.iter().copied().cycle();
        (0..THINGS).zip(kinds).map(|(index, drawing)| {
            let place = (f64::from(index) + 0.5) / f64::from(THINGS);
            let name = self.name;
            (place, format!("{name}-behind-{index}"), format!("{name}-before-{index}"), drawing)
        })
    }

    /// Returns a thing of the ring.
    fn thing(&self, id: String, drawing: &str) -> InstanceSpec {
        InstanceSpec::scene(id, drawing, [PLANT.0[0], self.level])
            .scale(SIZE)
            .strokes_follow_size()
            .enters()
            .exits()
    }

    /// Adds the things of the ring that pass behind the plant.
    fn behind<'a>(&self, scene: SceneBuilder<'a>) -> SceneBuilder<'a> {
        self.things().fold(scene, |scene, (_, behind, _, drawing)| {
            scene.instance_spec(self.thing(behind, drawing))
        })
    }

    /// Adds the things of the ring that pass before the plant.
    fn before<'a>(&self, scene: SceneBuilder<'a>) -> SceneBuilder<'a> {
        self.things().fold(scene, |scene, (_, _, before, drawing)| {
            scene.instance_spec(self.thing(before, drawing))
        })
    }

    /// Adds the steps that carry the things round the plant and fade them.
    fn passes<'a>(&self, scene: SceneBuilder<'a>) -> SceneBuilder<'a> {
        self.things().fold(scene, |scene, (place, behind, before, _)| {
            let passing = Params::new()
                .with("place", place)
                .with("reach", self.reach)
                .with("rise", RISE)
                .with("sink", self.sink.unwrap_or_default());
            let sides = [behind.as_str(), before.as_str()];
            let shown = if self.sink.is_some() { &sides[..] } else { &sides[..1] };
            let fading = Params::new().with("to", 0.0);
            scene
                .aesthetic_step("orbit-pass", shown, ROUND.0, ROUND.1, passing)
                .aesthetic_step("fade", shown, FADING.0, FADING.1, fading)
        })
    }
}

/// Composes the scene of a recording for gaussian splatting. The brackets of a
/// viewfinder close on the plant, the camera goes once round it, so that the
/// plant turns and what stands around it passes behind and before it, and each
/// direction it films from is marked round the red mark of the recording. Then
/// the plant turns into the ellipses it is rendered with, which turn once, and
/// the check confirms.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn splat_recording(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    let (foot, size) = PLANT;
    let drawn = |id: &str, drawing: &str, reason: &str| {
        InstanceSpec::redraw(id, stage::fitted(&["source"], drawing, &["plant"], reason), foot)
            .scale(size)
            .strokes_follow_size()
    };
    let mut scene = stage
        .scene("splat-recording", Duration::from_secs_f64(LENGTH))
        .seam(Duration::ZERO, Duration::from_millis(200))
        .element_limit(ELEMENTS);
    scene = NEAR
        .behind(FAR.behind(scene))
        .instance_spec(drawn(
            "edge",
            "plant-edge",
            "The paper edge that parts the plant from what passes behind it.",
        ))
        .instance_spec(
            InstanceSpec::placeholder("plant", "source", foot)
                .scale(size)
                .strokes_follow_size()
                .part_role("leaf", "sample"),
        )
        .instance_spec(drawn(
            "cloud",
            "plant-cloud",
            "The ellipses the plant is rendered with, which no camera sees.",
        ));
    scene = NEAR.before(scene);
    let far = super::FRAME.width - INSET;
    let corners = [[INSET, INSET], [far, INSET], [far, far], [INSET, far]];
    for (bracket, corner) in BRACKETS.into_iter().zip(corners) {
        scene = scene.scene(bracket, "outlined-bracket", corner);
    }
    let (check, scale) = CHECK;
    let (marked, unmarked) = MARKING;
    let scene = scene
        .scene("directions", "directions", DIRECTIONS)
        .instance_spec(InstanceSpec::scene("check", "check", check).scale(scale))
        .step("frame", &BRACKETS, FRAMING.0, FRAMING.1, Params::new())
        .step("pop", &["directions"], marked, after(marked, POP), Params::new())
        .step("orbit-subject", &["plant", "edge"], ROUND.0, ROUND.1, Params::new())
        .aesthetic_step("orbit-directions", &["directions"], ROUND.0, ROUND.1, Params::new());
    let scene = FAR.passes(NEAR.passes(scene));
    sized(scene, "directions", unmarked, [1.0, 0.001], "quad-in")
        .step("orbit-cloud", &["cloud"], RENDERING.0, RENDERING.1, Params::new())
        .step("fade", &["plant", "edge"], LEAVING.0, LEAVING.1, Params::new().with("to", 0.0))
        .step("pop", &["check"], CONFIRMING, after(CONFIRMING, POP), Params::new())
        .build()
}
