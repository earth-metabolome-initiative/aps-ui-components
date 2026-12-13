//! Still frames of the scenes of `aps-animations`.
//!
//! `cargo xtask stills <collection> <output> <scene> <seconds>...` composes
//! the scene named `scene` from the drawings and the theme of the project
//! folder `collection`, and writes its frame at each instant as
//! `<output>/<scene>-<n>.svg`, `n` counting the instants from 0. A frame is a
//! static SVG whose ids start with `<scene>-<n>-`, so several nest in one
//! page, and whose paints read the `--svgoat-` custom property of their role,
//! so the page that nests it sets its scheme.

use std::fs;

use aps_animations::{displays::Displays, scenes};
use cargo_metadata::camino::Utf8Path;
use svgoat::{
    BuildError, Built, Registry, RenderCtx, Scene, StandardScene, SvgAsset, Theme, ThemeSpec,
    compile::frame,
};

use crate::TaskError;

/// A function that composes a scene.
type Compose = fn(&Registry, &Theme) -> Result<Built<StandardScene>, BuildError>;

/// The scenes the task draws, by their names.
const SCENES: [(&str, Compose); 20] = [
    ("balls-drop", scenes::balls_drop),
    ("blade-clean", scenes::blade_clean),
    ("box-freeze", |registry, theme| scenes::box_freeze(registry, theme, Displays::default())),
    ("box-preserve", scenes::box_preserve),
    ("box-retrieve", |registry, theme| scenes::box_retrieve(registry, theme, Displays::default())),
    ("centrifuge-spin", scenes::centrifuge_spin),
    ("ecosystem-photo", scenes::ecosystem_photo),
    ("ethanol-dose", scenes::ethanol_dose),
    ("extract-take", scenes::extract_take),
    ("extract-weigh", scenes::extract_weigh),
    ("fraction-weigh", scenes::fraction_weigh),
    ("leaf-wrap", scenes::leaf_wrap),
    ("packet-weigh", scenes::packet_weigh),
    ("tube-dried", |registry, theme| scenes::tube_dried(registry, theme, Displays::default())),
    ("tube-dry", |registry, theme| scenes::tube_dry(registry, theme, Displays::default())),
    ("tube-retrieve", scenes::tube_retrieve),
    ("tube-scan", scenes::tube_scan),
    ("vial-clamp", scenes::vial_clamp),
    ("vial-grind", scenes::vial_grind),
    ("wet-grind", scenes::wet_grind),
];

/// Returns the standard registry with the animations of `aps-animations` and
/// the drawings of the project folder `collection` over it, and the theme of
/// that folder.
fn cast(collection: &Utf8Path) -> Result<(Registry, Theme), TaskError> {
    let read = |path: &Utf8Path| {
        fs::read_to_string(path).map_err(|source| TaskError::Read { path: path.to_owned(), source })
    };
    let assets = collection.join("assets");
    let mut registry = Registry::standard();
    let listed = assets
        .read_dir_utf8()
        .map_err(|source| TaskError::Read { path: assets.clone(), source })?;
    for entry in listed {
        let entry = entry.map_err(|source| TaskError::Read { path: assets.clone(), source })?;
        let path = entry.path();
        if let Some(name) = path.file_stem() {
            let drawing = SvgAsset::parse(&read(path)?)
                .map_err(|source| TaskError::Drawing { path: path.to_owned(), source })?;
            registry.register_asset(name, drawing);
        }
    }
    aps_animations::register(&mut registry);
    let path = collection.join("theme.toml");
    let spec = toml::from_str::<ThemeSpec>(&read(&path)?)
        .map_err(|source| TaskError::ThemeFile { path: path.clone(), source })?;
    let theme = Theme::new(spec).map_err(|source| TaskError::Theme { path, source })?;
    Ok((registry, theme))
}

/// Writes into `output` the frames of the scene named `scene` at `instants`,
/// seconds into it, composed from the project folder `collection`.
pub(crate) fn write(
    collection: &Utf8Path,
    output: &Utf8Path,
    scene: &str,
    instants: &[&str],
) -> Result<(), TaskError> {
    let (_, compose) = SCENES
        .iter()
        .find(|(name, _)| *name == scene)
        .ok_or_else(|| TaskError::UnknownScene { scene: scene.to_owned() })?;
    let (registry, theme) = cast(collection)?;
    let composed = compose(&registry, &theme)
        .map_err(|source| TaskError::Scene { scene: scene.to_owned(), source: Box::new(source) })?
        .output;
    let length = composed.duration().as_secs_f64();
    fs::create_dir_all(output)
        .map_err(|source| TaskError::Write { path: output.to_owned(), source })?;
    for (index, instant) in instants.iter().enumerate() {
        let seconds = instant
            .parse::<f64>()
            .ok()
            .filter(|seconds| (0.0..=length).contains(seconds))
            .ok_or_else(|| {
                TaskError::Instant {
                    scene: scene.to_owned(),
                    instant: (*instant).to_owned(),
                    length,
                }
            })?;
        let options = RenderCtx {
            captions: false,
            prefix: format!("{scene}-{index}-"),
            ..RenderCtx::default()
        };
        let path = output.join(format!("{scene}-{index}.svg"));
        fs::write(&path, frame(composed.timeline(), seconds, &options).as_str())
            .map_err(|source| TaskError::Write { path, source })?;
    }
    Ok(())
}
