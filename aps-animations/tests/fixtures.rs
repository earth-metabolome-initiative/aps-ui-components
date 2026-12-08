//! The scenes against their fixtures, the scene files of
//! `plans/animations/collection` that play as approved.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use aps_animations::scenes;
use svgoat::{
    BuildError, Built, Registry, Scene, SceneBuilder, SceneSpec, Severity, StandardScene, SvgAsset,
    Theme, ThemeSpec,
    timeline::{Pose, Track},
};

/// Size and opacity under which a pose shows nothing, the size the fixture
/// grows its instances from being 0.001.
const NOTHING: f64 = 0.002;
/// Units, degrees and ratios two poses may differ by.
const TOLERANCE: f64 = 0.002;
/// Instants compared in a second.
const RATE: u32 = 60;

/// A measure of a track that a scene plays otherwise than its fixture, by the
/// track, the measure and the seconds between which the two differ.
type Difference = (&'static str, &'static str, f64, f64);

/// Returns the folder of the collection project.
fn collection() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../plans/animations/collection")
}

/// Returns the standard registry with the animations of the crate and the
/// drawings of the collection over it, and the theme of the collection.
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
    aps_animations::register(&mut registry);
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

/// Returns the numbers that place a track, its pivot, its axis and the way to
/// what holds it.
fn placement(track: &Track) -> [f64; 9] {
    let [across, down, skew, shear, east, south] = track.to_parent.matrix();
    [track.pivot.x, track.pivot.y, track.axis, across, down, skew, shear, east, south]
}

/// Asserts that the scene `compose` returns plays as the fixture `name`, with
/// the same tracks and those of `added`, each placed alike, the same warnings,
/// and the same pose wherever the fixture shows a track, but for
/// `differences`.
fn plays_as_its_fixture(
    name: &str,
    compose: fn(&Registry, &Theme) -> Result<Built<StandardScene>, BuildError>,
    differences: &[Difference],
    added: &[&str],
) {
    let (registry, theme) = cast();
    let fixture = std::fs::read_to_string(collection().join(format!("scenes/{name}.toml")))
        .expect("The fixture is read.");
    let fixture: SceneSpec = toml::from_str(&fixture).expect("The fixture parses.");
    let fixture =
        SceneBuilder::from_spec(fixture, &registry, &theme).build().expect("The fixture builds.");
    let composed = compose(&registry, &theme).expect("The scene builds.");
    assert_eq!(warnings(&composed), warnings(&fixture));
    let (approved, played) = (fixture.output.timeline(), composed.output.timeline());
    assert_eq!(
        played.tracks.keys().filter(|track| !added.contains(&track.as_str())).collect::<Vec<_>>(),
        approved.tracks.keys().collect::<Vec<_>>()
    );
    let frames = fixture.output.spec().duration.as_millis() * u128::from(RATE) / 1000;
    let frames = u32::try_from(frames).expect("The fixture is short.");
    for (name, track) in &approved.tracks {
        let other = &played.tracks[name];
        for (wanted, got) in placement(track).into_iter().zip(placement(other)) {
            assert!(
                (wanted - got).abs() < TOLERANCE,
                "`{name}` stands at {got}, and the fixture has {wanted}"
            );
        }
        for frame in 0..=frames {
            let instant = f64::from(frame) / f64::from(RATE);
            let (wanted, got) = (track.pose_at(instant), other.pose_at(instant));
            if hidden(&wanted) {
                assert!(hidden(&got), "`{name}` shows at {instant:.3} s");
                continue;
            }
            for ((measure, wanted), (_, got)) in measures(&wanted).into_iter().zip(measures(&got)) {
                let differs = differences.iter().any(|&(track, differing, from, until)| {
                    track == name && differing == measure && (from..until).contains(&instant)
                });
                assert!(
                    differs || (wanted - got).abs() < TOLERANCE,
                    "{measure} of `{name}` at {instant:.3} s is {got}, and the fixture has {wanted}"
                );
            }
        }
    }
}

/// The cap of the fixture, waiting outside the frame, comes back until 1.65 s
/// from the dip it takes with the tube under the packet, and the scene leaves
/// that dip out. From 2.1 s the scene screws the cap on, its ribs going round
/// its grip, where the fixture pushes it down onto a tube that gives under it
/// until 2.8 s.
#[test]
fn tube_scan_plays_as_its_fixture() {
    plays_as_its_fixture(
        "tube-scan",
        scenes::tube_scan,
        &[
            ("cap", "offset down", 0.0, 1.65),
            ("cap", "offset across", 2.1, 2.8),
            ("cap", "offset down", 2.1, 2.8),
            ("cap", "turn", 2.1, 2.8),
            ("tube--part-body", "offset down", 2.4, 2.8),
        ],
        &[
            "cap--part-rib-0",
            "cap--part-rib-1",
            "cap--part-rib-2",
            "cap--part-rib-3",
            "cap--part-rib-4",
        ],
    );
}

#[test]
fn ecosystem_photo_plays_as_its_fixture() {
    plays_as_its_fixture("ecosystem-photo", scenes::ecosystem_photo, &[], &[]);
}

#[test]
fn sample_photo_plays_as_its_fixture() {
    plays_as_its_fixture("sample-photo", scenes::sample_photo, &[], &[]);
}

#[test]
fn labelled_sample_photo_plays_as_its_fixture() {
    plays_as_its_fixture("labelled-sample-photo", scenes::labelled_sample_photo, &[], &[]);
}

