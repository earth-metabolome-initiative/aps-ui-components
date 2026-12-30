//! The scenes of the detail photos, each of a detail of the plant seen close.

use svgoat::{BuildError, Built, InstanceSpec, Params, Redraw, SceneBuilder, StandardScene};

use super::{
    Stage,
    photograph::{self, Viewfinder},
    plant, stage,
};

/// A detail of the plant, by what the photo of it shows.
struct Detail {
    /// The scene of the photo.
    scene: &'static str,
    /// Left, top, right and bottom of the viewfinder on the detail.
    view: [f64; 4],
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

/// The leaf to collect.
const LEAF: Detail = Detail {
    scene: "detail-photo-leaf",
    view: [80.5, 95.0, 140.5, 132.75],
    picture: "detail-leaf",
    feature: None,
};
/// The flower head.
const FLOWER: Detail = Detail {
    scene: "detail-photo-flower",
    view: [41.15, 19.75, 86.85, 65.45],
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
    view: [12.25, 54.25, 68.75, 93.5],
    picture: "detail-herbivory",
    feature: Some(Feature { drawing: "monarch", grown: false, bearer: "left", point: LEFT_LEAF }),
};
/// The clutch of eggs.
const REFUGE: Detail = Detail {
    scene: "detail-photo-refuge",
    view: [13.25, 74.75, 58.75, 115.5],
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
    /// viewfinder on the detail and the card with its picture.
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
            scene = scene.instance_spec(plant::borne(thing, feature.bearer, feature.point));
        }
        scene = photograph::marked(scene, &Viewfinder::fine(self.view)).instance_spec(
            InstanceSpec::redraw("picture", closer(self.picture), [0.0, 0.0])
                .inside(photograph::CARD),
        );
        plant::swayed(scene)
    }

    /// Adds the photograph of the detail to `scene` and builds it.
    fn shot(&self, scene: SceneBuilder<'_>) -> Result<Built<StandardScene>, BuildError> {
        photograph::shot(scene, &Viewfinder::fine(self.view), &[]).build()
    }
}

/// Composes the scene of the detail photo of the leaf to collect. The plant
/// sways, the fine brackets of a viewfinder appear around the leaf and shut, a
/// glint pops at the shot, and a photograph of the leaf falls to its place.
/// The brackets shrink away and the check confirms.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn detail_photo_leaf(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    LEAF.shot(LEAF.staged(stage))
}

/// Composes the scene of the detail photo of a flower, which plays as
/// [`detail_photo_leaf`] around the flower head the plant sways with.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn detail_photo_flower(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    FLOWER.shot(FLOWER.staged(stage))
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
    HERBIVORY.shot(scene)
}

/// Composes the scene of the detail photo of a refuge, which plays as
/// [`detail_photo_leaf`] around a clutch of eggs that stands behind the plant
/// and sways with it.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn detail_photo_refuge(stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
    REFUGE.shot(REFUGE.staged(stage))
}
