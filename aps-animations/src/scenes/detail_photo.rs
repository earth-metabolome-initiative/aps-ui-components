//! The scenes of the detail photos, each of a detail of the plant seen close.

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
};

use super::{
    photograph::{self, Viewfinder},
    plant,
};

/// A detail of the plant, by what the photo of it shows.
struct Detail {
    /// The scene of the photo.
    scene: &'static str,
    /// Left, top, right and bottom of the viewfinder on the detail.
    view: [f64; 4],
    /// The drawing of the picture inside the card.
    picture: &'static str,
    /// The drawing of what the top of the plant bears as the detail, when the
    /// detail is no part of the plant.
    feature: Option<&'static str>,
    /// Whether the feature stands behind the plant.
    behind: bool,
}

/// The leaf to collect.
const LEAF: Detail = Detail {
    scene: "detail-photo-leaf",
    view: [80.5, 95.0, 140.5, 132.75],
    picture: "detail-leaf",
    feature: None,
    behind: false,
};
/// The flower head.
const FLOWER: Detail = Detail {
    scene: "detail-photo-flower",
    view: [41.15, 19.75, 86.85, 65.45],
    picture: "detail-flower",
    feature: Some("flower-head"),
    behind: false,
};
/// The caterpillar.
const HERBIVORY: Detail = Detail {
    scene: "detail-photo-herbivory",
    view: [12.25, 54.25, 68.75, 93.5],
    picture: "detail-herbivory",
    feature: Some("monarch"),
    behind: false,
};
/// The clutch of eggs.
const REFUGE: Detail = Detail {
    scene: "detail-photo-refuge",
    view: [13.25, 74.75, 58.75, 115.5],
    picture: "detail-refuge",
    feature: Some("eggs"),
    behind: true,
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

impl Detail {
    /// Returns the scene with the plant, the feature it bears, the viewfinder
    /// on the detail, the card with its picture, and the steps that sway the
    /// plant and the feature.
    fn staged<'a>(&self, registry: &'a Registry, theme: &'a Theme) -> SceneBuilder<'a> {
        let plant = plant::standing("plant", plant::PLANT);
        let mut scene = photograph::opened(self.scene, registry, theme);
        scene = match self.feature {
            Some(feature) if self.behind => {
                scene.instance(FEATURE, feature, plant::PLANT).instance_spec(plant)
            }
            Some(feature) => scene.instance_spec(plant).instance(FEATURE, feature, plant::PLANT),
            None => scene.instance_spec(plant),
        };
        scene = photograph::marked(scene, &Viewfinder::fine(self.view)).instance_spec(
            InstanceSpec::new("picture", self.picture, [0.0, 0.0]).inside(photograph::CARD),
        );
        plant::swayed(scene, if self.feature.is_some() { &[FEATURE] } else { &[] })
    }

    /// Adds the photograph of the detail to `scene` and builds it.
    fn shot(&self, scene: SceneBuilder<'_>) -> Result<Built<StandardScene>, BuildError> {
        photograph::shot(scene, &Viewfinder::fine(self.view), &[]).build()
    }
}

/// Composes the scene of the detail photo of the leaf to collect. The plant
/// sways, the fine brackets of a viewfinder appear around the leaf and shut, a
/// glint pops at the shot, and a photograph of the leaf falls to its place.
/// The brackets shrink away, the check confirms and the plant sways again.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `plant`, `fine-bracket`, `fine-glint`,
/// `card`, `detail-leaf` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn detail_photo_leaf(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    LEAF.shot(LEAF.staged(registry, theme))
}

/// Composes the scene of the detail photo of a flower, which plays as
/// [`detail_photo_leaf`] around the flower head the plant sways with.
///
/// The registry holds what [`detail_photo_leaf`] asks for, with the drawings
/// `flower-head` and `detail-flower` in place of `detail-leaf`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn detail_photo_flower(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    FLOWER.shot(FLOWER.staged(registry, theme))
}

/// Composes the scene of the detail photo of herbivory, which plays as
/// [`detail_photo_leaf`] around a caterpillar the plant sways with. Before the
/// brackets shut, the caterpillar nods three times onto its leaf, and each nod
/// opens a bite in it.
///
/// The registry holds what [`detail_photo_leaf`] asks for, with the drawings
/// `monarch` and `detail-herbivory` in place of `detail-leaf`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn detail_photo_herbivory(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    let mut scene = HERBIVORY.staged(registry, theme);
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
/// The registry holds what [`detail_photo_leaf`] asks for, with the drawings
/// `eggs` and `detail-refuge` in place of `detail-leaf`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn detail_photo_refuge(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    REFUGE.shot(REFUGE.staged(registry, theme))
}
