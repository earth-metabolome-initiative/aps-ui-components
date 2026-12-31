//! Still frames of the scenes of `aps-animations`.
//!
//! `cargo xtask stills <collection> <output> <scene> <seconds>...` composes
//! the scene named `scene` from the drawings, the theme and the cast of the
//! project folder `collection`, and writes its frame at each instant as
//! `<output>/<scene>-<n>.svg`, `n` counting the instants from 0. A frame is a
//! static SVG whose ids start with `<scene>-<n>-`, so several nest in one
//! page, and whose paints read the `--svgoat-` custom property of their role,
//! so the page that nests it sets its scheme. `-insect` after the name of a
//! scene draws it with an insect for its sample.
//!
//! `cargo xtask poses <collection>` plays the scenes of the lab with each
//! sample and writes where they leave it into `collection`, for the scenes that
//! open there. It is run again when a drawing or a scene of the lab changes.

use std::fs;

use aps_animations::{
    displays::Displays,
    scenes::{self, Poses, Sample, Stage},
};
use cargo_metadata::camino::{Utf8Path, Utf8PathBuf};
use svgoat::{
    BuildError, Built, Cast, Fill, Registry, RenderCtx, Scene, StandardScene, SvgAsset, Theme,
    ThemeSpec, compile::frame,
};

use crate::TaskError;

/// A function that composes a scene of a sample.
type Compose = fn(Stage<'_>, Sample) -> Result<Built<StandardScene>, BuildError>;

/// The scenes the task draws, by their names.
const SCENES: [(&str, Compose); 32] = [
    ("balls-drop", scenes::balls_drop),
    ("blade-clean", |stage, _| scenes::blade_clean(stage)),
    ("box-freeze", |stage, sample| scenes::box_freeze(stage, sample, Displays::default())),
    ("box-preserve", scenes::box_preserve),
    ("box-retrieve", |stage, sample| scenes::box_retrieve(stage, sample, Displays::default())),
    ("centrifuge-spin", scenes::centrifuge_spin),
    ("detail-photo-flower", |stage, _| scenes::detail_photo_flower(stage)),
    ("detail-photo-herbivory", |stage, _| scenes::detail_photo_herbivory(stage)),
    ("detail-photo-leaf", |stage, _| scenes::detail_photo_leaf(stage)),
    ("detail-photo-refuge", |stage, _| scenes::detail_photo_refuge(stage)),
    ("ecosystem-photo", |stage, _| scenes::ecosystem_photo(stage)),
    ("ethanol-dose", scenes::ethanol_dose),
    ("extract-take", scenes::extract_take),
    ("extract-weigh", scenes::extract_weigh),
    ("fraction-weigh", |stage, _| scenes::fraction_weigh(stage)),
    ("insect-catch", |stage, _| scenes::insect_catch(stage)),
    ("insect-place", |stage, _| scenes::insect_place(stage)),
    ("label-photo", |stage, _| scenes::label_photo(stage)),
    ("labelled-sample-photo", |stage, _| scenes::labelled_sample_photo(stage)),
    ("leaf-wrap", |stage, _| scenes::leaf_wrap(stage)),
    ("packet-weigh", scenes::packet_weigh),
    ("sample-photo", |stage, _| scenes::sample_photo(stage)),
    ("sample-video", |stage, _| scenes::sample_video(stage)),
    ("site-video", |stage, _| scenes::site_video(stage)),
    ("splat-recording", |stage, _| scenes::splat_recording(stage)),
    ("tube-dried", |stage, sample| scenes::tube_dried(stage, sample, Displays::default())),
    ("tube-dry", |stage, sample| scenes::tube_dry(stage, sample, Displays::default())),
    ("tube-retrieve", scenes::tube_retrieve),
    ("tube-scan", |stage, _| scenes::tube_scan(stage)),
    ("vial-clamp", scenes::vial_clamp),
    ("vial-grind", scenes::vial_grind),
    ("wet-grind", scenes::wet_grind),
];

/// The scenes that show an insect though their names do not end on it.
const INSECT: [&str; 2] = ["insect-catch", "insect-place"];

/// Returns the standard registry with the animations of `aps-animations` and
/// the drawings of the project folder `collection` over it, and the theme and
/// the cast of that folder.
fn project(collection: &Utf8Path) -> Result<(Registry, Theme, Cast), TaskError> {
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
    let path = collection.join("cast.toml");
    let cast =
        toml::from_str(&read(&path)?).map_err(|source| TaskError::CastFile { path, source })?;
    Ok((registry, theme, cast))
}

/// Returns the file of the project folder `collection` that keeps where the lab
/// leaves `sample`.
fn kept(collection: &Utf8Path, sample: Sample) -> Utf8PathBuf {
    collection.join(match sample {
        Sample::Filter => "poses/plant.toml",
        Sample::Insect => "poses/insect.toml",
    })
}

/// Returns `cast` with an insect for its sample.
fn caught(cast: Cast) -> Cast {
    cast.fill("sample", Fill::new("insect").view("dried", "dried-insect"))
}

/// Plays the scenes of the lab with every sample and writes where they leave
/// it into the folder `poses` of the project folder `collection`.
pub(crate) fn record(collection: &Utf8Path) -> Result<(), TaskError> {
    let (registry, theme, cast) = project(collection)?;
    for sample in Sample::ALL {
        let cast = match sample {
            Sample::Filter => cast.clone(),
            Sample::Insect => caught(cast.clone()),
        };
        let poses = Poses::played(&registry, &theme, &cast, sample).map_err(|source| {
            TaskError::Scene { scene: format!("{sample:?}"), source: Box::new(source) }
        })?;
        let path = kept(collection, sample);
        let text = toml::to_string(&poses)
            .map_err(|source| TaskError::Poses { path: path.clone(), source })?;
        fs::write(&path, text).map_err(|source| TaskError::Write { path, source })?;
    }
    Ok(())
}

/// Writes into `output` the frames of the scene named `scene` at `instants`,
/// seconds into it, composed from the project folder `collection`.
pub(crate) fn write(
    collection: &Utf8Path,
    output: &Utf8Path,
    scene: &str,
    instants: &[&str],
) -> Result<(), TaskError> {
    let (named, sample) = scene
        .strip_suffix("-insect")
        .map_or((scene, Sample::Filter), |named| (named, Sample::Insect));
    let (_, compose) = SCENES
        .iter()
        .find(|(name, _)| *name == named)
        .ok_or_else(|| TaskError::UnknownScene { scene: scene.to_owned() })?;
    let (registry, theme, mut cast) = project(collection)?;
    if sample == Sample::Insect || INSECT.contains(&named) {
        cast = caught(cast);
    }
    let path = kept(collection, sample);
    let poses = fs::read_to_string(&path)
        .map_err(|source| TaskError::Read { path: path.clone(), source })?;
    let poses = toml::from_str(&poses).map_err(|source| TaskError::PosesFile { path, source })?;
    let stage = Stage { registry: &registry, theme: &theme, cast: &cast, poses: &poses };
    let composed = compose(stage, sample)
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
