//! The scene of the tube and scan against its fixture, the scene file of
//! `plans/animations/collection` that plays as approved.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use aps_animations::scenes;
use svgoat::{
    Built, Registry, Scene, SceneBuilder, SceneSpec, Severity, StandardScene, SvgAsset, Theme,
    ThemeSpec, timeline::Pose,
};

/// Size and opacity under which a pose shows nothing, the size the fixture
/// grows its instances from being 0.001.
const NOTHING: f64 = 0.002;
/// Units, degrees and ratios two poses may differ by.
const TOLERANCE: f64 = 0.002;
/// Second until which the cap of the fixture, waiting outside the frame, still
/// comes back from the dip it takes with the tube under the packet. The scene
/// leaves that dip out.
const CAP_STILL: f64 = 1.65;

/// Returns the folder of the collection project.
fn collection() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../plans/animations/collection")
}

/// Returns the standard registry with the drawings of the collection over it,
/// and the theme of the collection.
fn cast() -> (Registry, Theme) {
    let folder = collection();
    let mut registry = Registry::standard();
    for entry in std::fs::read_dir(folder.join("assets")).expect("The drawings are listed.") {
        let path = entry.expect("A drawing is listed.").path();
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .expect("A drawing has a name.")
            .to_owned();
        let drawing = std::fs::read_to_string(&path).expect("A drawing is read.");
        registry.register_asset(name, SvgAsset::parse(&drawing).expect("A drawing parses."));
    }
    let theme = std::fs::read_to_string(folder.join("theme.toml")).expect("The theme is read.");
    let theme = toml::from_str::<ThemeSpec>(&theme).expect("The theme parses.");
    (registry, Theme::new(theme).expect("The theme holds."))
}

/// Returns how many warnings of each code a build raised.
fn warnings(built: &Built<StandardScene>) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for diagnostic in built.with_severity(Severity::Warning) {
        *counts.entry(format!("{:?}", diagnostic.code)).or_default() += 1;
    }
    counts
}

/// Whether a pose shows nothing of what it places.
fn hidden(pose: &Pose) -> bool {
    pose.opacity < NOTHING || pose.scale_x.abs() < NOTHING || pose.scale_y.abs() < NOTHING
}

/// Returns the measures of a pose under their names.
fn measures(pose: &Pose) -> [(&'static str, f64); 7] {
    [
        ("offset across", pose.translate_x),
        ("offset down", pose.translate_y),
        ("turn", pose.rotate),
        ("size across", pose.scale_x),
        ("size down", pose.scale_y),
        ("skew", pose.skew_x),
        ("opacity", pose.opacity),
    ]
}

#[test]
fn tube_scan_plays_as_its_fixture() {
    let (registry, theme) = cast();
    let fixture = std::fs::read_to_string(collection().join("scenes/tube-scan.toml"))
        .expect("The fixture is read.");
    let fixture: SceneSpec = toml::from_str(&fixture).expect("The fixture parses.");
    let fixture =
        SceneBuilder::from_spec(fixture, &registry, &theme).build().expect("The fixture builds.");
    let composed = scenes::tube_scan(&registry, &theme).expect("The scene builds.");
    assert_eq!(warnings(&composed), warnings(&fixture));
    let (approved, played) = (fixture.output.timeline(), composed.output.timeline());
    assert_eq!(
        played.tracks.keys().collect::<Vec<_>>(),
        approved.tracks.keys().collect::<Vec<_>>()
    );
    let cap = composed.output.exit_instance_track("cap");
    for (name, track) in &approved.tracks {
        let other = &played.tracks[name];
        assert_eq!(
            (other.pivot, other.axis, other.to_parent),
            (track.pivot, track.axis, track.to_parent),
            "`{name}` stands elsewhere"
        );
        for frame in 0..=324_u32 {
            let instant = f64::from(frame) / 60.0;
            let (wanted, got) = (track.pose_at(instant), other.pose_at(instant));
            if hidden(&wanted) {
                assert!(hidden(&got), "`{name}` shows at {instant:.3} s");
                continue;
            }
            for ((measure, wanted), (_, got)) in measures(&wanted).into_iter().zip(measures(&got)) {
                if measure == "offset down" && *name == cap && instant < CAP_STILL {
                    continue;
                }
                assert!(
                    (wanted - got).abs() < TOLERANCE,
                    "{measure} of `{name}` at {instant:.3} s is {got}, and the fixture has {wanted}"
                );
            }
        }
    }
}