#[test]
fn detail_photo_flower_plays_as_its_fixture() {
    plays_as_its_fixture("detail-photo-flower", scenes::detail_photo_flower, &[], &[]);
}

#[test]
fn detail_photo_herbivory_plays_as_its_fixture() {
    plays_as_its_fixture("detail-photo-herbivory", scenes::detail_photo_herbivory, &[], &[]);
}

#[test]
fn detail_photo_leaf_plays_as_its_fixture() {
    plays_as_its_fixture("detail-photo-leaf", scenes::detail_photo_leaf, &[], &[]);
}

#[test]
fn detail_photo_refuge_plays_as_its_fixture() {
    plays_as_its_fixture("detail-photo-refuge", scenes::detail_photo_refuge, &[], &[]);
}

#[test]
fn label_photo_plays_as_its_fixture() {
    plays_as_its_fixture("label-photo", scenes::label_photo, &[], &[]);
}

#[test]
fn blade_clean_plays_as_its_fixture() {
    plays_as_its_fixture("blade-clean", scenes::blade_clean, &[], &[]);
}

#[test]
fn leaf_cut_scalpel_plays_as_its_fixture() {
    plays_as_its_fixture("leaf-cut-scalpel", scenes::leaf_cut_scalpel, &[], &[]);
}

#[test]
fn leaf_wrap_plays_as_its_fixture() {
    plays_as_its_fixture("leaf-wrap", scenes::leaf_wrap, &[], &[]);
}

/// The lid of the fixture waits outside the frame in plain sight, and dips
/// there with the box under the tube until 3.2 s. The scene seats the lid with
/// the standard `seat`, which keeps it hidden until 3.1 s and shows it by
/// 3.2 s, and leaves that dip out.
#[test]
fn box_preserve_plays_as_its_fixture() {
    plays_as_its_fixture(
        "box-preserve",
        scenes::box_preserve,
        &[("lid", "opacity", 0.0, 3.2), ("lid", "offset down", 2.8, 3.2)],
        &[],
    );
}

#[test]
fn box_freeze_plays_as_its_fixture() {
    plays_as_its_fixture("box-freeze", scenes::box_freeze, &[], &[]);
}

#[test]
fn box_retrieve_plays_as_its_fixture() {
    plays_as_its_fixture("box-retrieve", scenes::box_retrieve, &[], &[]);
}

#[test]
fn vial_box_retrieve_plays_as_its_fixture() {
    plays_as_its_fixture("vial-box-retrieve", scenes::vial_box_retrieve, &[], &[]);
}

#[test]
fn tube_retrieve_plays_as_its_fixture() {
    plays_as_its_fixture("tube-retrieve", scenes::tube_retrieve, &[], &[]);
}

#[test]
fn tube_dry_plays_as_its_fixture() {
    plays_as_its_fixture("tube-dry", scenes::tube_dry, &[], &[]);
}

#[test]
fn tube_dried_plays_as_its_fixture() {
    plays_as_its_fixture("tube-dried", scenes::tube_dried, &[], &[]);
}

#[test]
fn packet_weigh_plays_as_its_fixture() {
    plays_as_its_fixture("packet-weigh", scenes::packet_weigh, &[], &[]);
}

#[test]
fn balls_drop_plays_as_its_fixture() {
    plays_as_its_fixture("balls-drop", scenes::balls_drop, &[], &[]);
}

#[test]
fn fraction_weigh_plays_as_its_fixture() {
    plays_as_its_fixture("fraction-weigh", scenes::fraction_weigh, &[], &[]);
}

#[test]
fn system_scan_plays_as_its_fixture() {
    plays_as_its_fixture("system-scan", scenes::system_scan, &[], &[]);
}

/// The scene hides the vial seen from above by its opacity while the vial
/// shows from its side, and thins it to a line on the way, where the fixture
/// keeps it in sight at a thousandth of its height. The camera of the scene
/// goes level to the vial seen from its side, which keeps its size before it
/// shows. The camera of the fixture rests 65.934 units higher, on the middle
/// of the cap of that vial, which is a thousandth of its height as the camera
/// comes, until it has gone on to the holder at 4.35 s.
#[test]
fn vial_place_plays_as_its_fixture() {
    plays_as_its_fixture(
        "vial-place",
        scenes::vial_place,
        &[
            ("cap", "size down", 1.45, 3.6),
            ("cap", "opacity", 1.6, 3.45),
            ("camera--frame", "offset down", 0.7, 4.35),
        ],
        &[],
    );
}

/// The camera of `vial-place` goes across from the box to the vial seen from
/// its side and on to the holder, and stays level, which shows that vial
/// whole.
#[test]
fn vial_place_keeps_its_camera_level() {
    let (registry, theme) = cast();
    let composed = scenes::vial_place(&registry, &theme).expect("The scene builds.");
    let frames = composed.output.spec().duration.as_millis() * u128::from(RATE) / 1000;
    let frames = u32::try_from(frames).expect("The scene is short.");
    let camera = &composed.output.timeline().tracks["camera--frame"];
    for frame in 0..=frames {
        let instant = f64::from(frame) / f64::from(RATE);
        let down = camera.pose_at(instant).translate_y;
        assert!(down.abs() < TOLERANCE, "The camera is {down} units down at {instant:.3} s");
    }
}
