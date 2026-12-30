//! The scenes of the detail photos, each of a detail of the plant seen close.

use svgoat::{BuildError, Built, InstanceSpec, Params, Redraw, SceneBuilder, StandardScene};

use super::{
    Stage,
    photograph::{self, Shot},
    plant, stage,
};

/// A detail of the plant, by what the photo of it shows.
struct Detail {
    /// The scene of the photo.
    scene: &'static str,
    /// The shot of the detail.
    shot: Shot,
    /// The drawing of the picture inside the card.
    picture: &'static str,
    /// What the plant bears as the detail, when the drawing of the plant does
    /// not show it.
    feature: Option<Feature>,
}

/// A thing the plant bears.
struct Feature {
    /// Its drawing, which stands on the foot of the plant.
    drawing: &'static str,
    /// Whether it is a part of the plant.
    grown: bool,
    /// The named point of the plant it moves with, which says whether it
    /// stands before or behind what bears it.
    bearer: &'static str,
    /// Where that point lies in the drawing of the plant.
    point: [f64; 2],
}

/// The middle of the left leaf in the drawing of the plant.
const LEFT_LEAF: [f64; 2] = [89.5, 130.0];

/// Units of the frame the longer side of a detail fills.
const FILL: f64 = 176.0;

/// The leaf to collect.
const LEAF: Detail = Detail {
    scene: "detail-photo-leaf",
    shot: Shot::detail([80.5, 95.0, 140.5, 132.75], FILL, (0.9, -38.0)),
    picture: "detail-leaf",
    feature: None,
};
/// The flower head.
const FLOWER: Detail = Detail {
    scene: "detail-photo-flower",
    shot: Shot::detail([41.15, 19.75, 86.85, 65.45], FILL, (0.8, -38.0)),
    picture: "detail-flower",
    feature: Some(Feature {
        drawing: "flower-head",
        grown: true,
        bearer: "bloom",
        point: [120.0, 76.0],
    }),
};
/// The caterpillar.
const HERBIVORY: Detail = Detail {
    scene: "detail-photo-herbivory",
    shot: Shot::detail([12.25, 54.25, 68.75, 93.5], FILL, (0.85, -40.0)),
    picture: "detail-herbivory",
    feature: Some(Feature { drawing: "monarch", grown: false, bearer: "left", point: LEFT_LEAF }),
};
/// The clutch of eggs.
const REFUGE: Detail = Detail {
    scene: "detail-photo-refuge",
    shot: Shot::detail([13.25, 74.75, 58.75, 115.5], FILL, (0.85, -40.0)),
    picture: "detail-refuge",
    feature: Some(Feature { drawing: "eggs", grown: false, bearer: "under", point: LEFT_LEAF }),
};

/// The feature among the instances.
const FEATURE: &str = "feature";
/// Seconds at which the caterpillar starts its bites, and the marks they open.
const BITES: [(f64, &str); 3] = [(0.2, "bite-0"), (0.65, "bite-1"), (1.1, "bite-2")];
/// Seconds a bite lasts.
const BITE: f64 = 0.42;
/// Degrees the head of the caterpillar turns by as it bites.
const DIP: f64 = -34.0;
/// The layers of the head of the caterpillar, the one that opens the marks
/// last.
const HEAD: [&str; 2] = ["head-under", "head-over"];

/// Returns `drawing`, which shows a detail of the plant from close by.
fn closer(drawing: &str) -> Redraw {
    stage::fitted(
        &["source"],
        drawing,
        &["plant"],
        "The detail is drawn finer than the plant shows it.",
    )
}

impl Detail {
    /// Returns the scene with the plant in the wind, the feature it bears, the
    /// camera on the detail and the card with its picture.
    fn staged<'a>(&self, stage: Stage<'a>) -> SceneBuilder<'a> {
        let plant = plant::growing("plant", plant::PLANT);
        let mut scene = photograph::opened(self.scene, photograph::LENGTH, stage);
        scene = scene.instance_spec(plant);
        if let Some(feature) = &self.feature {
            let thing = if feature.grown {
                InstanceSpec::redraw(FEATURE, closer(feature.drawing), [0.0, 0.0])
            } else {
                InstanceSpec::scene(FEATURE, feature.drawing, [0.0, 0.0])
            };
            let thing = plant::borne(thing, feature.bearer, feature.point);
            scene = scene.instance_spec(thing.strokes_follow_size());
        }
        scene = photograph::filmed(scene, &self.shot, true);
        scene = photograph::marked(scene).instance_spec(
            InstanceSpec::redraw("picture", closer(self.picture), [0.0, 0.0])
                .inside(photograph::CARD),
        );
        plant::swayed(scene)
    }
}

/// Composes the scene of the detail photo of the leaf to collect, seen through
/// the camera. The plant sways, the camera closes in on the leaf, the brackets
/// of the viewfinder shut, and a glint pops at the shot. The leaf draws back
/// and a photograph of it falls beside it. The brackets leave and the check
/// confirms.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn detail_photo_leaf(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    photograph::shot(LEAF.staged(stage), &[]).build()
}

/// Composes the scene of the detail photo of a flower, which plays as
/// [`detail_photo_leaf`] around the flower head the plant sways with.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn detail_photo_flower(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    photograph::shot(FLOWER.staged(stage), &[]).build()
}

/// Composes the scene of the detail photo of herbivory, which plays as
/// [`detail_photo_leaf`] around a caterpillar the plant sways with. Before the
/// brackets shut, the caterpillar nods three times onto its leaf, and each nod
/// opens a bite in it.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn detail_photo_herbivory(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    let mut scene = HERBIVORY.staged(stage);
    let [under, over] = HEAD;
    for (start, mark) in BITES {
        let nod = || Params::new().with("dip", DIP);
        scene = scene.step("nod", &[FEATURE], start, start + BITE, nod().with("part", under)).step(
            "nod",
            &[FEATURE],
            start,
            start + BITE,
            nod().with("part", over).with("mark", mark),
        );
    }
    photograph::shot(scene, &[]).build()
}

/// Composes the scene of the detail photo of a refuge, which plays as
/// [`detail_photo_leaf`] around a clutch of eggs that stands behind the plant
/// and sways with it.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn detail_photo_refuge(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    photograph::shot(REFUGE.staged(stage), &[]).build()
}
