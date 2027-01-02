//! Still frames of the scenes of `aps-animations`.
//!
//! `cargo xtask stills <collection> <output> <scene> <seconds>...` composes
//! the scene named `scene` from the drawings, the theme and the cast of the
//! project folder `collection`, and writes its frame at each instant as
//! `<output>/<scene>-<n>.svg`, `n` counting the instants from 0. A frame is a
//! static SVG whose ids start with `<scene>-<n>-`, so several nest in one
//! page, and whose paints read the `--svgoat-` custom property of their role,
//! so the page that nests it sets its scheme. `-SAMPLE` after the name of a
//! scene draws it with the sample of `samples/SAMPLE.toml` in place of the
//! plant of the cast.
//!
//! `cargo xtask poses <collection>` plays the scenes of the lab with each
//! sample and writes where they leave it into `collection`, for the scenes that
//! open there, with the digest of what each was computed from. It is run again
//! when a drawing, a material or a scene of the lab changes. It fails when a
//! sample is left otherwise under the same digest.

use std::{collections::BTreeMap, fs, io::ErrorKind};

use aps_animations::{
    displays::Displays,
    scenes::{self, Lab, Poses, Stage},
};
use cargo_metadata::camino::{Utf8Path, Utf8PathBuf};
use svgoat::{
    BuildError, Built, Cast, Fill, Material, Registry, RenderCtx, Scene, StandardScene, SvgAsset,
    Theme, ThemeSpec, compile::frame,
};

use crate::TaskError;

/// A function that composes a scene.
type Compose = fn(Lab<'_>) -> Result<Built<StandardScene>, BuildError>;

/// The scenes the task draws, by their names.
const SCENES: [(&str, Compose); 32] = [
    ("balls-drop", scenes::balls_drop),
    ("blade-clean", |lab| scenes::blade_clean(lab.stage)),
    ("box-freeze", |lab| scenes::box_freeze(lab.stage, Displays::default())),
    ("box-preserve", |lab| scenes::box_preserve(lab.stage)),
    ("box-retrieve", |lab| scenes::box_retrieve(lab.stage, Displays::default())),
    ("centrifuge-spin", scenes::centrifuge_spin),
    ("detail-photo-flower", |lab| scenes::detail_photo_flower(lab.stage)),
    ("detail-photo-herbivory", |lab| scenes::detail_photo_herbivory(lab.stage)),
    ("detail-photo-leaf", |lab| scenes::detail_photo_leaf(lab.stage)),
    ("detail-photo-refuge", |lab| scenes::detail_photo_refuge(lab.stage)),
    ("ecosystem-photo", |lab| scenes::ecosystem_photo(lab.stage)),
    ("ethanol-dose", scenes::ethanol_dose),
    ("extract-take", scenes::extract_take),
    ("extract-weigh", scenes::extract_weigh),
    ("fraction-weigh", scenes::fraction_weigh),
    ("insect-catch", |lab| scenes::insect_catch(lab.stage)),
    ("insect-place", scenes::insect_place),
    ("label-photo", |lab| scenes::label_photo(lab.stage)),
    ("labelled-sample-photo", |lab| scenes::labelled_sample_photo(lab.stage)),
    ("leaf-wrap", |lab| scenes::leaf_wrap(lab.stage)),
    ("packet-weigh", |lab| scenes::packet_weigh(lab.stage)),
    ("sample-photo", |lab| scenes::sample_photo(lab.stage)),
    ("sample-video", |lab| scenes::sample_video(lab.stage)),
    ("site-video", |lab| scenes::site_video(lab.stage)),
    ("splat-recording", |lab| scenes::splat_recording(lab.stage)),
    ("tube-dried", |lab| scenes::tube_dried(lab.stage, Displays::default())),
    ("tube-dry", |lab| scenes::tube_dry(lab.stage, Displays::default())),
    ("tube-retrieve", |lab| scenes::tube_retrieve(lab.stage)),
    ("tube-scan", |lab| scenes::tube_scan(lab.stage)),
    ("vial-clamp", scenes::vial_clamp),
    ("vial-grind", scenes::vial_grind),
    ("wet-grind", scenes::wet_grind),
];

/// The sample of the cast of a project, which a scene shows whose name ends on
/// no sample.
const PLANT: &str = "plant";
/// The scenes that show an insect though their names do not end on it.
const INSECT: [&str; 2] = ["insect-catch", "insect-place"];
/// The fills of a cast, by key.
type Fills = BTreeMap<String, Fill>;

/// Returns the fills that the file `path` states.
fn fills(path: Utf8PathBuf) -> Result<Fills, TaskError> {
    let text = fs::read_to_string(&path)
        .map_err(|source| TaskError::Read { path: path.clone(), source })?;
    toml::from_str(&text).map_err(|source| TaskError::CastFile { path, source })
}

/// Returns the cast of the project folder `collection` with the sample
/// `sample`, whose file fills `sample` and `wrap` in place of the plant and
/// its filter.
fn cast(collection: &Utf8Path, sample: &str) -> Result<Cast, TaskError> {
    let mut filled = fills(collection.join("cast.toml"))?;
    if sample != PLANT {
        filled.retain(|key, _| key != "sample" && key != "wrap");
        filled.extend(fills(collection.join(format!("samples/{sample}.toml")))?);
    }
    Ok(filled.into_iter().fold(Cast::new(), |cast, (key, fill)| cast.fill(key, fill)))
}

/// Returns the names of the samples of the project folder `collection`, the
/// plant of its cast and those with a file of their own.
fn samples(collection: &Utf8Path) -> Result<Vec<String>, TaskError> {
    let folder = collection.join("samples");
    let failed = |source| TaskError::Read { path: folder.clone(), source };
    let mut names = vec![PLANT.to_owned()];
    for entry in folder.read_dir_utf8().map_err(failed)? {
        names.extend(entry.map_err(failed)?.path().file_stem().map(str::to_owned));
    }
    names.sort_unstable();
    Ok(names)
}

/// Returns the standard registry with the animations of `aps-animations` and
/// the drawings and the materials of the project folder `collection` over it,
/// and the theme of that folder.
fn project(collection: &Utf8Path) -> Result<(Registry, Theme), TaskError> {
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
    let path = collection.join("materials.toml");
    let materials: BTreeMap<String, Material> = toml::from_str(&read(&path)?)
        .map_err(|source| TaskError::MaterialsFile { path, source })?;
    for (name, material) in materials {
        registry.register_material(name, material);
    }
    Ok((registry, theme))
}

/// Returns the file of the project folder `collection` that keeps where the lab
/// leaves the sample `sample`.
fn kept(collection: &Utf8Path, sample: &str) -> Utf8PathBuf {
    collection.join(format!("poses/{sample}.toml"))
}

/// Returns the text of the file `path`, or none where there is no such file.
fn found(path: &Utf8Path) -> Result<Option<String>, TaskError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(source) if source.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(TaskError::Read { path: path.to_owned(), source }),
    }
}

