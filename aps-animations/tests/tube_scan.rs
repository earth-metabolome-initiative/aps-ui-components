//! The scene of the tube and scan against its fixture, the scene file of
//! `plans/animations/collection` that plays as approved.

use core::time::Duration;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use aps_animations::{motions, scenes};
use svgoat::{
    Built, InstanceSpec, Params, Rect, Registry, Scene, SceneBuilder, SceneSpec, Severity,
    StandardScene, SvgAsset, Theme, ThemeSpec, timeline::Pose,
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

/// Returns the registry of the collection, its drawings with the motions of the
/// crate, and its theme.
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
    motions::register(&mut registry);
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

#[test]
fn motions_refuse_a_step_shorter_than_their_beats() {
    let (registry, theme) = cast();
    let scene = |motion: &str, targets: &[&str], end: f64, params: Params| {
        SceneBuilder::new(
            "short",
            Rect::new(0.0, 0.0, 240.0, 240.0),
            Duration::from_secs(2),
            &registry,
            &theme,
        )
        .instance_spec(InstanceSpec::new("tube", "tube", [120.0, 58.0]).role("second"))
        .instance_spec(
            InstanceSpec::new("packet", "packet", [0.0, -20.0]).inside("tube").role("accent"),
        )
        .instance_spec(InstanceSpec::new("cap", "vented-cap", [120.0, 58.0]).role("second"))
        .instance("bracket", "scan-bracket", [62.0, 66.0])
        .instance("beam", "scan-line", [120.0, 72.0])
        .instance("check", "check", [186.0, 44.0])
        .step(motion, targets, 0.5, end, params)
        .build()
    };
    let refuses = |motion: &str, targets: &[&str], params: Params| {
        if let Err(error) = scene(motion, targets, 1.6, params.clone()) {
            panic!("`{motion}` refuses a step of 1.1 s, {error}");
        }
        assert!(scene(motion, targets, 0.6, params).is_err(), "`{motion}` takes a step of 0.1 s");
    };
    refuses("pop", &["check"], Params::new());
    refuses("drop-in", &["packet", "tube"], Params::new().with("fall", 20.0).with("part", "body"));
    refuses(
        "seat",
        &["cap", "tube"],
        Params::new().with("from", [95.0, -135.0]).with("hover", [7.0, -18.0]).with("part", "body"),
    );
    refuses("read-code", &["beam", "bracket"], Params::new().with("travel", 34.0));
}