/// Plays the scenes of the lab with every sample and writes where they leave
/// it into the folder `poses` of the project folder `collection`, and the
/// digests of [`Poses::inputs`] into the file `digests.toml` of
/// that project folder, by the names of the samples.
pub(crate) fn record(collection: &Utf8Path) -> Result<(), TaskError> {
    let (registry, theme) = project(collection)?;
    let listed = collection.join("digests.toml");
    let before: BTreeMap<String, [u8; 32]> = found(&listed)?
        .map(|text| toml::from_str(&text))
        .transpose()
        .map_err(|source| TaskError::DigestsFile { path: listed.clone(), source })?
        .unwrap_or_default();
    let mut digests = BTreeMap::new();
    for sample in samples(collection)? {
        let cast = cast(collection, &sample)?;
        let path = kept(collection, &sample);
        let failed = |source| TaskError::Scene { scene: sample.clone(), source: Box::new(source) };
        let inputs = Poses::inputs(&registry, &cast).map_err(failed)?;
        let poses = Poses::played(&registry, &theme, &cast, |_, _, _| ()).map_err(failed)?;
        let text = toml::to_string(&poses)
            .map_err(|source| TaskError::Poses { path: path.clone(), source })?;
        if before.get(&sample) == Some(&inputs) && found(&path)?.is_some_and(|kept| kept != text) {
            return Err(TaskError::SameDigest { sample });
        }
        fs::write(&path, text).map_err(|source| TaskError::Write { path, source })?;
        digests.insert(sample, inputs);
    }
    let text = toml::to_string(&digests)
        .map_err(|source| TaskError::Poses { path: listed.clone(), source })?;
    fs::write(&listed, text).map_err(|source| TaskError::Write { path: listed, source })
}

/// Writes into `output` the frames of the scene named `scene` at `instants`,
/// seconds into it, composed from the project folder `collection`.
pub(crate) fn write(
    collection: &Utf8Path,
    output: &Utf8Path,
    scene: &str,
    instants: &[&str],
) -> Result<(), TaskError> {
    let samples = samples(collection)?;
    let stated = samples.iter().find_map(|sample| {
        let named = scene.strip_suffix(sample.as_str())?.strip_suffix('-')?;
        Some((named, sample.as_str()))
    });
    let usual = if INSECT.contains(&scene) { "insect" } else { PLANT };
    let (named, sample) = stated.unwrap_or((scene, usual));
    let (_, compose) = SCENES
        .iter()
        .find(|(name, _)| *name == named)
        .ok_or_else(|| TaskError::UnknownScene { scene: scene.to_owned() })?;
    let (registry, theme) = project(collection)?;
    let cast = cast(collection, sample)?;
    let path = kept(collection, sample);
    let poses = fs::read_to_string(&path)
        .map_err(|source| TaskError::Read { path: path.clone(), source })?;
    let poses = toml::from_str(&poses).map_err(|source| TaskError::PosesFile { path, source })?;
    let stage = Stage { registry: &registry, theme: &theme, cast: &cast };
    let composed = compose(Lab { stage, poses: &poses })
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
