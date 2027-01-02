//! The scenes against their fixtures, the scene files of
//! `plans/animations/collection` that play as approved.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

use aps_animations::{
    displays::{Celsius, Displays, Hours},
    models::{self, DrawingId, ModelError, ModelView},
    playlists,
    scenes::{
        self, Carried, Cell, Content, Holder, Lab, LabScene, Part, Polarity, Poses, Seat, Solvents,
        Stage, VialBox,
    },
};
use svgoat::{
    Asset as _, BuildError, Built, CameraMove, Cast, DiagnosticCode, Dissolve, Drawn, Easing, Fade,
    FadeOut, Fill, InstanceSpec, Join, Material, MoveFade, MoveFadeOut, Position, Rect, Reframe,
    Registry, Scene, SceneBuilder, SceneSpec, SceneState, Severity, StandardScene, SvgAsset, Theme,
    ThemeSpec,
    animation::parse_easing,
    state::{CameraState, DifferenceKind},
    timeline::{Pose, Strokes, Track},
};

/// Size and opacity under which a pose shows nothing, the size the fixture
/// grows its instances from being 0.001.
const NOTHING: f64 = 0.002;
/// Units, degrees and ratios two poses may differ by.
const TOLERANCE: f64 = 0.002;
/// Instants compared in a second.
const RATE: u32 = 60;
/// Codes of the warnings that count the steps and the instances a scene is
/// stated in, which a scene of the crate and its fixture state otherwise for
/// one motion.
const STATED: [&str; 4] = ["Brief", "Crowded", "Rushed", "Speeding"];

/// A measure of a track that a scene plays otherwise than its fixture, by the
/// track, the measure and the seconds between which the two differ.
type Difference = (&'static str, &'static str, f64, f64);

/// Returns the folder of the collection project.
fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../plans/animations/collection")
}

/// Returns the text of the file `name` of the project.
fn text(name: &str) -> String {
    std::fs::read_to_string(folder().join(name)).expect("A file of the project is read.")
}

/// A sample of the project, by the file of its fills and the file of its poses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sample {
    /// Parts of a plant in a coffee filter.
    Filter,
    /// A whole insect.
    Insect,
    /// Soil in a paper bag, which no scene knows of.
    Soil,
}

impl Sample {
    /// Every sample.
    const ALL: [Self; 3] = [Self::Filter, Self::Insect, Self::Soil];

    /// Returns the name of its files.
    const fn name(self) -> &'static str {
        match self {
            Self::Filter => "plant",
            Self::Insect => "insect",
            Self::Soil => "soil",
        }
    }
}

/// The collection project, with what its scenes are composed from.
struct Collection {
    /// The standard registry with the animations of the crate and the drawings
    /// of the project over it.
    registry: Registry,
    /// The theme of the project.
    theme: Theme,
    /// The cast of the project with each of [`Sample::ALL`].
    casts: [Cast; 3],
    /// Where the lab leaves each of [`Sample::ALL`].
    poses: [Poses; 3],
}

impl Collection {
    /// Reads the project. The links among its drawings are left out, since they
    /// lead to those the crate registers itself.
    fn read() -> Self {
        let mut registry = Registry::standard();
        for entry in std::fs::read_dir(folder().join("assets")).expect("The drawings are listed.") {
            let path = entry.expect("A drawing is listed.").path();
            if path.is_symlink() {
                continue;
            }
            let name = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .expect("A drawing has a name.")
                .to_owned();
            let drawing = std::fs::read_to_string(&path).expect("A drawing is read.");
            registry.register_asset(name, SvgAsset::parse(&drawing).expect("A drawing parses."));
        }
        aps_animations::register(&mut registry);
        let theme = toml::from_str::<ThemeSpec>(&text("theme.toml")).expect("The theme parses.");
        let materials: BTreeMap<String, Material> =
            toml::from_str(&text("materials.toml")).expect("The materials parse.");
        for (name, material) in materials {
            registry.register_material(name, material);
        }
        let fills = |name: &str| -> BTreeMap<String, Fill> {
            toml::from_str(&text(name)).expect("The fills parse.")
        };
        let casts = Sample::ALL.map(|sample| {
            let mut filled = fills("cast.toml");
            if sample != Sample::Filter {
                filled.retain(|key, _| key != "sample" && key != "wrap");
                filled.extend(fills(&format!("samples/{}.toml", sample.name())));
            }
            filled.into_iter().fold(Cast::new(), |cast, (key, fill)| cast.fill(key, fill))
        });
        let poses = Sample::ALL.map(|sample| {
            toml::from_str(&text(&format!("poses/{}.toml", sample.name())))
                .expect("The poses parse.")
        });
        Self { registry, theme: Theme::new(theme).expect("The theme holds."), casts, poses }
    }

    /// Returns what the scenes of `sample` are composed from.
    fn stage(&self, sample: Sample) -> Stage<'_> {
        // The discriminant is the place of the sample in `Sample::ALL`.
        let cast = &self.casts[sample as usize];
        Stage { registry: &self.registry, theme: &self.theme, cast }
    }

    /// Returns what the scenes of the lab that need poses are composed from,
    /// for `sample`.
    fn lab(&self, sample: Sample) -> Lab<'_> {
        // The discriminant is the place of the sample in `Sample::ALL`.
        Lab { stage: self.stage(sample), poses: &self.poses[sample as usize] }
    }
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

/// Where a scene departs from its fixture.
#[derive(Clone, Copy, Default)]
struct Departures<'a> {
    /// The measures the scene plays otherwise.
    differences: &'a [Difference],
    /// The tracks the fixture lacks, each by the start of its name.
    added: &'a [&'a str],
    /// The tracks of the fixture the scene leaves out.
    left: &'a [&'a str],
    /// The tracks that stand otherwise, their drawing being another.
    placed: &'a [&'a str],
    /// The tracks that bodies move, or what bears them, which are not held
    /// against the fixture.
    moved: &'a [&'a str],
    /// How many warnings of a code the scene raises over those of the
    /// fixture.
    warned: &'a [(&'a str, usize)],
}

/// Asserts that the scene `compose` returns plays as the fixture `name`, with
/// the same tracks and those of `added`, each placed alike, the same warnings,
/// and the same pose wherever the fixture shows a track, but for
/// `differences`.
fn plays_as_its_fixture(
    name: &str,
    compose: impl Fn(&Collection) -> Result<Built<StandardScene>, BuildError>,
    differences: &[Difference],
    added: &[&str],
) {
    departs_from_its_fixture(
        name,
        compose,
        Departures { differences, added, ..Departures::default() },
    );
}

/// Asserts that the scene `compose` returns plays as the fixture `name` but
/// for `departures`. It has the tracks of the fixture but those left out, and
/// those added, each placed alike unless it is listed as placed otherwise,
/// the warnings of the fixture and those listed, and the same pose wherever
/// the fixture shows a track, but for the differences. The warnings of
/// [`STATED`] are left out.
fn departs_from_its_fixture(
    name: &str,
    compose: impl Fn(&Collection) -> Result<Built<StandardScene>, BuildError>,
    Departures { differences, added, left, placed, moved, warned }: Departures<'_>,
) {
    let collection = Collection::read();
    let fixture = std::fs::read_to_string(folder().join(format!("scenes/{name}.toml")))
        .expect("The fixture is read.");
    let fixture: SceneSpec = toml::from_str(&fixture).expect("The fixture parses.");
    let fixture = SceneBuilder::from_spec(fixture, &collection.registry, &collection.theme)
        .cast(&collection.casts[0])
        .build()
        .expect("The fixture builds.");
    let composed = compose(&collection).expect("The scene builds.");
    let (mut raised, mut plays) = (warnings(&fixture), warnings(&composed));
    for &(code, count) in warned {
        *raised.entry(code.to_owned()).or_default() += count;
    }
    for code in STATED {
        raised.remove(code);
        plays.remove(code);
    }
    assert_eq!(plays, raised);
    let (approved, played) = (fixture.output.timeline(), composed.output.timeline());
    let kept = || approved.tracks.iter().filter(|(track, _)| !left.contains(&track.as_str()));
    assert_eq!(
        played
            .tracks
            .keys()
            .filter(|track| !added.iter().any(|start| track.starts_with(start)))
            .collect::<Vec<_>>(),
        kept().map(|(track, _)| track).collect::<Vec<_>>()
    );
    let frames = fixture.output.spec().duration.as_millis() * u128::from(RATE) / 1000;
    let frames = u32::try_from(frames).expect("The fixture is short.");
    for (name, track) in kept().filter(|(track, _)| !moved.contains(&track.as_str())) {
        let other = &played.tracks[name];
        for (wanted, got) in placement(track).into_iter().zip(placement(other)) {
            assert!(
                placed.contains(&name.as_str()) || (wanted - got).abs() < TOLERANCE,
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
        |collection| scenes::tube_scan(collection.stage(Sample::Filter)),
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
    plays_as_its_fixture(
        "ecosystem-photo",
        |collection| scenes::ecosystem_photo(collection.stage(Sample::Filter)),
        &[],
        &[],
    );
}

/// The tracks of the bodies of the plant that the fixture, which keys its top
/// alone, lacks.
const PLANT_BODIES: [&str; 6] = [
    "plant--bend-",
    "plant--part-flower",
    "plant--part-leaf",
    "plant--part-left",
    "plant--part-stalk",
    "plant--part-under",
];
/// Second at which the breath of wind pushes the plant hardest.
const GUST: f64 = 0.55;
/// Units of its drawing the flower goes aside by in the gust, at least.
const LEAN: f64 = 2.0;
/// Units and degrees a part of the plant may stand from its drawing when the
/// scene ends.
const AT_REST: f64 = 0.1;

/// Asserts that the scene `compose` returns plays as the fixture `name` around
/// a plant of bodies, which the wind moves in place of the keys of the fixture
/// on its top, with each thing of `borne` riding it. The flower leans aside in
/// the gust, and the flower and the left leaf stand as drawn when the scene
/// ends.
fn photographs_as_its_fixture(
    name: &str,
    compose: impl Fn(&Collection) -> Result<Built<StandardScene>, BuildError>,
    borne: &[&str],
) {
    let moved = [&["plant--part-top"], borne].concat();
    departs_from_its_fixture(
        name,
        &compose,
        Departures { added: &PLANT_BODIES, moved: &moved, ..Departures::default() },
    );
    let collection = Collection::read();
    let built = compose(&collection).expect("The scene builds.");
    let timeline = built.output.timeline();
    let end = built.output.spec().duration.as_secs_f64();
    let flower = &timeline.tracks["plant--part-flower"];
    let aside = flower.pose_at(GUST).translate_x;
    assert!(aside > LEAN, "the flower goes {aside} aside in the gust");
    for track in [flower, &timeline.tracks["plant--part-left"]] {
        let pose = track.pose_at(end);
        for (measure, value) in [("across", pose.translate_x), ("turned", pose.rotate)] {
            assert!(value.abs() < AT_REST, "a part of the plant ends {value} {measure}");
        }
    }
}

#[test]
fn sample_photo_plays_as_its_fixture() {
    photographs_as_its_fixture(
        "sample-photo",
        |collection| scenes::sample_photo(collection.stage(Sample::Filter)),
        &[],
    );
}

#[test]
fn labelled_sample_photo_plays_as_its_fixture() {
    photographs_as_its_fixture(
        "labelled-sample-photo",
        |collection| scenes::labelled_sample_photo(collection.stage(Sample::Filter)),
        &[],
    );
}

#[test]
fn detail_photo_flower_plays_as_its_fixture() {
    photographs_as_its_fixture(
        "detail-photo-flower",
        |collection| scenes::detail_photo_flower(collection.stage(Sample::Filter)),
        &["feature"],
    );
}

#[test]
fn detail_photo_herbivory_plays_as_its_fixture() {
    photographs_as_its_fixture(
        "detail-photo-herbivory",
        |collection| scenes::detail_photo_herbivory(collection.stage(Sample::Filter)),
        &["feature"],
    );
}

#[test]
fn detail_photo_leaf_plays_as_its_fixture() {
    photographs_as_its_fixture(
        "detail-photo-leaf",
        |collection| scenes::detail_photo_leaf(collection.stage(Sample::Filter)),
        &[],
    );
}

#[test]
fn detail_photo_refuge_plays_as_its_fixture() {
    photographs_as_its_fixture(
        "detail-photo-refuge",
        |collection| scenes::detail_photo_refuge(collection.stage(Sample::Filter)),
        &["feature"],
    );
}

#[test]
fn label_photo_plays_as_its_fixture() {
    photographs_as_its_fixture(
        "label-photo",
        |collection| scenes::label_photo(collection.stage(Sample::Filter)),
        &[],
    );
}

#[test]
fn blade_clean_plays_as_its_fixture() {
    plays_as_its_fixture(
        "blade-clean",
        |collection| scenes::blade_clean(collection.stage(Sample::Filter)),
        &[],
        &[],
    );
}

/// The starts of the names of the tracks of a leaf cut that its fixture
/// lacks, the bodies of the plant, the stump the cut leaves on it and what
/// holds the freed leaf.
const CUT_BODIES: [&str; 5] =
    ["leaf--held", "plant--bend-", "plant--part-flower", "plant--part-left", "plant--stump-"];
/// The tracks of a leaf cut that bodies move.
const CUT_MOVED: [&str; 5] =
    ["filter", "leaf", "plant--part-leaf", "plant--part-stalk", "plant--part-top"];

/// Asserts that the leaf cut `compose` returns plays as the fixture `name`
/// around a plant and a filter of bodies. The fixture keeps a second leaf on
/// the plant until the cut, and the scene leaves it out, since its cut frees
/// the leaf of the plant itself. The leaf ends inside the filter and its
/// stalk rises without it.
fn cuts_the_leaf_as_its_fixture(
    name: &str,
    compose: impl Fn(&Collection) -> Result<Built<StandardScene>, BuildError>,
) {
    departs_from_its_fixture(
        name,
        &compose,
        Departures {
            added: &CUT_BODIES,
            left: &["leaf-held"],
            moved: &CUT_MOVED,
            ..Departures::default()
        },
    );
    drops_its_part_into_the_filter(compose, "leaf", "stalk", 2.0);
}

#[test]
fn leaf_cut_scalpel_plays_as_its_fixture() {
    cuts_the_leaf_as_its_fixture("leaf-cut-scalpel", |collection| {
        scenes::leaf_cut_scalpel(collection.stage(Sample::Filter))
    });
}

#[test]
fn leaf_cut_scissors_plays_as_its_fixture() {
    cuts_the_leaf_as_its_fixture("leaf-cut-scissors", |collection| {
        scenes::leaf_cut_scissors(collection.stage(Sample::Filter))
    });
}

/// Returns the scene `compose` composes, whose cut frees the part `part` of
/// the plant. Asserts that the part lies inside the filter and that every
/// body is at rest as the scene ends.
fn lands_its_part_in_the_filter(
    compose: impl Fn(&Collection) -> Result<Built<StandardScene>, BuildError>,
    part: &str,
) -> Built<StandardScene> {
    let collection = Collection::read();
    let composed = compose(&collection).expect("The scene builds.");
    assert_eq!(warnings(&composed).get("Settling"), None, "A body moves as the scene ends");
    let exit = composed.output.exit_state();
    let holder = exit.instances.get(part).and_then(|freed| freed.inside.as_deref());
    assert_eq!(holder, Some("filter"), "The {part} ends inside the filter");
    composed
}

/// Asserts that the cut of the scene `compose` returns frees the part `part`
/// of the plant, which lies inside the filter as the scene ends, that the
/// part `sprung` of the plant, which hung or was bent over with it, ends
/// turned back by more than a degree from where it was at `hung` seconds, and
/// that every body is at rest as the scene ends.
fn drops_its_part_into_the_filter(
    compose: impl Fn(&Collection) -> Result<Built<StandardScene>, BuildError>,
    part: &str,
    sprung: &str,
    hung: f64,
) {
    let composed = lands_its_part_in_the_filter(compose, part);
    let springs = &composed.output.timeline().tracks[&format!("plant--part-{sprung}")];
    let instants = instants(&composed);
    let (bent, risen) =
        (springs.pose_at(hung).rotate, springs.pose_at(instants[instants.len() - 1]).rotate);
    assert!(
        risen < bent - 1.0,
        "The {sprung} is turned {bent} degrees with the {part} and {risen} without it"
    );
}

#[test]
fn flower_cut_scalpel_drops_the_flower_into_the_filter() {
    drops_its_part_into_the_filter(
        |collection| scenes::flower_cut_scalpel(collection.stage(Sample::Filter)),
        "flower",
        "stalk",
        2.0,
    );
}

#[test]
fn fruit_cut_scissors_drops_the_fruit_into_the_filter() {
    drops_its_part_into_the_filter(
        |collection| scenes::fruit_cut_scissors(collection.stage(Sample::Filter)),
        "fruit",
        "stalk",
        2.0,
    );
}

#[test]
fn fruit_cut_scalpel_drops_the_fruit_into_the_filter() {
    drops_its_part_into_the_filter(
        |collection| scenes::fruit_cut_scalpel(collection.stage(Sample::Filter)),
        "fruit",
        "stalk",
        2.0,
    );
}

#[test]
fn root_cut_scissors_drops_the_root_into_the_filter() {
    drops_its_part_into_the_filter(
        |collection| scenes::root_cut_scissors(collection.stage(Sample::Filter)),
        "root",
        "roots",
        2.4,
    );
}

#[test]
fn root_cut_scalpel_drops_the_root_into_the_filter() {
    drops_its_part_into_the_filter(
        |collection| scenes::root_cut_scalpel(collection.stage(Sample::Filter)),
        "root",
        "roots",
        2.4,
    );
}

/// The gouge of `bark-cut-gouge` sets its edge on the upper end of the strip
/// of bark by 1.95 s and reaches the far end at 2.24 s, where it cuts the
/// strip free. Until then the strip turns out of the trunk on its far end,
/// by more than 10 degrees, and once free it ends inside the filter that
/// stands beside the trunk.
#[test]
fn bark_cut_gouge_levers_the_bark_into_the_filter() {
    let composed = lands_its_part_in_the_filter(bark_cut_gouge, "bark");
    let strip = &composed.output.timeline().tracks["plant--part-bark"];
    let (grown, levered) = (strip.pose_at(1.94).rotate, strip.pose_at(2.23).rotate);
    assert!(
        levered > grown + 10.0,
        "The strip is turned {grown} degrees as it grows and {levered} as the gouge cuts it"
    );
}

/// The lifted plant of `root-cut-scalpel` opens upright and turns on its way
/// to the cut while its roots trail it. Through the 0.9 s before the cut the
/// plant stays where it is and the roots hang still by their weight, the way
/// they are drawn.
#[test]
fn root_cut_scalpel_keeps_the_roots_hanging() {
    /// Degrees the roots may hang off the way they are drawn.
    const OFF: f64 = 3.0;
    /// Degrees the roots may turn by while they hang.
    const STILL: f64 = 0.5;
    let collection = Collection::read();
    let composed =
        scenes::root_cut_scalpel(collection.stage(Sample::Filter)).expect("The scene builds.");
    let tracks = &composed.output.timeline().tracks;
    let (plant, roots, grown) =
        (&tracks["plant"], &tracks["plant--part-roots"], &tracks["plant--part-root"]);
    let instants = instants(&composed);
    let upright = plant.pose_at(instants[0]).rotate;
    assert!(upright.abs() < TOLERANCE, "The plant is turned {upright} degrees as the scene starts");
    let cut = instants
        .iter()
        .copied()
        .find(|&instant| hidden(&grown.pose_at(instant)))
        .expect("The root leaves the plant.");
    let placed = measures(&plant.pose_at(cut));
    let tilted = plant.pose_at(cut).rotate;
    assert!(tilted.abs() > 45.0, "The plant is turned {tilted} degrees at the cut");
    let hung = tilted + roots.pose_at(cut - 0.9).rotate;
    assert!(hung.abs() < OFF, "The roots hang {hung} degrees off before the cut");
    for &instant in instants.iter().filter(|&&instant| cut - 0.9 <= instant && instant < cut) {
        let hangs = tilted + roots.pose_at(instant).rotate;
        assert!(
            (hangs - hung).abs() < STILL,
            "The roots hang {hangs} degrees off at {instant:.3} s, and {hung} before"
        );
        for ((measure, got), (_, wanted)) in
            measures(&plant.pose_at(instant)).into_iter().zip(placed)
        {
            assert!(
                (got - wanted).abs() < TOLERANCE,
                "The {measure} of the plant is {got} at {instant:.3} s, and {wanted} at the cut"
            );
        }
    }
}

/// The flower of `flower-cut-scalpel` is bent over, and held there, while the
/// scalpel is on the stem, and the scalpel is back where it waits by the time
/// the filter carries the flower away.
#[test]
fn flower_cut_scalpel_bends_the_plant_under_the_scalpel() {
    /// Degrees the flower may turn by while it is held.
    const HELD: f64 = 1.0;
    let collection = Collection::read();
    let composed =
        scenes::flower_cut_scalpel(collection.stage(Sample::Filter)).expect("The scene builds.");
    let tracks = &composed.output.timeline().tracks;
    let (grown, scalpel) = (&tracks["plant--part-flower"], &tracks["scalpel"]);
    let instants = instants(&composed);
    let cut = instants
        .iter()
        .copied()
        .find(|&instant| hidden(&grown.pose_at(instant)))
        .expect("The flower leaves the plant.");
    let met = cut - 0.45;
    let bent = grown.pose_at(met).rotate;
    assert!(bent > 20.0, "The flower is turned {bent} degrees as the scalpel meets the stem");
    for &instant in instants.iter().filter(|&&instant| met <= instant && instant < cut) {
        let turned = grown.pose_at(instant).rotate;
        assert!(
            (turned - bent).abs() < HELD,
            "The flower is turned {turned} degrees at {instant:.3} s, and {bent} as the scalpel meets the stem"
        );
    }
    let waits = scalpel.pose_at(0.0);
    for &instant in instants.iter().filter(|&&instant| (3.5..=3.7).contains(&instant)) {
        for ((measure, got), (_, wanted)) in
            measures(&scalpel.pose_at(instant)).into_iter().zip(measures(&waits))
        {
            assert!(
                (got - wanted).abs() < TOLERANCE,
                "The {measure} of the scalpel is {got} at {instant:.3} s, and {wanted} where it waits"
            );
        }
    }
}

#[test]
fn leaf_wrap_plays_as_its_fixture() {
    plays_as_its_fixture(
        "leaf-wrap",
        |collection| scenes::leaf_wrap(collection.stage(Sample::Filter)),
        &[],
        &[],
    );
}

/// The lid of the fixture waits outside the frame in plain sight, and dips
/// there with the box under the tube until 3.2 s. The scene seats the lid with
/// the standard `seat`, which keeps it hidden until 3.1 s and shows it by
/// 3.2 s, and leaves that dip out.
#[test]
fn box_preserve_plays_as_its_fixture() {
    plays_as_its_fixture(
        "box-preserve",
        wrapped(scenes::box_preserve),
        &[("lid", "opacity", 0.0, 3.2), ("lid", "offset down", 2.8, 3.2)],
        &[],
    );
}

#[test]
fn box_freeze_plays_as_its_fixture() {
    plays_as_its_fixture("box-freeze", wrapped_and_shown(scenes::box_freeze), &[], &[]);
}

#[test]
fn box_retrieve_plays_as_its_fixture() {
    plays_as_its_fixture("box-retrieve", wrapped_and_shown(scenes::box_retrieve), &[], &[]);
}

#[test]
fn vial_box_retrieve_plays_as_its_fixture() {
    plays_as_its_fixture("vial-box-retrieve", approved(scenes::vial_box_retrieve), &[], &[]);
}

#[test]
fn tube_retrieve_plays_as_its_fixture() {
    plays_as_its_fixture("tube-retrieve", wrapped(scenes::tube_retrieve), &[], &[]);
}

/// The dry ice of `box-preserve` lies still until the tube falls onto it, and
/// gives way under the tube.
#[test]
fn box_preserve_lays_the_tube_on_dry_ice_at_rest() {
    /// Second at which the tube falls.
    const FALLS: f64 = 2.3;
    /// Units a grain that lies still may be drawn from where it lies.
    const STILL: f64 = 0.1;
    /// Units a grain is pushed by, at least, where it gives way.
    const GIVEN: f64 = 3.0;
    let collection = Collection::read();
    let composed =
        scenes::box_preserve(collection.stage(Sample::Filter)).expect("The scene builds.");
    let timeline = composed.output.timeline();
    let grains: Vec<(&String, &Track)> =
        timeline.tracks.iter().filter(|(track, _)| track.starts_with("ice--grain-")).collect();
    assert!(!grains.is_empty(), "The box holds no grain of dry ice");
    let instants = instants(&composed);
    let last = *instants.last().expect("The scene lasts.");
    let mut given = 0;
    for (name, grain) in grains {
        let lies = grain.pose_at(0.0);
        for &instant in instants.iter().filter(|&&instant| instant <= FALLS) {
            let pose = grain.pose_at(instant);
            assert!(
                (pose.translate_x - lies.translate_x).hypot(pose.translate_y - lies.translate_y)
                    <= STILL,
                "{name} moves at {instant:.3} s, before the tube falls"
            );
        }
        let ends = grain.pose_at(last);
        let pushed =
            (ends.translate_x - lies.translate_x).hypot(ends.translate_y - lies.translate_y);
        given += usize::from(pushed >= GIVEN);
    }
    assert!(given > 0, "No grain gives way under the tube");
}

/// The box of `tube-retrieve` holds no dry ice, and its tube lies on the floor
/// of the box, under where `box-preserve` leaves it on the dry ice.
#[test]
fn tube_retrieve_lifts_the_tube_off_the_floor_of_a_box_with_no_dry_ice() {
    /// Units the tube lies lower by, at least, once the dry ice is gone.
    const SUNK: f64 = 20.0;
    let collection = Collection::read();
    let before = scenes::box_preserve(collection.stage(Sample::Filter)).expect("The scene builds.");
    let after = scenes::tube_retrieve(collection.stage(Sample::Filter)).expect("The scene builds.");
    let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
    assert!(!opens.instances.contains_key("ice"), "The box still holds dry ice");
    let sunk = offset(opens, "tube", "box")[1] - offset(ends, "tube", "box")[1];
    assert!(sunk >= SUNK, "The tube lies {sunk} units under where the dry ice held it");
}

#[test]
fn tube_dry_plays_as_its_fixture() {
    plays_as_its_fixture("tube-dry", wrapped_and_shown(scenes::tube_dry), &[], &[]);
}

#[test]
fn tube_dried_plays_as_its_fixture() {
    plays_as_its_fixture("tube-dried", wrapped_and_shown(scenes::tube_dried), &[], &[]);
}

/// The scene unscrews the cap, its ribs going round its grip while it rises
/// on its thread, and lifts it off a tube that stands still, where the
/// fixture pulls the cap off with a tilt and the tube gives under the pull.
/// The cap is outside the frame at 1.4 s in both.
#[test]
fn packet_weigh_plays_as_its_fixture() {
    plays_as_its_fixture(
        "packet-weigh",
        wrapped(scenes::packet_weigh),
        &[
            ("cap", "offset across", 0.5, 1.4),
            ("cap", "offset down", 0.5, 1.4),
            ("cap", "turn", 0.5, 1.4),
            ("tube--part-body", "offset down", 0.5, 0.9),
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

/// `packet-weigh` unscrews the cap of the tube before it takes it away. The
/// cap stays level over its seat and rises no more than its thread while its
/// ribs go round its grip, and it lifts straight off its thread once they
/// have.
#[test]
fn packet_weigh_unscrews_the_cap_of_the_tube() {
    /// Seconds between which the cap turns on its thread.
    const TURNING: (f64, f64) = (0.5, 0.95);
    /// Units the cap rises by on its thread, at most.
    const THREAD: f64 = 6.0;
    /// Units the middle rib goes across the grip by, at least.
    const ACROSS: f64 = 20.0;
    let collection = Collection::read();
    let composed =
        scenes::packet_weigh(collection.stage(Sample::Filter)).expect("The scene builds.");
    let timeline = composed.output.timeline();
    let cap = &timeline.tracks["cap"];
    let rib = timeline.tracks.get("cap--part-rib-2").expect("The ribs of the cap move.");
    let seated = cap.pose_at(TURNING.0);
    assert!(seated.translate_y.abs() < TOLERANCE, "The cap is off its seat before it turns");
    let mut across = 0.0_f64;
    let mut instant = TURNING.0;
    while instant <= TURNING.1 {
        let pose = cap.pose_at(instant);
        assert!(
            pose.translate_x.abs() < TOLERANCE && pose.rotate.abs() < TOLERANCE,
            "The cap leaves the axis of the tube at {instant:.3} s, while it turns"
        );
        assert!(
            (-THREAD..=TOLERANCE).contains(&pose.translate_y),
            "The cap stands {} units over its seat at {instant:.3} s, off its thread",
            -pose.translate_y
        );
        across = across.max(rib.pose_at(instant).translate_x.abs());
        instant += 1.0 / f64::from(RATE);
    }
    assert!(across >= ACROSS, "The middle rib goes {across} units across the grip");
    let lifted = cap.pose_at(TURNING.1 + 0.1);
    assert!(
        lifted.translate_y < -THREAD && lifted.translate_x.abs() < TOLERANCE,
        "The cap does not lift straight off its thread"
    );
}

/// The ribs of a cap that turns on its thread go round slowly enough to
/// follow. From one frame to the next, at 30 frames a second, no rib of the
/// cap of `tube-scan`, of `packet-weigh` or of `insect-catch` goes as far round
/// the grip as half the way to the next rib, past which the ribs seem to turn
/// the other way.
#[test]
fn caps_turn_slowly_enough_to_follow_their_ribs() {
    /// Units from the axis of the grip of `tube` to its edge.
    const GRIP: f64 = 35.0;
    /// Units across the grip at which each rib of `tube` is drawn.
    const RIBS: [f64; 5] = [-33.29, -20.57, 0.0, 20.57, 33.29];
    /// Degrees round the grip from one rib to the next.
    const APART: f64 = 36.0;
    /// Share of the way to the next rib that a rib goes between two frames,
    /// at most.
    const FOLLOWED: f64 = 0.4;
    let collection = Collection::read();
    for (name, composed) in [
        ("tube-scan", scenes::tube_scan(collection.stage(Sample::Filter))),
        ("packet-weigh", scenes::packet_weigh(collection.stage(Sample::Filter))),
        ("insect-catch", scenes::insect_catch(collection.stage(Sample::Insect))),
    ] {
        let composed = composed.expect("The scene builds.");
        let timeline = composed.output.timeline();
        let frames: Vec<f64> = instants(&composed).into_iter().step_by(2).collect();
        for (rib, drawn) in RIBS.into_iter().enumerate() {
            let track = &timeline.tracks[&format!("cap--part-rib-{rib}")];
            let round = |instant: f64| {
                let across = (drawn + track.pose_at(instant).translate_x) / GRIP;
                across.clamp(-1.0, 1.0).asin().to_degrees()
            };
            for pair in frames.windows(2) {
                let turned = (round(pair[1]) - round(pair[0])).rem_euclid(180.0);
                let turned = turned.min(180.0 - turned);
                assert!(
                    turned < FOLLOWED * APART,
                    "Rib {rib} of the cap of `{name}` goes {turned:.1} degrees round at {:.3} s",
                    pair[1]
                );
            }
        }
    }
}

#[test]
fn balls_drop_plays_as_its_fixture() {
    let composed = |collection: &Collection| scenes::balls_drop(collection.lab(Sample::Filter));
    plays_as_its_fixture("balls-drop", composed, &[], &[]);
}

#[test]
fn fraction_weigh_plays_as_its_fixture() {
    plays_as_its_fixture(
        "fraction-weigh",
        |collection| scenes::fraction_weigh(collection.lab(Sample::Filter)),
        &[],
        &[],
    );
}

/// Returns the offset in `state` of `thing` from `other`.
fn offset(state: &SceneState, thing: &str, other: &str) -> [f64; 2] {
    let (thing, other) = (&state.instances[thing], &state.instances[other]);
    [thing.x - other.x, thing.y - other.y]
}

/// Returns what the camera of `state` shows of a scene whose view box is
/// `view`.
fn shown(state: &SceneState, view: Rect) -> Rect {
    let camera = state.camera.expect("The camera is close.");
    let (width, height) = (view.width / camera.zoom, view.height / camera.zoom);
    Rect::new(camera.x - width / 2.0, camera.y - height / 2.0, width, height)
}

/// `fraction-weigh` states the pieces inside the filter, which draws them
/// behind its front wall, and ends with them inside the vial where
/// `balls-drop` opens with them, at the same size.
#[test]
fn fraction_weigh_takes_the_pieces_out_of_the_filter_into_the_vial() {
    let collection = Collection::read();
    let before = scenes::fraction_weigh(collection.lab(Sample::Filter)).expect("The scene builds.");
    let after = scenes::balls_drop(collection.lab(Sample::Filter)).expect("The scene builds.");
    let ends = before.output.exit_state();
    let next = after.output.entry_state();
    for piece in ["piece-0", "piece-1", "piece-2"] {
        let stated = before.output.spec().instances.iter().find(|instance| instance.id == piece);
        assert_eq!(
            stated.and_then(|instance| instance.inside.as_deref()),
            Some("filter"),
            "{piece} opens outside the filter"
        );
        assert_eq!(
            ends.instances[piece].inside.as_deref(),
            Some("vial"),
            "{piece} ends outside the vial"
        );
        let (lands, awaited) = (offset(ends, piece, "vial"), offset(next, piece, "vial"));
        let (size, wanted) = (ends.instances[piece].scale_x, next.instances[piece].scale_x);
        assert!(
            (lands[0] - awaited[0]).abs() <= TOLERANCE
                && (lands[1] - awaited[1]).abs() <= TOLERANCE
                && (size - wanted).abs() <= TOLERANCE,
            "{piece} ends at {lands:?} of the vial at {size} of its drawing, and the next scene \
             opens with it at {awaited:?} at {wanted}"
        );
    }
}

/// Returns `bounds` moved by the offset `by`.
fn moved_by(bounds: Rect, by: [f64; 2]) -> Rect {
    Rect::new(bounds.x + by[0], bounds.y + by[1], bounds.width, bounds.height)
}

/// `fraction-weigh` unfolds the filter left of the open tube, which stands
/// where `packet-weigh` leaves it. Once the camera has closed in, the frame
/// shows the whole open filter and the tube from wall to wall.
#[test]
fn fraction_weigh_unfolds_the_filter_left_of_the_open_tube() {
    /// Second at which the filter is open and the camera has closed in.
    const OPEN: f64 = 3.75;
    let collection = Collection::read();
    let composed =
        scenes::fraction_weigh(collection.lab(Sample::Filter)).expect("The scene builds.");
    let before = scenes::packet_weigh(collection.stage(Sample::Filter)).expect("The scene builds.");
    let (ends, left) = (composed.output.exit_state(), before.output.exit_state());
    let (tube, stood) = (&ends.instances["tube"], &left.instances["tube"]);
    assert!(
        (tube.x - stood.x).abs() < TOLERANCE && (tube.y - stood.y).abs() < TOLERANCE,
        "The tube stands at ({}, {}), and `packet-weigh` leaves it at ({}, {})",
        tube.x,
        tube.y,
        stood.x,
        stood.y
    );
    let filter = ends.instances["filter"].bounds;
    assert!(
        filter.right() < tube.bounds.x,
        "The open filter reaches {} across, past the left wall of the tube at {}",
        filter.right(),
        tube.bounds.x
    );
    let camera = &composed.output.timeline().tracks["camera--frame"];
    let frame = filmed(composed.output.spec().view_box, &camera.pose_at(OPEN));
    for (thing, bounds) in [("filter", filter), ("tube", tube.bounds)] {
        assert!(
            bounds.x >= frame.x && bounds.right() <= frame.right(),
            "The {thing} spans {} to {} across, and the frame {} to {}",
            bounds.x,
            bounds.right(),
            frame.x,
            frame.right()
        );
    }
}

/// The tweezers of `fraction-weigh` come down to the first piece left of the
/// tube. While they are free in the frame before they reach into the filter,
/// at 3.8 s, they never pass in front of it.
#[test]
fn fraction_weigh_brings_the_tweezers_down_left_of_the_tube() {
    /// Second at which the filter takes the tweezers in.
    const REACHED: f64 = 3.8;
    let collection = Collection::read();
    let composed =
        scenes::fraction_weigh(collection.lab(Sample::Filter)).expect("The scene builds.");
    let opens = composed.output.entry_state();
    let (waits, tube) = (opens.instances["tweezers"].bounds, opens.instances["tube"].bounds);
    let tweezers = &composed.output.timeline().tracks["tweezers"];
    let start = tweezers.pose_at(0.0);
    for instant in instants(&composed).into_iter().filter(|&instant| instant <= REACHED) {
        let pose = tweezers.pose_at(instant);
        let by = [pose.translate_x - start.translate_x, pose.translate_y - start.translate_y];
        let bounds = moved_by(waits, by);
        assert!(
            !bounds.intersects(&tube),
            "The tweezers stand over the tube at {instant:.3} s, at {bounds:?}"
        );
    }
}

/// `packet-return` opens on the frame `fraction-weigh` ends on. Of what that
/// frame shows only the check is gone, what stays stands alike under the same
/// camera, and what is new stands outside the frame, the check of the scene
/// too. The tweezers and the scanner, idle outside the frame, are left out.
#[test]
fn packet_return_opens_as_fraction_weigh_ends() {
    /// What `fraction-weigh` ends with that `packet-return` leaves out.
    const GONE: [&str; 6] =
        ["tweezers", "beam", "bracket-0", "bracket-1", "bracket-2", "bracket-3"];
    let collection = Collection::read();
    let before = scenes::fraction_weigh(collection.lab(Sample::Filter)).expect("The scene builds.");
    let after = scenes::packet_return(collection.lab(Sample::Filter)).expect("The scene builds.");
    let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
    let camera = &after.output.timeline().tracks["camera--frame"];
    let frame = filmed(after.output.spec().view_box, &camera.pose_at(0.0));
    for difference in ends.diff(opens, TOLERANCE) {
        let thing = &difference.instance;
        match difference.kind {
            _ if thing == "check" => {
                assert!(
                    !opens.instances[thing].bounds.intersects(&frame),
                    "The check of the scene shows in the frame as the scene opens"
                );
            }
            DifferenceKind::Disappears => {
                assert!(GONE.contains(&thing.as_str()), "The {thing} is gone as the scene opens");
            }
            DifferenceKind::Appears => {
                assert!(
                    !opens.instances[thing].bounds.intersects(&frame),
                    "The {thing} shows in the frame as the scene opens"
                );
            }
            DifferenceKind::Parent | DifferenceKind::Inside => {}
            _ => panic!("The {thing} differs as the scene opens, {}", difference.detail),
        }
    }
}

/// `packet-return` folds the filter in the frame `fraction-weigh` unfolds it
/// in, the camera closed in on the open filter beside the tube.
#[test]
fn packet_return_folds_the_filter_in_the_frame_it_unfolds_in() {
    /// Second at which `fraction-weigh` has unfolded the filter.
    const UNFOLDED: f64 = 3.75;
    /// Seconds between which `packet-return` folds the filter.
    const FOLDING: (f64, f64) = (1.5, 3.35);
    let collection = Collection::read();
    let before = scenes::fraction_weigh(collection.lab(Sample::Filter)).expect("The scene builds.");
    let composed =
        scenes::packet_return(collection.lab(Sample::Filter)).expect("The scene builds.");
    let frame = |built: &Built<StandardScene>, instant: f64| {
        let camera = &built.output.timeline().tracks["camera--frame"];
        filmed(built.output.spec().view_box, &camera.pose_at(instant))
    };
    let unfolds = frame(&before, UNFOLDED);
    for instant in
        instants(&composed).into_iter().filter(|instant| (FOLDING.0..=FOLDING.1).contains(instant))
    {
        let folds = frame(&composed, instant);
        assert!(
            (folds.x - unfolds.x).abs() < TOLERANCE
                && (folds.y - unfolds.y).abs() < TOLERANCE
                && (folds.width - unfolds.width).abs() < TOLERANCE,
            "The camera shows {folds:?} at {instant:.3} s, and the filter unfolds in {unfolds:?}"
        );
    }
}

/// The folded packet of `packet-return` rises clear of the tube before it
/// travels over it. Until the tube takes it in, at 4.5 s, the box of the
/// drawing of the filter, which holds the folded packet, stays off the tube.
#[test]
fn packet_return_lifts_the_packet_clear_of_the_tube() {
    /// Second from which the filter is folded into the packet.
    const FOLDED: f64 = 3.35;
    /// Second at which the tube takes the packet in.
    const TAKEN: f64 = 4.5;
    let collection = Collection::read();
    let composed =
        scenes::packet_return(collection.lab(Sample::Filter)).expect("The scene builds.");
    let opens = composed.output.entry_state();
    let (drawn, tube) = (opens.instances["filter"].bounds, opens.instances["tube"].bounds);
    let filter = &composed.output.timeline().tracks["filter"];
    let start = filter.pose_at(0.0);
    for instant in
        instants(&composed).into_iter().filter(|instant| (FOLDED..TAKEN).contains(instant))
    {
        let pose = filter.pose_at(instant);
        let by = [pose.translate_x - start.translate_x, pose.translate_y - start.translate_y];
        let bounds = moved_by(drawn, by);
        assert!(
            !bounds.intersects(&tube),
            "The packet stands over the tube at {instant:.3} s, at {bounds:?}"
        );
    }
}

/// `packet-return` ends on the capped tube with the rest folded in the
/// filter inside it. Below where it stands on the pan as `fraction-weigh`
/// opens, the packet goes as deep into the tube as the packet of
/// `packet-weigh` comes out of it. The cap sits on its seat and the camera
/// shows the frame `packet-weigh` opens on.
#[test]
fn packet_return_ends_with_the_rest_in_the_capped_tube() {
    let collection = Collection::read();
    let composed =
        scenes::packet_return(collection.lab(Sample::Filter)).expect("The scene builds.");
    let later = scenes::packet_weigh(collection.stage(Sample::Filter)).expect("The scene builds.");
    let unfolding =
        scenes::fraction_weigh(collection.lab(Sample::Filter)).expect("The scene builds.");
    let (ends, opens) = (composed.output.exit_state(), later.output.entry_state());
    assert_eq!(ends.instances["filter"].inside.as_deref(), Some("tube"), "The filter ends out");
    for rest in ["rest-0", "rest-1", "rest-2"] {
        let holder = ends.instances[rest].inside.as_deref();
        assert_eq!(holder, Some("filter"), "{rest} ends outside the filter");
    }
    let weighed = later.output.exit_state();
    let (stood, sunk) =
        (opens.instances["packet"].y - weighed.instances["packet"].y, ends.instances["filter"].y);
    let (on_pan, tube) =
        (unfolding.output.entry_state().instances["filter"].y, &ends.instances["tube"]);
    assert!(
        (sunk - on_pan - stood).abs() < TOLERANCE
            && (ends.instances["filter"].x - tube.x).abs() < TOLERANCE,
        "The packet ends {} units under where it stands on the pan, and `packet-weigh` takes it {stood} up",
        sunk - on_pan
    );
    let (cap, seated) = (&ends.instances["cap"], &opens.instances["cap"]);
    for (measure, got, expected) in [
        ("across", cap.x, seated.x),
        ("down", cap.y, seated.y),
        ("turn", cap.rotate, seated.rotate),
    ] {
        assert!(
            (got - expected).abs() < TOLERANCE,
            "The cap ends at {got} {measure}, and sits on the tube at {expected}"
        );
    }
    let (view, wanted) = (composed.output.spec().view_box, later.output.spec().view_box);
    let (ends_on, opens_on) = (shown(ends, view), shown(opens, wanted));
    assert!(
        (ends_on.x - opens_on.x).abs() < TOLERANCE
            && (ends_on.y - opens_on.y).abs() < TOLERANCE
            && (ends_on.width - opens_on.width).abs() < TOLERANCE,
        "The scene ends on {ends_on:?}, and `packet-weigh` opens on {opens_on:?}"
    );
}

/// `balls-drop` ends on a pose that bodies rest in. The model of the grind
/// keeps two balls apart by their outlines, so no ball ends nearer another
/// than the outlines of two balls reach, from middle to middle.
#[test]
fn balls_drop_ends_with_the_balls_apart() {
    /// Units of the drawing of the vial between the middles of two balls
    /// whose outlines touch, at least.
    const APART: f64 = 13.5;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::balls_drop(collection.lab(sample)).expect("The scene builds.");
        let ends = composed.output.exit_state();
        let size = ends.instances["vial"].scale_x;
        for (first, second) in [("ball-0", "ball-1"), ("ball-0", "ball-2"), ("ball-1", "ball-2")] {
            let [across, down] = offset(ends, first, second);
            let apart = across.hypot(down) / size;
            assert!(apart >= APART, "{first} ends {apart} units from {second}");
        }
    }
}

/// `vial-clamp` opens on the frame `balls-drop` ends on. Of what that frame
/// shows only the check is gone, what stays stands alike under the same
/// camera, and what is new stands outside the frame.
#[test]
fn vial_clamp_opens_as_balls_drop_ends() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let before = scenes::balls_drop(collection.lab(sample)).expect("The scene builds.");
        let after = scenes::vial_clamp(collection.lab(sample)).expect("The scene builds.");
        let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
        let frame = shown(opens, after.output.spec().view_box);
        for difference in ends.diff(opens, TOLERANCE) {
            let thing = &difference.instance;
            match difference.kind {
                DifferenceKind::Disappears => {
                    assert_eq!(thing, "check", "The {thing} is gone as the scene opens");
                }
                DifferenceKind::Appears => {
                    assert!(
                        !opens.instances[thing].bounds.intersects(&frame),
                        "The {thing} shows in the frame as the scene opens"
                    );
                }
                DifferenceKind::Parent | DifferenceKind::Inside => {}
                _ => panic!("The {thing} differs as the scene opens, {}", difference.detail),
            }
        }
    }
}

/// The vial of `vial-clamp` ends inside the rack of the mill, hung over its
/// foot as it hangs in the rack of the balance, with its cap, its strap, the
/// balls and the pieces where they were on it, and the camera as close on it
/// as the scene opens.
#[test]
fn vial_clamp_hangs_the_vial_in_the_mill_with_what_it_holds() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::vial_clamp(collection.lab(sample)).expect("The scene builds.");
        let (opens, ends) = (composed.output.entry_state(), composed.output.exit_state());
        let holder = ends.instances["vial"].inside.as_deref();
        assert_eq!(holder, Some("mill-rack"), "The vial ends inside the rack of the mill");
        let framed = |state: &SceneState| {
            let (camera, vial) =
                (state.camera.expect("The camera is close."), &state.instances["vial"]);
            ([camera.x - vial.x, camera.y - vial.y], camera.zoom)
        };
        let ((aimed, near), (aims, nears)) = (framed(opens), framed(ends));
        assert!(
            (near - nears).abs() < TOLERANCE,
            "The camera opens {near} times close and ends {nears}"
        );
        let load: &[&str] = match sample {
            Sample::Filter | Sample::Soil => &["piece-0", "piece-1", "piece-2"],
            Sample::Insect => &["sample"],
        };
        let riders = ["cap", "strap-shut", "ball-0", "ball-1", "ball-2"];
        let rode = riders
            .iter()
            .chain(load)
            .map(|&rider| (rider, offset(opens, rider, "vial"), offset(ends, rider, "vial")));
        for (thing, was, is) in [
            ("vial in its rack", offset(opens, "vial", "rack"), offset(ends, "vial", "mill-rack")),
            ("camera", aimed, aims),
        ]
        .into_iter()
        .chain(rode)
        {
            assert!(
                (was[0] - is[0]).abs() < TOLERANCE && (was[1] - is[1]).abs() < TOLERANCE,
                "The {thing} is {was:?} from what holds it as the scene opens, and {is:?} as it ends"
            );
        }
    }
}

/// The mill of `vial-clamp` ends shut over the vial. The bar lies across the
/// top of the cap, and the hood stands on the base around the rack and the
/// bar.
#[test]
fn vial_clamp_shuts_the_mill_over_the_vial() {
    /// Units under the top of the box of its drawing that the bar reaches on
    /// the cap at most.
    const SUNK: f64 = 4.0;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::vial_clamp(collection.lab(sample)).expect("The scene builds.");
        let ends = composed.output.exit_state();
        let [bar, cap, hood, base, rack] =
            ["bar", "cap", "hood", "mill", "mill-rack"].map(|thing| &ends.instances[thing]);
        let sunk = bar.y - cap.bounds.y;
        assert!(0.0 < sunk && sunk < SUNK, "The bar lies {sunk} units under the top of the cap");
        let aside = offset(ends, "bar", "vial")[0];
        assert!(aside.abs() < TOLERANCE, "The bar lies {aside} units aside of the vial");
        let stands = [hood.x - rack.x, hood.y - base.y];
        assert!(
            stands[0].abs() < TOLERANCE && stands[1].abs() < TOLERANCE,
            "The hood stands {stands:?} from the middle of the top of the base"
        );
        for held in [rack, bar] {
            assert!(
                hood.bounds.x < held.bounds.x
                    && held.bounds.right() < hood.bounds.right()
                    && hood.bounds.y < held.bounds.y,
                "The hood spans {:?} and holds {:?}",
                hood.bounds,
                held.bounds
            );
        }
    }
}

/// `vial-grind` opens on the frame `vial-clamp` ends on, under the same
/// camera. What that frame shows stands alike, the vial as a vessel that
/// rides nothing with the rack drawn over it. What is gone stood outside the
/// frame, the powder opens with no grain and the check at no size.
#[test]
fn vial_grind_opens_as_vial_clamp_ends() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let before = scenes::vial_clamp(collection.lab(sample)).expect("The scene builds.");
        let after = scenes::vial_grind(collection.lab(sample)).expect("The scene builds.");
        let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
        let (was, camera) = (
            ends.camera.expect("The scene ends close on the vial."),
            opens.camera.expect("The scene opens close on the vial."),
        );
        assert!(
            (was.x - camera.x).abs() < TOLERANCE
                && (was.y - camera.y).abs() < TOLERANCE
                && (was.zoom - camera.zoom).abs() < TOLERANCE,
            "The camera ends at {was:?} and opens at {camera:?}"
        );
        let frame = shown(opens, after.output.spec().view_box);
        for difference in ends.diff(opens, TOLERANCE) {
            let thing = difference.instance.as_str();
            match difference.kind {
                DifferenceKind::Disappears => {
                    assert!(
                        !ends.instances[thing].bounds.intersects(&frame),
                        "The {thing} shows in the frame as `vial-clamp` ends"
                    );
                }
                DifferenceKind::Appears => {
                    let new = &opens.instances[thing];
                    let grains = new.heap.as_ref().map(|heap| heap.grains.len());
                    assert!(
                        grains == Some(0) || new.scale_x.abs() < NOTHING,
                        "The {thing} shows as the scene opens"
                    );
                }
                DifferenceKind::Asset => {
                    assert_eq!(thing, "vial", "The {thing} is drawn otherwise");
                }
                DifferenceKind::Parent | DifferenceKind::Inside | DifferenceKind::Order => {}
                _ => panic!("The {thing} differs as the scene opens, {}", difference.detail),
            }
        }
    }
}

/// `vial-grind` ends with the sample ground. No piece and no chip is left,
/// the powder holds grains under the code of the vial, and the balls lie in
/// the vial, at rest to the eye. What the shake moves stands where it stood,
/// and the check shows beside the vial between the posts of the rack.
#[test]
fn vial_grind_ends_with_the_powder_in_the_foot_of_the_vial() {
    /// Units a second under which a ball is at rest to the eye.
    const STILL: f64 = 5.0;
    /// Units above the foot of the vial, in its drawing, that the lower edge
    /// of its code stands at.
    const CODE: f64 = 74.0;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::vial_grind(collection.lab(sample)).expect("The scene builds.");
        let (opens, ends) = (composed.output.entry_state(), composed.output.exit_state());
        let left: Vec<&String> = ends
            .instances
            .iter()
            .filter(|(name, state)| name.starts_with("piece") || state.piece.is_some())
            .map(|(name, _)| name)
            .collect();
        assert!(left.is_empty(), "{left:?} are left of the sample");
        let heap = ends.instances["powder"].heap.as_ref().expect("The powder is a mass of grains.");
        assert!(!heap.grains.is_empty(), "The powder holds no grain");
        for grain in &heap.grains {
            let above = -grain.at[1];
            assert!(0.0 < above && above < CODE, "A grain lies {above} units above the foot");
        }
        for ball in ["ball-0", "ball-1", "ball-2"] {
            let state = &ends.instances[ball];
            assert_eq!(state.inside.as_deref(), Some("vial"), "{ball} ends outside the vial");
            let [across, down] = state.bodies.as_ref().expect("A ball is a body.").velocity;
            let speed = across.hypot(down);
            assert!(speed < STILL, "{ball} ends at {speed} units a second");
        }
        for thing in ["plate", "mill-rack", "bar", "vial", "cap"] {
            let [across, down] = offset(ends, thing, "hood");
            let [was_across, was_down] = offset(opens, thing, "hood");
            assert!(
                (across - was_across).abs() < TOLERANCE && (down - was_down).abs() < TOLERANCE,
                "The {thing} opens ({was_across}, {was_down}) from the hood and ends ({across}, {down})"
            );
        }
        let [check, vial, rack] =
            ["check", "vial", "mill-rack"].map(|thing| &ends.instances[thing]);
        assert!(check.scale_x > NOTHING, "The check does not show");
        assert!(
            vial.bounds.right() < check.x
                && check.bounds.right() < rack.bounds.right()
                && rack.bounds.y < check.bounds.y
                && check.bounds.bottom() < rack.bounds.bottom(),
            "The check spans {:?}, the vial {:?} and the rack {:?}",
            check.bounds,
            vial.bounds,
            rack.bounds
        );
    }
}

/// `ethanol-dose` opens on the frame `vial-grind` ends on, under the same
/// camera. The balls lie as they ended and the powder grain for grain. The
/// check is gone, and what is new stands outside the frame.
#[test]
fn ethanol_dose_opens_as_vial_grind_ends() {
    /// Units and degrees the scene, which reads the end of the grind from the
    /// stored poses, may open off it by.
    const READ: f64 = 0.01;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let before = scenes::vial_grind(collection.lab(sample)).expect("The scene builds.");
        let after = scenes::ethanol_dose(collection.lab(sample)).expect("The scene builds.");
        let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
        let (was, camera) = (
            ends.camera.expect("The scene ends close on the vial."),
            opens.camera.expect("The scene opens close on the vial."),
        );
        assert!(
            (was.x - camera.x).abs() < TOLERANCE
                && (was.y - camera.y).abs() < TOLERANCE
                && (was.zoom - camera.zoom).abs() < TOLERANCE,
            "The camera ends at {was:?} and opens at {camera:?}"
        );
        let frame = shown(opens, after.output.spec().view_box);
        for difference in ends.diff(opens, TOLERANCE) {
            let thing = difference.instance.as_str();
            match difference.kind {
                DifferenceKind::Appears => {
                    assert!(
                        !opens.instances[thing].bounds.intersects(&frame),
                        "The {thing} shows in the frame as the scene opens"
                    );
                }
                DifferenceKind::Position | DifferenceKind::Transform if thing == "check" => {
                    let size = opens.instances[thing].scale_x;
                    assert!(size.abs() < NOTHING, "The check opens at {size} of its drawing");
                }
                DifferenceKind::Transform => {
                    let (last, first) = (&ends.instances[thing], &opens.instances[thing]);
                    let turned = (last.rotate - first.rotate).rem_euclid(360.0);
                    assert!(
                        thing.starts_with("ball")
                            && turned.min(360.0 - turned) < READ
                            && (last.scale_x - first.scale_x).abs() < TOLERANCE,
                        "The {thing} differs as the scene opens, {}",
                        difference.detail
                    );
                }
                DifferenceKind::Bodies => {
                    assert!(thing.starts_with("ball"), "The {thing} moves otherwise");
                }
                DifferenceKind::Grains => {
                    assert_eq!(thing, "powder", "The {thing} lies otherwise");
                }
                DifferenceKind::Parent | DifferenceKind::Inside | DifferenceKind::Order => {}
                _ => panic!("The {thing} differs as the scene opens, {}", difference.detail),
            }
        }
        let [ground, stated] = [ends, opens].map(|state| {
            &state.instances["powder"]
                .heap
                .as_ref()
                .expect("The powder is a mass of grains.")
                .grains
        });
        assert_eq!(ground.len(), stated.len(), "The powder opens with another count of grains");
        for (last, first) in ground.iter().zip(stated) {
            assert!(
                (last.at[0] - first.at[0]).abs() < READ
                    && (last.at[1] - first.at[1]).abs() < READ
                    && (last.size - first.size).abs() < READ,
                "A grain ends at {:?} and opens at {:?}",
                last.at,
                first.at
            );
        }
    }
}

/// `ethanol-dose` ends with the ethanol on the ground sample. The dose falls
/// from the spout as a stream and none of it is spilled. The vial ends 0.45
/// full in the rack on the bench, open under the spout with its cap swung
/// back, the balls in it at rest to the eye, and the check shows whole in the
/// frame beside it.
#[test]
fn ethanol_dose_ends_with_the_ethanol_over_the_powder() {
    /// Share of its depth the vial ends full to.
    const LEVEL: f64 = 0.45;
    /// Share of the depth of the vial its level may end off by.
    const NEAR: f64 = 0.01;
    /// Units a second under which a ball is at rest to the eye.
    const STILL: f64 = 5.0;
    /// Degrees past which the cap is swung back.
    const OPEN: f64 = 90.0;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::ethanol_dose(collection.lab(sample)).expect("The scene builds.");
        assert!(!warnings(&composed).contains_key("Spilled"), "Ethanol falls out of view");
        assert!(
            composed.output.timeline().tracks.contains_key("dispenser--stream-liquid"),
            "No stream leaves the spout"
        );
        let (opens, ends) = (composed.output.entry_state(), composed.output.exit_state());
        let holds = |state: &SceneState, thing: &str| {
            state.instances[thing].parts.get("liquid").map_or(1.0, |liquid| liquid.scale_y)
        };
        let mixed = &ends.instances["vial"].mixed;
        assert!(mixed.is_empty(), "The dose is poured in another paint, {mixed:?}");
        let (dry, level) = (holds(opens, "vial"), holds(ends, "vial"));
        assert!(dry.abs() < NOTHING, "The vial opens {dry} full");
        assert!((level - LEVEL).abs() < NEAR, "The vial ends {level} full");
        let (left, given) =
            (holds(ends, "dispenser"), holds(opens, "bottle") - holds(ends, "bottle"));
        assert!(
            left.abs() < NOTHING && given > 0.0,
            "The cylinder ends {left} full and the bottle gave {given} of its depth"
        );
        let aside = offset(ends, "vial", "bench-rack")[0];
        assert!(
            aside.abs() < TOLERANCE,
            "The vial ends {aside} units aside of the rack on the bench"
        );
        let swung = ends.instances["cap"].rotate - opens.instances["cap"].rotate;
        let (rode, rides) = (offset(opens, "cap", "vial"), offset(ends, "cap", "vial"));
        assert!(
            swung.abs() > OPEN
                && (rode[0] - rides[0]).abs() < TOLERANCE
                && (rode[1] - rides[1]).abs() < TOLERANCE,
            "The cap ends {swung} degrees open, {rides:?} from the vial where it opened {rode:?}"
        );
        for ball in ["ball-0", "ball-1", "ball-2"] {
            let state = &ends.instances[ball];
            assert_eq!(state.inside.as_deref(), Some("vial"), "{ball} ends outside the vial");
            let [across, down] = state.bodies.as_ref().expect("A ball is a body.").velocity;
            let speed = across.hypot(down);
            assert!(speed < STILL, "{ball} ends at {speed} units a second");
        }
        let [check, vial] = ["check", "vial"].map(|thing| &ends.instances[thing]);
        assert!(check.scale_x > NOTHING, "The check does not show");
        let outside = shown(ends, composed.output.spec().view_box).overhang(&check.bounds);
        assert!(
            outside <= 0.0 && vial.bounds.right() < check.x,
            "The check spans {:?}, {outside} units outside the frame, and the vial {:?}",
            check.bounds,
            vial.bounds
        );
    }
}

/// Returns the first and the last second at which the measure `measure` of
/// the poses of the track `thing` of `composed` differs from what it is a
/// frame before.
fn changing(composed: &Built<StandardScene>, thing: &str, measure: fn(&Pose) -> f64) -> (f64, f64) {
    let track = &composed.output.timeline().tracks[thing];
    let instants = instants(composed);
    let mut changed = instants
        .iter()
        .zip(&instants[1..])
        .filter(|&(&before, &instant)| {
            (measure(&track.pose_at(instant)) - measure(&track.pose_at(before))).abs() > TOLERANCE
        })
        .map(|(_, &instant)| instant);
    let first = changed.next().unwrap_or_else(|| panic!("The {thing} holds still."));
    (first, changed.next_back().unwrap_or(first))
}

/// The dose of `ethanol-dose` fills the cylinder of the dispenser from when
/// the piston has drawn it until the piston comes down on it.
#[test]
fn ethanol_dose_keeps_the_dose_in_the_cylinder_until_it_is_poured() {
    const DRAWN: f64 = 7.45;
    const POURED: f64 = 8.55;
    const NEAR: f64 = 0.5;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::ethanol_dose(collection.lab(sample)).expect("The scene builds.");
        let dose = &composed.output.timeline().tracks["dispenser--surface-liquid"];
        let top = |instant: f64| {
            let outline = dose.outline_at(instant).expect("The dose has an outline.");
            outline.iter().map(|corner| corner.y).fold(f64::INFINITY, f64::min)
        };
        let full = top(DRAWN - 0.01);
        assert!(top(0.0) - full > 1.0, "The cylinder does not fill");
        for instant in
            instants(&composed).into_iter().filter(|instant| (DRAWN..=POURED).contains(instant))
        {
            let stands = top(instant);
            assert!(
                (stands - full).abs() < NEAR,
                "The dose stands at {stands} at {instant:.3} s and was drawn to {full}"
            );
        }
    }
}

/// The stream of `ethanol-dose` is painted before the dispenser, whose spout
/// covers its start, and so before the vial and the rack.
#[test]
fn ethanol_dose_pours_from_under_the_spout() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::ethanol_dose(collection.lab(sample)).expect("The scene builds.");
        let mut painted = Vec::new();
        composed.output.timeline().root.walk(&mut |element| {
            painted.extend(element.id().map(str::to_owned));
        });
        let place = |thing: &str| {
            painted
                .iter()
                .position(|id| id == thing)
                .unwrap_or_else(|| panic!("The {thing} is not painted."))
        };
        let stream = place("dispenser--stream-liquid");
        for thing in ["dispenser", "vial", "bench-rack"] {
            assert!(stream < place(thing), "The stream is painted over the {thing}");
        }
    }
}

/// The ethanol shows in the bottle of `ethanol-dose`.
#[test]
fn the_ethanol_shows_in_its_bottle() {
    let collection = Collection::read();
    let dose = scenes::ethanol_dose(collection.lab(Sample::Filter)).expect("The scene builds.");
    let hidden: Vec<_> =
        dose.diagnostics.iter().filter(|told| told.code == DiagnosticCode::HiddenSurface).collect();
    assert!(hidden.is_empty(), "A liquid is hidden, {hidden:?}");
}

/// The cap of `ethanol-dose` is open before the ethanol is poured. It swings
/// back over half a second or more, and it is swung back before the rack
/// slides the vial under the spout, which happens before the piston of the
/// dispenser comes down on the dose.
#[test]
fn ethanol_dose_opens_the_cap_before_the_ethanol_is_poured() {
    /// Degrees past which the cap is swung back.
    const OPEN: f64 = 90.0;
    /// Seconds the cap takes to swing back, at the least.
    const SWING: f64 = 0.5;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::ethanol_dose(collection.lab(sample)).expect("The scene builds.");
        let tracks = &composed.output.timeline().tracks;
        let (swings, open) = changing(&composed, "cap", |pose| pose.rotate);
        let turned = tracks["cap"].pose_at(open).rotate - tracks["cap"].pose_at(0.0).rotate;
        assert!(
            open - swings > SWING && turned.abs() > OPEN,
            "The cap swings by {turned} degrees between {swings:.3} s and {open:.3} s"
        );
        let (slides, _) = changing(&composed, "bench-rack", |pose| pose.translate_x);
        let piston = &tracks["dispenser--part-plunger"];
        let instants = instants(&composed);
        let pours = instants
            .iter()
            .zip(&instants[1..])
            .find(|&(&before, &instant)| {
                piston.pose_at(instant).translate_y > piston.pose_at(before).translate_y + TOLERANCE
            })
            .map(|(_, &instant)| instant)
            .expect("The piston comes down.");
        assert!(
            open < slides && slides < pours,
            "The cap is open at {open:.3} s, the rack slides at {slides:.3} s and the ethanol is \
         poured at {pours:.3} s"
        );
    }
}

/// `wet-grind` opens on the frame `ethanol-dose` ends on, under the same
/// camera. The vial holds as much ethanol, the balls lie as they ended and
/// the powder grain for grain. The check and the scanner are gone, and the
/// cap, which rode the vial, stands where it rode.
#[test]
fn wet_grind_opens_as_ethanol_dose_ends() {
    /// Units and degrees the scene, which reads the end of the dose from the
    /// stored poses, may open off it by.
    const READ: f64 = 0.01;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let before = scenes::ethanol_dose(collection.lab(sample)).expect("The scene builds.");
        let after = scenes::wet_grind(collection.lab(sample)).expect("The scene builds.");
        let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
        let (was, camera) = (
            ends.camera.expect("The scene ends close on the vial."),
            opens.camera.expect("The scene opens close on the vial."),
        );
        assert!(
            (was.x - camera.x).abs() < TOLERANCE
                && (was.y - camera.y).abs() < TOLERANCE
                && (was.zoom - camera.zoom).abs() < TOLERANCE,
            "The camera ends at {was:?} and opens at {camera:?}"
        );
        for difference in ends.diff(opens, TOLERANCE) {
            let thing = difference.instance.as_str();
            match difference.kind {
                DifferenceKind::Disappears => {
                    assert!(
                        thing == "beam" || thing.starts_with("bracket"),
                        "The {thing} is gone as the scene opens"
                    );
                }
                DifferenceKind::Position | DifferenceKind::Transform if thing == "check" => {
                    let size = opens.instances[thing].scale_x;
                    assert!(size.abs() < NOTHING, "The check opens at {size} of its drawing");
                }
                DifferenceKind::Transform => {
                    let (last, first) = (&ends.instances[thing], &opens.instances[thing]);
                    let turned = (last.rotate - first.rotate).rem_euclid(360.0);
                    assert!(
                        thing.starts_with("ball")
                            && turned.min(360.0 - turned) < READ
                            && (last.scale_x - first.scale_x).abs() < TOLERANCE,
                        "The {thing} differs as the scene opens, {}",
                        difference.detail
                    );
                }
                DifferenceKind::Bodies => {
                    assert!(thing.starts_with("ball"), "The {thing} moves otherwise");
                }
                DifferenceKind::Grains => {
                    assert_eq!(thing, "powder", "The {thing} lies otherwise");
                }
                DifferenceKind::Parent => assert_eq!(thing, "cap", "The {thing} rides otherwise"),
                DifferenceKind::Liquid => {
                    let vial = &opens.instances[thing];
                    let carried = vial.carries.first().map_or(0.0, |solid| solid.share);
                    let tinted = vial.extracts.first().map_or(0.0, |tint| tint.share);
                    assert!(
                        thing == "vial" && carried.abs() < NOTHING && tinted.abs() < NOTHING,
                        "The {thing} opens carrying {carried} of its amount, tinted by {tinted}"
                    );
                }
                DifferenceKind::Inside | DifferenceKind::Order => {}
                _ => panic!("The {thing} differs as the scene opens, {}", difference.detail),
            }
        }
        let holds = |state: &SceneState| state.instances["vial"].parts["liquid"].scale_y;
        let (dosed, level) = (holds(ends), holds(opens));
        assert!(
            (dosed - level).abs() < TOLERANCE,
            "The vial ends {dosed} full and opens {level} full"
        );
        let [ground, stated] = [ends, opens].map(|state| {
            &state.instances["powder"]
                .heap
                .as_ref()
                .expect("The powder is a mass of grains.")
                .grains
        });
        assert_eq!(ground.len(), stated.len(), "The powder opens with another count of grains");
        for (last, first) in ground.iter().zip(stated) {
            assert!(
                (last.at[0] - first.at[0]).abs() < READ
                    && (last.at[1] - first.at[1]).abs() < READ
                    && (last.size - first.size).abs() < READ,
                "A grain ends at {:?} and opens at {:?}",
                last.at,
                first.at
            );
        }
    }
}

/// `wet-grind` ends with the powder in the ethanol. No grain is left, the
/// ethanol carries the powder and none of it is spilled. The vial hangs in
/// the rack of the shut mill, as full as it opened, with the balls in it at
/// rest to the eye, and the check shows beside the vial between the posts of
/// the rack.
#[test]
fn wet_grind_ends_with_the_powder_in_the_ethanol() {
    /// Share of the depth of the vial its level may end off by.
    const NEAR: f64 = 0.01;
    /// Units a second under which a ball is at rest to the eye.
    const STILL: f64 = 5.0;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::wet_grind(collection.lab(sample)).expect("The scene builds.");
        assert!(!warnings(&composed).contains_key("Spilled"), "Ethanol falls out of view");
        let (opens, ends) = (composed.output.entry_state(), composed.output.exit_state());
        let left = ends.instances["powder"].heap.as_ref().map_or(0, |heap| heap.grains.len());
        assert_eq!(left, 0, "{left} grains are left of the powder");
        let [dosed, vial] = [opens, ends].map(|state| &state.instances["vial"]);
        let carried = vial.carries.first().map_or(0.0, |solid| solid.share);
        assert!(carried > 0.0, "The ethanol carries {carried} of its amount as powder");
        let (was, level) = (dosed.parts["liquid"].scale_y, vial.parts["liquid"].scale_y);
        assert!((was - level).abs() < NEAR, "The vial opens {was} full and ends {level} full");
        for ball in ["ball-0", "ball-1", "ball-2"] {
            let state = &ends.instances[ball];
            assert_eq!(state.inside.as_deref(), Some("vial"), "{ball} ends outside the vial");
            let [across, down] = state.bodies.as_ref().expect("A ball is a body.").velocity;
            let speed = across.hypot(down);
            assert!(speed < STILL, "{ball} ends at {speed} units a second");
        }
        let [bar, cap, hood, base, rack] =
            ["bar", "cap", "hood", "mill", "mill-rack"].map(|thing| &ends.instances[thing]);
        let sunk = bar.y - cap.bounds.y;
        assert!(0.0 < sunk && sunk < 4.0, "The bar lies {sunk} units under the top of the cap");
        let stands = [hood.x - rack.x, hood.y - base.y];
        assert!(
            stands[0].abs() < TOLERANCE && stands[1].abs() < TOLERANCE,
            "The hood stands {stands:?} from the middle of the top of the base"
        );
        let rode = offset(opens, "cap", "vial");
        let rides = offset(ends, "cap", "vial");
        assert!(
            (rode[0] - rides[0]).abs() < TOLERANCE && (rode[1] - rides[1]).abs() < TOLERANCE,
            "The cap opens {rode:?} from the vial and ends {rides:?} from it"
        );
        let aside = offset(ends, "vial", "mill-rack")[0];
        assert!(
            aside.abs() < TOLERANCE,
            "The vial ends {aside} units aside of the rack of the mill"
        );
        let check = &ends.instances["check"];
        assert!(check.scale_x > NOTHING, "The check does not show");
        assert!(
            vial.bounds.right() < check.x
                && check.bounds.right() < rack.bounds.right()
                && rack.bounds.y < check.bounds.y
                && check.bounds.bottom() < rack.bounds.bottom(),
            "The check spans {:?}, the vial {:?} and the rack {:?}",
            check.bounds,
            vial.bounds,
            rack.bounds
        );
    }
}

/// The ethanol of `wet-grind` stays clear on the way to the mill and takes
/// the powder up once the plate shakes. The veil of the powder shows nothing
/// up to the instant the plate starts to shake and shows as the scene ends.
#[test]
fn wet_grind_takes_the_powder_up_in_the_shake() {
    /// Second at which the plate of the mill starts to shake.
    const SHAKES: f64 = 7.6;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::wet_grind(collection.lab(sample)).expect("The scene builds.");
        let timeline = composed.output.timeline();
        let veil = &timeline.tracks["vial--turbid-0-liquid"];
        let instants = instants(&composed);
        for &instant in instants.iter().filter(|&&instant| instant <= SHAKES) {
            let shows = veil.pose_at(instant).opacity;
            assert!(shows < NOTHING, "The powder veils the ethanol by {shows} at {instant:.3} s");
        }
        let last = *instants.last().expect("The scene lasts.");
        let shows = veil.pose_at(last).opacity;
        assert!(shows > NOTHING, "The ethanol ends clear of the powder");
    }
}

/// The cap of `wet-grind` shuts once the vial is clear of the spout. It
/// starts to swing only when the rack has slid the vial aside, swings over
/// half a second or more, and is shut before the vial rises out of the rack.
#[test]
fn wet_grind_shuts_the_cap_clear_of_the_spout() {
    /// Seconds the cap takes to swing shut, at the least.
    const SWING: f64 = 0.5;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::wet_grind(collection.lab(sample)).expect("The scene builds.");
        let (_, aside) = changing(&composed, "bench-rack", |pose| pose.translate_x);
        let (swings, shut) = changing(&composed, "cap", |pose| pose.rotate);
        let (rises, _) = changing(&composed, "vial", |pose| pose.translate_y);
        let open = composed.output.timeline().tracks["cap"].pose_at(shut).rotate;
        assert!(
            aside < swings && shut - swings > SWING && shut < rises && open.abs() < TOLERANCE,
            "The rack has slid at {aside:.3} s, the cap swings between {swings:.3} s and {shut:.3} \
         s, where it is {open} degrees open, and the vial rises at {rises:.3} s"
        );
    }
}

/// Returns how high the layer `layer` of the liquid of the vial of `composed`
/// reaches at the second `instant`, in the units of the drawing of the vial,
/// which count down from its top. The layer `surface` is the whole liquid and
/// `turbid-0` what of it carries its first solid afloat.
fn surface(composed: &Built<StandardScene>, layer: &str, instant: f64) -> f64 {
    let liquid = &composed.output.timeline().tracks[&format!("vial--{layer}-liquid")];
    let outline = liquid.outline_at(instant).expect("The liquid has an outline.");
    outline.iter().map(|corner| corner.y).fold(f64::INFINITY, f64::min)
}

/// The ethanol of `wet-grind` stays in the foot of the vial. At no instant,
/// the shake of the plate included, does it reach higher in the vial than
/// where it ends at rest by more than a ninth of the length of the vial.
#[test]
fn wet_grind_keeps_the_ethanol_in_the_foot_of_the_vial() {
    /// Units of the drawing of the vial the ethanol may reach over where it
    /// ends at rest.
    const RISE: f64 = 15.0;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::wet_grind(collection.lab(sample)).expect("The scene builds.");
        let top = |instant: f64| surface(&composed, "surface", instant);
        let instants = instants(&composed);
        let rests = top(*instants.last().expect("The scene lasts."));
        for instant in instants {
            let reaches = rests - top(instant);
            assert!(
                reaches < RISE,
                "The ethanol reaches {reaches} units over where it rests at {instant:.3} s"
            );
        }
    }
}

/// The ethanol of `centrifuge-spin` stays in the foot of the vial while the
/// vial rises out of the mill and travels to the centrifuge. At no instant
/// of the way does it leave the foot of the vial bare, or reach higher in the
/// vial than where the scene opens it at rest by more than a ninth of the
/// length of the vial.
#[test]
fn centrifuge_spin_keeps_the_ethanol_in_the_foot_of_the_vial_on_its_way() {
    /// Units of the drawing of the vial the ethanol may reach over where it
    /// opens at rest.
    const RISE: f64 = 15.0;
    /// Units of the drawing of the vial, down from its top, at which the
    /// inside of its foot lies.
    const FOOT: f64 = 205.4;
    /// Units of the drawing of the vial the ethanol may stand off the foot
    /// by.
    const BARE: f64 = 1.0;
    /// Seconds between which the vial rises and travels, and the ethanol
    /// comes to rest over the bore.
    const WAY: (f64, f64) = (1.8, 4.0);
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::centrifuge_spin(collection.lab(sample)).expect("The scene builds.");
        let liquid = &composed.output.timeline().tracks["vial--surface-liquid"];
        let rests = surface(&composed, "surface", 0.0);
        for instant in
            instants(&composed).into_iter().filter(|instant| (WAY.0..=WAY.1).contains(instant))
        {
            let outline = liquid.outline_at(instant).expect("The liquid has an outline.");
            let lowest = outline.iter().map(|corner| corner.y).fold(f64::NEG_INFINITY, f64::max);
            assert!(
                lowest > FOOT - BARE,
                "The ethanol leaves the foot of the vial bare at {instant:.3} s, down to {lowest} only"
            );
            let reaches = rests - surface(&composed, "surface", instant);
            assert!(
                reaches < RISE,
                "The ethanol reaches {reaches} units over where it rests at {instant:.3} s"
            );
        }
    }
}

/// `centrifuge-spin` opens on the frame `wet-grind` ends on. Its camera is as
/// close, and the hood, the base, the plate, the rack and the bar of the
/// mill and the vial, with its strap, its cap and the balls, span in the
/// frame what they spanned. The centrifuge, its rotor, its lid and the blank,
/// which `wet-grind` does not show, open outside the frame.
#[test]
fn centrifuge_spin_opens_on_the_frame_wet_grind_ends_on() {
    /// Units and ratio the scene, which reads the end of the wet grind from
    /// the stored poses, may open off it by.
    const READ: f64 = 0.01;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let before = scenes::wet_grind(collection.lab(sample)).expect("The scene builds.");
        let after = scenes::centrifuge_spin(collection.lab(sample)).expect("The scene builds.");
        let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
        let stays = [
            "hood",
            "mill",
            "plate",
            "mill-rack",
            "bar",
            "vial",
            "strap-shut",
            "cap",
            "ball-0",
            "ball-1",
            "ball-2",
        ];
        for thing in stays {
            let (stood, stands) = (spanned(ends, thing), spanned(opens, thing));
            assert!(
                stood.iter().zip(&stands).all(|(last, first)| (last - first).abs() < READ),
                "The {thing} ends on {stood:?} from the camera and opens on {stands:?}"
            );
        }
        let frame = shown(opens, after.output.spec().view_box);
        for thing in ["centrifuge", "rotor", "lid", "blank", "blank-cap"] {
            let bounds = opens.instances[thing].bounds;
            assert!(apart(frame, bounds), "The {thing} opens on {bounds:?} in the frame {frame:?}");
        }
    }
}

/// Returns the first second at which the camera of `composed` is as far back
/// as it gets.
fn drawn_back(composed: &Built<StandardScene>) -> f64 {
    let camera = &composed.output.timeline().tracks["camera--frame"];
    let instants = instants(composed);
    let widest = instants
        .iter()
        .map(|&instant| camera.pose_at(instant).scale_x)
        .fold(f64::INFINITY, f64::min);
    instants
        .into_iter()
        .find(|&instant| camera.pose_at(instant).scale_x - widest < TOLERANCE)
        .expect("The scene lasts.")
}

/// `centrifuge-spin` carries the vial of the sample to the centrifuge before
/// its code is read. Once the camera has drawn back to the centrifuge cut
/// open, the vial waits upright over the bore right of the axis, inside the
/// frame. The blank waits above the frame and the lid above the blank, and
/// the centrifuge from above does not show.
#[test]
fn centrifuge_spin_draws_back_on_the_vial_over_its_bore() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::centrifuge_spin(collection.lab(sample)).expect("The scene builds.");
        let opens = composed.output.entry_state();
        let tracks = &composed.output.timeline().tracks;
        let drawn = drawn_back(&composed);
        let frame =
            filmed(composed.output.spec().view_box, &tracks["camera--frame"].pose_at(drawn));
        let [bowl, clamped, blank, lid] =
            ["centrifuge", "vial", "blank", "lid"].map(|thing| &opens.instances[thing]);
        let pose = tracks["vial"].pose_at(drawn);
        assert!(pose.rotate.abs() < TOLERANCE, "The vial waits turned {} degrees", pose.rotate);
        let waits = Rect::new(
            clamped.bounds.x + pose.translate_x,
            clamped.bounds.y + pose.translate_y,
            clamped.bounds.width,
            clamped.bounds.height,
        );
        let outside = frame.overhang(&waits);
        assert!(
            waits.x > bowl.x && outside <= 0.0,
            "The vial waits on {waits:?}, the axis stands at {}, and {outside} units of it are out \
         of view",
            bowl.x
        );
        for (thing, hangs) in [("blank", blank), ("lid", lid)] {
            let reaches = hangs.bounds.bottom();
            assert!(
                reaches < frame.y,
                "The {thing} opens down to {reaches}, the frame from {}",
                frame.y
            );
        }
        let (hangs, tops) = (lid.bounds.bottom(), blank.bounds.y);
        assert!(
            hangs < tops,
            "The lid opens down to {hangs}, over a blank that reaches up to {tops}"
        );
        let above = opens.instances.get("above");
        assert!(
            above.is_none_or(|above| above.opacity < NOTHING),
            "The centrifuge shows from above as the scene opens"
        );
    }
}

/// `centrifuge-spin` shows one view at a time. The centrifuge cut open and
/// the centrifuge from above never show together. The rotor seen from above
/// turns one way, only while that view shows, and rests on whole turns, the
/// caps of the vials back at their sides.
#[test]
fn centrifuge_spin_turns_the_rotor_under_the_view_from_above() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::centrifuge_spin(collection.lab(sample)).expect("The scene builds.");
        let tracks = &composed.output.timeline().tracks;
        let (section, above, rotor) =
            (&tracks["centrifuge"], &tracks["above"], &tracks["turntable--part-rotor"]);
        let instants = instants(&composed);
        let mut turning = 0_usize;
        for (&before, &instant) in instants.iter().zip(&instants[1..]) {
            let (cut, top) = (!hidden(&section.pose_at(instant)), !hidden(&above.pose_at(instant)));
            assert!(!(cut && top), "Both views show at {instant:.3} s");
            let turned = rotor.pose_at(instant).rotate - rotor.pose_at(before).rotate;
            assert!(
                turned > -TOLERANCE,
                "The rotor turns back by {turned} degrees at {instant:.3} s"
            );
            if turned > TOLERANCE {
                turning += 1;
                assert!(
                    top,
                    "The rotor turns at {instant:.3} s, when the view from above is unseen"
                );
            }
        }
        assert!(turning > 0, "The rotor seen from above never turns");
        let last = *instants.last().expect("The scene lasts.");
        let turns = rotor.pose_at(last).rotate / 360.0;
        assert!(
            turns > 1.0 && (turns - turns.round()).abs() < TOLERANCE,
            "The rotor rests after {turns} turns"
        );
    }
}

/// `centrifuge-spin` takes a vial into its bore and out of it along the axis
/// of the bore. Whenever the foot of the vial of the sample or of the blank
/// lies under the mouth of its bore, the vial is turned with the bore and its
/// foot lies on the axis of the bore, and the foot never goes under its seat.
/// Both vials open clear of their bores and sit on their seats while the
/// rotor spins.
#[test]
fn centrifuge_spin_slides_the_vials_along_their_bores() {
    /// Degrees the bores of the rotor lean towards its axis by.
    const LEAN: f64 = 45.0;
    /// Where the seat of the bore right of the axis lies from the foot of
    /// the axis of the rotor.
    const SEAT: [f64; 2] = [135.0, -24.0];
    /// Units up the axis of a bore from its seat at which its mouth lies.
    const MOUTH: f64 = 77.0;
    /// Units from the middle of the drawing of a vial, which a pose turns it
    /// about, down to its foot, at the size the scene shows the vial at.
    const HALF: f64 = 67.0 * 0.62;
    /// Units and degrees a vial in its bore may be off the axis of the bore
    /// by.
    const SNUG: f64 = 0.5;
    /// Second at which the rotor spins.
    const SPUN: f64 = 8.2;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::centrifuge_spin(collection.lab(sample)).expect("The scene builds.");
        let opens = composed.output.entry_state();
        let tracks = &composed.output.timeline().tracks;
        let instants = instants(&composed);
        let axis = &opens.instances["rotor"];
        let (sine, cosine) = LEAN.to_radians().sin_cos();
        for (thing, side) in [("vial", 1.0), ("blank", -1.0)] {
            let (waits, track) = (&opens.instances[thing], &tracks[thing]);
            let seat = [axis.x + side * SEAT[0], axis.y + SEAT[1]];
            let (up, turn) = ([-side * sine, -cosine], -side * LEAN);
            let reach = |seconds: f64| {
                let pose = track.pose_at(seconds);
                let (leans, stands) = pose.rotate.to_radians().sin_cos();
                let foot = [
                    waits.x + pose.translate_x - HALF * leans - seat[0],
                    waits.y + pose.translate_y + HALF * stands - seat[1],
                ];
                [
                    foot[0] * up[0] + foot[1] * up[1],
                    foot[0] * up[1] - foot[1] * up[0],
                    pose.rotate - turn,
                ]
            };
            let [along, ..] = reach(0.0);
            assert!(
                along > MOUTH,
                "The {thing} opens {along} units up its bore, the mouth {MOUTH}"
            );
            let [along, aside, off] = reach(SPUN);
            assert!(
                along.abs() < SNUG && aside.abs() < SNUG && off.abs() < SNUG,
                "The {thing} spins {along} units up its bore, {aside} off its axis, {off} degrees off"
            );
            for &instant in &instants {
                let [along, aside, off] = reach(instant);
                assert!(
                    along > -SNUG,
                    "The foot of the {thing} lies {along} units up its bore at {instant:.3} s"
                );
                assert!(
                    along > MOUTH || (aside.abs() < SNUG && off.abs() < SNUG),
                    "At {instant:.3} s the {thing} lies {along} units up its bore, {aside} units off \
                 its axis and {off} degrees off its lean"
                );
            }
        }
    }
}

/// `centrifuge-spin` draws its camera back from the vial of the sample only
/// while the vial comes out of its bore and stands upright. From when the
/// camera is closest once the rotor has spun, it draws back at no instant at
/// which the vial is still, and it ends as far back as it gets.
#[test]
fn centrifuge_spin_draws_back_while_the_vial_comes_out() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::centrifuge_spin(collection.lab(sample)).expect("The scene builds.");
        let tracks = &composed.output.timeline().tracks;
        let (camera, vial) = (&tracks["camera--frame"], &tracks["vial"]);
        let instants = instants(&composed);
        let zoom = |seconds: f64| camera.pose_at(seconds).scale_x;
        let spun = changing(&composed, "turntable--part-rotor", |pose| pose.rotate).1;
        let closest = instants
            .iter()
            .copied()
            .filter(|&instant| instant > spun)
            .min_by(|first, second| zoom(*second).total_cmp(&zoom(*first)))
            .expect("The scene lasts.");
        let mut withdrawn = 0_usize;
        for (&before, &instant) in instants.iter().zip(&instants[1..]) {
            if before < closest || zoom(before) - zoom(instant) < TOLERANCE {
                continue;
            }
            withdrawn += 1;
            let (was, stands) = (vial.pose_at(before), vial.pose_at(instant));
            let moved = (stands.translate_x - was.translate_x).abs()
                + (stands.translate_y - was.translate_y).abs()
                + (stands.rotate - was.rotate).abs();
            assert!(moved > TOLERANCE, "The camera draws back at {instant:.3} s, the vial still");
        }
        assert!(withdrawn > 0, "The camera never draws back once it is closest, at {closest:.3} s");
        let (widest, ends) =
            (zoom(drawn_back(&composed)), zoom(*instants.last().expect("The scene lasts.")));
        assert!(
            (widest - ends).abs() < TOLERANCE,
            "The camera ends at {ends}, {widest} at its widest"
        );
    }
}

/// `centrifuge-spin` keeps the vial of the sample in view once its camera
/// has drawn back to the centrifuge. From then on the foot and the lip of
/// the vial lie inside the frame at every instant, clear of its edge by the
/// half width of the cap, as the camera closes in on the vial and as it
/// draws back while the vial comes out of its bore.
#[test]
fn centrifuge_spin_keeps_the_vial_in_view() {
    /// Units the foot and the lip stay clear of the edge of the frame by.
    const CLEAR: f64 = 14.0;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::centrifuge_spin(collection.lab(sample)).expect("The scene builds.");
        let view = composed.output.spec().view_box;
        let opens = composed.output.entry_state();
        let tracks = &composed.output.timeline().tracks;
        let (camera, vial) = (&tracks["camera--frame"], &tracks["vial"]);
        let waits = &opens.instances["vial"];
        let frame = |seconds: f64| filmed(view, &camera.pose_at(seconds));
        let (first, whole) = (frame(0.0), shown(opens, view));
        assert!(
            (first.x - whole.x).abs() < TOLERANCE
                && (first.y - whole.y).abs() < TOLERANCE
                && (first.width - whole.width).abs() < TOLERANCE,
            "The camera opens on {first:?}, and the scene on {whole:?}"
        );
        let drawn = drawn_back(&composed);
        for instant in instants(&composed).into_iter().filter(|&instant| instant >= drawn) {
            let (pose, seen) = (vial.pose_at(instant), frame(instant));
            let [foot, lip] = vial_ends([waits.x, waits.y], &pose);
            for (end, [across, down]) in [("foot", foot), ("lip", lip)] {
                let room = (across - seen.x)
                    .min(seen.right() - across)
                    .min(down - seen.y)
                    .min(seen.bottom() - down);
                assert!(
                    room > CLEAR,
                    "The {end} of the vial lies {room} units inside the frame at {instant:.3} s"
                );
            }
        }
    }
}

/// Returns where the foot and the lip of a vial of `centrifuge-spin` stand
/// under `pose`, which turns the vial about the middle of its drawing. The
/// middle of the vial opens at `waits`.
fn vial_ends(waits: [f64; 2], pose: &Pose) -> [[f64; 2]; 2] {
    /// Units from the middle of the drawing of a vial down to its foot, at
    /// the size the scene shows the vial at.
    const HALF: f64 = 67.0 * 0.62;
    /// Units from the foot of a vial up to its lip, at that size.
    const LENGTH: f64 = 138.0 * 0.62;
    let (sine, cosine) = pose.rotate.to_radians().sin_cos();
    let foot =
        [waits[0] + pose.translate_x - HALF * sine, waits[1] + pose.translate_y + HALF * cosine];
    [foot, [foot[0] + LENGTH * sine, foot[1] - LENGTH * cosine]]
}

/// The lid of `centrifuge-spin` never comes down on a vial. At every instant
/// its underside lies above the lip of the vial of the sample and of the
/// blank, by the half width of a cap or more.
#[test]
fn centrifuge_spin_keeps_the_lid_above_the_vials() {
    /// Units the underside of the lid stays above the lip of a vial by.
    const CLEAR: f64 = 14.0;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::centrifuge_spin(collection.lab(sample)).expect("The scene builds.");
        let opens = composed.output.entry_state();
        let tracks = &composed.output.timeline().tracks;
        let (lid, hangs) = (&tracks["lid"], opens.instances["lid"].bounds.bottom());
        let raised = lid.pose_at(0.0).translate_y;
        for instant in instants(&composed) {
            let underside = hangs + lid.pose_at(instant).translate_y - raised;
            for thing in ["vial", "blank"] {
                let waits = &opens.instances[thing];
                let [_, lip] = vial_ends([waits.x, waits.y], &tracks[thing].pose_at(instant));
                let room = lip[1] - underside;
                assert!(
                    room > CLEAR,
                    "The lid hangs {room} units over the lip of the {thing} at {instant:.3} s"
                );
            }
        }
    }
}

/// `centrifuge-spin` does not wait for the lid to rise. Once the rotor has
/// spun, the vial of the sample starts out of its bore before the lid has
/// risen.
#[test]
fn centrifuge_spin_takes_the_vial_out_while_the_lid_rises() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::centrifuge_spin(collection.lab(sample)).expect("The scene builds.");
        let tracks = &composed.output.timeline().tracks;
        let instants = instants(&composed);
        let moves = |thing: &str| {
            let track = &tracks[thing];
            instants
                .iter()
                .zip(&instants[1..])
                .filter(|&(&before, &instant)| {
                    let (was, stands) = (track.pose_at(before), track.pose_at(instant));
                    (stands.translate_x - was.translate_x).abs()
                        + (stands.translate_y - was.translate_y).abs()
                        + (stands.rotate - was.rotate).abs()
                        > TOLERANCE
                })
                .map(|(_, &instant)| instant)
                .collect::<Vec<f64>>()
        };
        let (lid, vial, blank) = (moves("lid"), moves("vial"), moves("blank"));
        let sits = *blank.last().expect("The blank moves.");
        let risen = *lid.last().expect("The lid moves.");
        let leaves =
            vial.iter().copied().find(|&instant| instant > sits).expect("The vial leaves.");
        assert!(
            leaves < risen,
            "The vial leaves at {leaves:.3} s, the lid has risen at {risen:.3} s"
        );
    }
}

/// `centrifuge-spin` opens with the vial holding what `wet-grind` leaves in
/// it. Its ethanol stands as high over the balls, carries as much powder
/// under the same paint and is tinted as much by the same paint, with the
/// powder afloat in all of it and none packed.
#[test]
fn centrifuge_spin_opens_holding_what_wet_grind_leaves() {
    /// Share the scene, which reads the end of the wet grind from the
    /// stored poses, may open off it by.
    const READ: f64 = 0.001;
    /// Units of the drawing of the vial the ethanol may open off where it
    /// ends by.
    const LEVEL: f64 = 0.05;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let before = scenes::wet_grind(collection.lab(sample)).expect("The scene builds.");
        let after = scenes::centrifuge_spin(collection.lab(sample)).expect("The scene builds.");
        let held = |state: &SceneState| {
            let vial = &state.instances["vial"];
            let solid = vial.carries.first().expect("The ethanol carries the powder.");
            let tint = vial.extracts.first().expect("The ethanol is tinted.");
            let sediment = vial.sediment.as_ref().expect("The powder is afloat or packed.");
            let layer = sediment.layers.first().expect("The powder lies in a layer.");
            ([solid.share, tint.share, layer.pellet], [solid.paint.clone(), tint.paint.clone()])
        };
        let (ground, paints) = held(before.output.exit_state());
        let (loaded, painted) = held(after.output.entry_state());
        assert_eq!(paints, painted, "The powder and the tint are painted otherwise");
        let measures = ["powder carried", "tint", "pellet"];
        for ((measure, ends), opens) in measures.into_iter().zip(ground).zip(loaded) {
            assert!(
                (ends - opens).abs() < READ,
                "The {measure} ends at {ends} and opens at {opens}"
            );
        }
        let ended = before.output.spec().duration.as_secs_f64();
        for (scene, composed, instant) in
            [("wet-grind", &before, ended), ("centrifuge-spin", &after, 0.0)]
        {
            let (stands, clouded) =
                (surface(composed, "surface", instant), surface(composed, "turbid-0", instant));
            assert!(
                (stands - clouded).abs() < LEVEL,
                "The ethanol of `{scene}` stands up to {stands} and its powder is afloat up to {clouded}"
            );
        }
        let (stood, stands) = (surface(&before, "surface", ended), surface(&after, "surface", 0.0));
        assert!(
            (stood - stands).abs() < LEVEL,
            "The ethanol ends up to {stood} of the vial and opens up to {stands}"
        );
    }
}

/// `centrifuge-spin` ends with the vial of the sample taken out of its bore,
/// upright over the bore where it waited, inside the frame, the powder packed
/// under a clear extract. None of the powder is left afloat, the pellet lies
/// towards the outer wall of the foot, and the vial is as full as it opened.
/// The blank stays in its bore left of the axis, leaning with it, fuller than
/// the vial and with nothing in its ethanol. The lid is back above the
/// frame, the centrifuge from above does not show, no ethanol is spilled,
/// and the check shows in the frame, clear of both vials. The scene does not
/// wait for the ethanol to come to rest.
#[test]
fn centrifuge_spin_ends_with_a_pellet_in_the_vial_taken_out() {
    /// Share of the depth of the vial its level may end off by, and over
    /// which a pellet shows.
    const NEAR: f64 = 0.01;
    /// Radians from the foot of the vial between which the outer wall of its
    /// foot lies in the bore.
    const OUTER: (f64, f64) = (0.5, 1.1);
    /// Degrees the bores of the rotor lean towards its axis by.
    const LEAN: f64 = 45.0;
    /// Where the foot of the vial of the sample waits over its bore, from
    /// the foot of the axis of the rotor.
    const WAITS: [f64; 2] = [105.0, -120.0];
    /// Units from the middle of the drawing of a vial down to its foot, at
    /// the size the scene shows the vial at.
    const HALF: f64 = 67.0 * 0.62;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::centrifuge_spin(collection.lab(sample)).expect("The scene builds.");
        let raised = warnings(&composed);
        assert!(!raised.contains_key("Spilled"), "The ethanol raises {raised:?}");
        let (opens, ends) = (composed.output.entry_state(), composed.output.exit_state());
        let frame = shown(ends, composed.output.spec().view_box);
        let [waited, vial] = [opens, ends].map(|state| &state.instances["vial"]);
        let packed = vial.sediment.as_ref().expect("The powder is packed.");
        let layer = packed.layers.first().expect("The powder lies in a layer.");
        assert!(
            layer.pellet > NEAR && layer.afloat < NOTHING,
            "The pellet takes {} of the vial and {} is afloat",
            layer.pellet,
            layer.afloat
        );
        assert!(
            OUTER.0 < packed.towards && packed.towards < OUTER.1,
            "The pellet lies towards {} rad",
            packed.towards
        );
        let (was, level) = (waited.parts["liquid"].scale_y, vial.parts["liquid"].scale_y);
        assert!((was - level).abs() < NEAR, "The vial opens {was} full and ends {level} full");
        let axis = &ends.instances["rotor"];
        let foot = vial.y + HALF;
        let moved = [vial.x - axis.x - WAITS[0], foot - axis.y - WAITS[1], vial.rotate];
        assert!(
            moved.iter().all(|measure| measure.abs() < TOLERANCE),
            "The vial ends {moved:?} off where it waited"
        );
        let outside = frame.overhang(&vial.bounds);
        assert!(outside <= 0.0, "{outside} units of the vial end out of view");
        let [bowl, blank, lid, check] =
            ["centrifuge", "blank", "lid", "check"].map(|thing| &ends.instances[thing]);
        assert!(
            blank.x < bowl.x && (blank.rotate - LEAN).abs() < TOLERANCE,
            "The blank ends at {} turned {} degrees, the axis stands at {}",
            blank.x,
            blank.rotate,
            bowl.x
        );
        let balances = blank.parts["liquid"].scale_y;
        assert!(
            balances > level + NEAR && blank.sediment.is_none() && blank.carries.is_empty(),
            "The blank ends {balances} full, the vial {level} full"
        );
        let reaches = lid.bounds.bottom();
        assert!(reaches < frame.y, "The lid ends down to {reaches}, the frame from {}", frame.y);
        let above = ends.instances.get("above");
        assert!(
            above.is_none_or(|above| above.opacity < NOTHING),
            "The centrifuge shows from above as the scene ends"
        );
        let outside = frame.overhang(&check.bounds);
        assert!(
            check.scale_x > NOTHING && outside <= 0.0,
            "{outside} units of the check are out of view"
        );
        for (thing, stands) in [("vial", vial), ("blank", blank)] {
            assert!(
                check.bounds.right() < stands.bounds.x || check.bounds.bottom() < stands.bounds.y,
                "The check spans {:?} and the {thing} {:?}",
                check.bounds,
                stands.bounds
            );
        }
    }
}

/// `extract-take` opens with the grinding vial holding what
/// `centrifuge-spin` leaves in it. It is as full of ethanol, tinted as much by
/// the same paint, with as much powder packed the same way under the same
/// paint and none afloat, and its balls lie where they lay. The extract vial
/// opens empty with its cap swung back.
#[test]
fn extract_take_opens_holding_what_centrifuge_spin_leaves() {
    /// Share and radians the scene, which reads the end of the spin from the
    /// stored poses, may open off it by.
    const READ: f64 = 0.001;
    /// Units of the vial a ball may open off where it lay.
    const LAIN: f64 = 0.01;
    /// Degrees past which a cap is swung back.
    const SWUNG: f64 = 90.0;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let before = scenes::centrifuge_spin(collection.lab(sample)).expect("The scene builds.");
        let after = scenes::extract_take(collection.lab(sample)).expect("The scene builds.");
        let held = |state: &SceneState| {
            let vial = &state.instances["vial"];
            let solid = vial.carries.first().expect("The ethanol carried the powder.");
            let tint = vial.extracts.first().expect("The ethanol is tinted.");
            let sediment = vial.sediment.as_ref().expect("The powder is packed.");
            let layer = sediment.layers.first().expect("The powder lies in a layer.");
            (
                [
                    vial.parts["liquid"].scale_y,
                    solid.share,
                    tint.share,
                    layer.afloat,
                    layer.pellet,
                    sediment.towards,
                ],
                [solid.paint.clone(), tint.paint.clone()],
            )
        };
        let ((spun, paints), (loaded, painted)) =
            (held(before.output.exit_state()), held(after.output.entry_state()));
        assert_eq!(paints, painted, "The powder and the tint are painted otherwise");
        let measures =
            ["level", "powder carried", "tint", "powder afloat", "pellet", "way of the pellet"];
        for ((measure, ends), opens) in measures.into_iter().zip(spun).zip(loaded) {
            assert!(
                (ends - opens).abs() < READ,
                "The {measure} ends at {ends} and opens at {opens}"
            );
        }
        let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
        for ball in ["ball-0", "ball-1", "ball-2"] {
            let (lay, lies) = (offset(ends, ball, "vial"), offset(opens, ball, "vial"));
            let holder = opens.instances[ball].inside.as_deref();
            assert_eq!(holder, Some("vial"), "{ball} opens outside the vial");
            assert!(
                (lay[0] - lies[0]).abs() < LAIN && (lay[1] - lies[1]).abs() < LAIN,
                "{ball} lay {lay:?} from the foot of the vial and opens {lies:?} from it"
            );
        }
        let [empty, lid] = ["extract-vial", "extract-cap"].map(|thing| &opens.instances[thing]);
        let holds = empty.parts["liquid"].scale_y;
        assert!(
            holds.abs() < NOTHING && lid.rotate.abs() > SWUNG,
            "The extract vial opens {holds} full, its cap turned {} degrees",
            lid.rotate
        );
    }
}

/// Whether nothing of `bounds` shows in `frame`.
fn apart(frame: Rect, bounds: Rect) -> bool {
    bounds.x > frame.right()
        || bounds.right() < frame.x
        || bounds.y > frame.bottom()
        || bounds.bottom() < frame.y
}

/// Returns what `thing` spans in `state` from the camera, and how close the
/// camera is.
fn spanned(state: &SceneState, thing: &str) -> [f64; 5] {
    let camera = state.camera.expect("The camera is not on the whole view.");
    let bounds = state.instances[thing].bounds;
    [bounds.x - camera.x, bounds.y - camera.y, bounds.width, bounds.height, camera.zoom]
}

/// `extract-take` opens on the frame `centrifuge-spin` ends on. Its camera
/// is as close, and the centrifuge, its rotor, its lid, the blank and the
/// grinding vial, with their caps and the balls, span in the frame what they
/// spanned. The rack, the extract vial and the pipette, which
/// `centrifuge-spin` does not show, open outside the frame.
#[test]
fn extract_take_opens_on_the_frame_centrifuge_spin_ends_on() {
    /// Units and ratio the scene, which reads the end of the spin from the
    /// stored poses, may open off it by.
    const READ: f64 = 0.01;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let before = scenes::centrifuge_spin(collection.lab(sample)).expect("The scene builds.");
        let after = scenes::extract_take(collection.lab(sample)).expect("The scene builds.");
        let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
        let stays = [
            "centrifuge",
            "rotor",
            "lid",
            "blank",
            "blank-cap",
            "vial",
            "cap",
            "ball-0",
            "ball-1",
            "ball-2",
        ];
        for thing in stays {
            let (stood, stands) = (spanned(ends, thing), spanned(opens, thing));
            assert!(
                stood.iter().zip(&stands).all(|(last, first)| (last - first).abs() < READ),
                "The {thing} ends on {stood:?} from the camera and opens on {stands:?}"
            );
        }
        let frame = shown(opens, after.output.spec().view_box);
        for thing in ["rack", "extract-vial", "extract-cap", "pipette"] {
            let bounds = opens.instances[thing].bounds;
            assert!(apart(frame, bounds), "The {thing} opens on {bounds:?} in the frame {frame:?}");
        }
    }
}

/// `extract-take` carries the grinding vial from the centrifuge to the rack,
/// the camera with it. Until the cap of the vial swings back, the shut vial
/// stays whole in the frame and the pipette out of it. By then the camera
/// shows the whole view, and the vial hangs in the rack, as far right of its
/// middle as the extract vial hangs left of it.
#[test]
fn extract_take_carries_the_vial_to_the_rack_with_the_camera() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::extract_take(collection.lab(sample)).expect("The scene builds.");
        let (view, opens) = (composed.output.spec().view_box, composed.output.entry_state());
        let tracks = &composed.output.timeline().tracks;
        let (camera, vial) = (&tracks["camera--frame"], &tracks["vial"]);
        let [waits, lid, tool, rack, empty] =
            ["vial", "cap", "pipette", "rack", "extract-vial"].map(|thing| &opens.instances[thing]);
        let (uncaps, _) = changing(&composed, "cap", |pose| pose.rotate);
        let (left, top) = (waits.bounds.x.min(lid.bounds.x), waits.bounds.y.min(lid.bounds.y));
        let (right, bottom) = (
            waits.bounds.right().max(lid.bounds.right()),
            waits.bounds.bottom().max(lid.bounds.bottom()),
        );
        for instant in instants(&composed).into_iter().filter(|&instant| instant <= uncaps) {
            let (frame, pose) = (filmed(view, &camera.pose_at(instant)), vial.pose_at(instant));
            let carried = Rect::new(
                left + pose.translate_x,
                top + pose.translate_y,
                right - left,
                bottom - top,
            );
            let cut = frame.overhang(&carried);
            assert!(
                cut <= 0.0 && apart(frame, tool.bounds),
                "{cut} units of the vial are out of the frame {frame:?} at {instant:.3} s, and the \
             pipette spans {:?}",
                tool.bounds
            );
        }
        let frame = filmed(view, &camera.pose_at(uncaps));
        assert!(
            (frame.x - view.x).abs() < TOLERANCE
                && (frame.y - view.y).abs() < TOLERANCE
                && (frame.width - view.width).abs() < TOLERANCE,
            "The camera shows {frame:?} of the view {view:?} once the vial hangs in the rack"
        );
        let seated = vial.pose_at(uncaps);
        let middle = rack.bounds.x + rack.bounds.width / 2.0;
        let (right, left) = (waits.x + seated.translate_x - middle, middle - empty.x);
        let foot = waits.y + seated.translate_y;
        assert!(
            right > 0.0
                && (right - left).abs() < TOLERANCE
                && rack.bounds.y < foot
                && foot < rack.bounds.bottom(),
            "The vial hangs {right} units right of the middle of the rack, its foot at {foot}, the \
         extract vial {left} units left of it, and the rack spans {:?}",
            rack.bounds
        );
    }
}

/// `extract-take` reads the code of the empty extract vial before the
/// pipette comes. The line of the scanner goes down between the sides of the
/// vial, and until it has gone the pipette waits above the frame.
#[test]
fn extract_take_reads_the_code_before_the_pipette_comes() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::extract_take(collection.lab(sample)).expect("The scene builds.");
        let (view, opens) = (composed.output.spec().view_box, composed.output.entry_state());
        let tracks = &composed.output.timeline().tracks;
        let instants = instants(&composed);
        let changes = |thing: &str, before: f64, instant: f64| {
            let track = &tracks[thing];
            let (was, stands) =
                (measures(&track.pose_at(before)), measures(&track.pose_at(instant)));
            was.iter().zip(&stands).any(|(was, stands)| (was.1 - stands.1).abs() > TOLERANCE)
        };
        let read = instants
            .iter()
            .zip(&instants[1..])
            .rfind(|&(&before, &instant)| changes("beam", before, instant))
            .map(|(_, &instant)| instant)
            .expect("The line of the scanner moves.");
        let [line, coded, tool] =
            ["beam", "extract-vial", "pipette"].map(|thing| &opens.instances[thing]);
        assert!(
            coded.bounds.x < line.bounds.x
                && line.bounds.right() < coded.bounds.right()
                && coded.bounds.y < line.y
                && line.y < coded.bounds.bottom(),
            "The line spans {:?} and the extract vial {:?}",
            line.bounds,
            coded.bounds
        );
        let waits = tool.bounds.bottom();
        assert!(waits < view.y, "The pipette opens down to {waits}, the frame from {}", view.y);
        for (&before, &instant) in instants.iter().zip(&instants[1..]) {
            if instant <= read {
                assert!(
                    !changes("pipette", before, instant),
                    "The pipette moves at {instant:.3} s, the code is read at {read:.3} s"
                );
            }
        }
    }
}

/// Returns the seconds between which the tip of the pipette of `composed`
/// fills and between which it empties. What the tip holds is read as the
/// rise of the surface of its liquid on the axis of the tip over where it
/// stands as the scene opens, the highest place at which the outline of the
/// liquid crosses or touches the axis. A stretch runs from the last instant
/// the tip holds under the share `SWING` of the most it ever holds to the
/// first instant it holds all but that share, or the other way.
fn strokes(composed: &Built<StandardScene>) -> [Vec<(f64, f64)>; 2] {
    /// Share of the most the tip holds that the swing of the liquid of a
    /// carried tip moves its surface by on the axis, at most.
    const SWING: f64 = 0.05;
    let tip = &composed.output.timeline().tracks["pipette--surface-liquid"];
    let stands = |instant: f64| {
        let corners = tip.outline_at(instant).expect("The liquid of the tip is outlined.");
        let sides = corners.iter().zip(corners.iter().cycle().skip(1));
        let crossed = sides
            .filter(|(corner, next)| (corner.x <= 0.0) != (next.x <= 0.0))
            .map(|(corner, next)| corner.y - (next.y - corner.y) * corner.x / (next.x - corner.x));
        let touched =
            corners.iter().filter(|corner| corner.x.abs() < NOTHING).map(|corner| corner.y);
        crossed.chain(touched).fold(f64::INFINITY, f64::min)
    };
    let (instants, dry) = (instants(composed), stands(0.0));
    let rises: Vec<f64> = instants.iter().map(|&instant| dry - stands(instant)).collect();
    let most = rises.iter().copied().fold(0.0, f64::max);
    let (mut fills, mut empties) = (Vec::<(f64, f64)>::new(), Vec::<(f64, f64)>::new());
    let (mut full, mut since) = (false, 0.0);
    for (&instant, &rise) in instants.iter().zip(&rises) {
        let fuller = rise > (1.0 - SWING) * most;
        if !fuller && rise >= SWING * most {
            continue;
        }
        if fuller != full {
            let stretches = if fuller { &mut fills } else { &mut empties };
            stretches.push((since, instant));
        }
        (full, since) = (fuller, instant);
    }
    [fills, empties]
}

/// `extract-take` carries the clear extract over in one stroke. The tip of
/// the pipette fills once and empties once, and ends empty. The level of the
/// grinding vial falls and stays over its balls, its pellet stays packed, and
/// the extract vial ends holding a clear liquid tinted as the one that was
/// taken. No stroke asks for more than the tip reaches, and nothing is
/// spilled.
#[test]
fn extract_take_carries_the_extract_over_in_one_stroke() {
    /// Share of the depth of a vial over which a liquid shows, and which a
    /// pellet may change by.
    const NEAR: f64 = 0.01;
    /// Share of the depth of the grinding vial its balls reach up to.
    const BALLS: f64 = 0.34;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::extract_take(collection.lab(sample)).expect("The scene builds.");
        let raised = warnings(&composed);
        assert!(
            !raised.contains_key("Spilled") && !raised.contains_key("ShortTransfer"),
            "The extract raises {raised:?}"
        );
        let [fills, empties] = strokes(&composed);
        assert!(
            fills.len() == 1 && empties.len() == 1 && fills[0].1 <= empties[0].0,
            "The tip fills over {fills:?} and empties over {empties:?}"
        );
        let (opens, ends) = (composed.output.entry_state(), composed.output.exit_state());
        let holds =
            |state: &SceneState, thing: &str| state.instances[thing].parts["liquid"].scale_y;
        let (dry, drained) = (holds(opens, "pipette"), holds(ends, "pipette"));
        assert!(
            dry.abs() < NOTHING && drained.abs() < NOTHING,
            "The tip opens {dry} full and ends {drained} full"
        );
        let (was, left) = (holds(opens, "vial"), holds(ends, "vial"));
        assert!(
            was > left + NEAR && left > BALLS,
            "The grinding vial opens {was} full and ends {left} full"
        );
        let [packed, stays] = [opens, ends].map(|state| {
            state.instances["vial"]
                .sediment
                .as_ref()
                .and_then(|sediment| sediment.layers.first())
                .cloned()
                .expect("The powder is packed.")
        });
        assert!(
            (packed.pellet - stays.pellet).abs() < NEAR && stays.afloat < NOTHING,
            "The pellet opens at {} and ends at {}, with {} afloat",
            packed.pellet,
            stays.pellet,
            stays.afloat
        );
        let [source, taken] = ["vial", "extract-vial"].map(|thing| &ends.instances[thing]);
        let given = holds(ends, "extract-vial");
        assert!(given > NEAR, "The extract vial ends {given} full");
        let tints = [source, taken].map(|vial| {
            let tint = vial.extracts.first().expect("The liquid is tinted.");
            (tint.paint.clone(), tint.share)
        });
        assert!(
            tints[0].0 == tints[1].0 && (tints[0].1 - tints[1].1).abs() < NEAR,
            "The extract is tinted {:?} in the grinding vial and {:?} in the extract vial",
            tints[0],
            tints[1]
        );
        let clouded = taken.sediment.as_ref().map_or(0.0, |sediment| {
            sediment.layers.iter().map(|layer| layer.pellet + layer.afloat).sum()
        });
        assert!(clouded < NOTHING, "{clouded} of the extract vial is powder");
    }
}

/// `extract-take` holds the whole pipette in the frame while its tip fills
/// and while it empties.
#[test]
fn extract_take_holds_the_pipette_in_the_frame_while_it_draws_and_gives() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::extract_take(collection.lab(sample)).expect("The scene builds.");
        let (view, opens) = (composed.output.spec().view_box, composed.output.entry_state());
        let pipette = &composed.output.timeline().tracks["pipette"];
        let (waits, rest) = (opens.instances["pipette"].bounds, pipette.pose_at(0.0));
        let [fills, empties] = strokes(&composed);
        for instant in instants(&composed) {
            if !fills.iter().chain(&empties).any(|&(from, to)| from <= instant && instant <= to) {
                continue;
            }
            let pose = pipette.pose_at(instant);
            let stands = Rect::new(
                waits.x + pose.translate_x - rest.translate_x,
                waits.y + pose.translate_y - rest.translate_y,
                waits.width,
                waits.height,
            );
            let outside = view.overhang(&stands);
            assert!(
                outside <= 0.0,
                "{outside} units of the pipette are out of the frame at {instant:.3} s"
            );
        }
    }
}

/// `extract-take` ends with the extract vial where it opened, its cap shut
/// on the extract under its strap. The grinding vial has left by the top of
/// the frame with its cap and its balls, and is out of the frame by the time
/// the check shows. The pipette is back above the frame, and the check shows
/// whole in the frame, clear of the extract vial.
#[test]
fn extract_take_ends_with_the_extract_shut_and_the_grinding_vial_gone() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::extract_take(collection.lab(sample)).expect("The scene builds.");
        let view = composed.output.spec().view_box;
        let (opens, ends) = (composed.output.entry_state(), composed.output.exit_state());
        let tracks = &composed.output.timeline().tracks;
        for thing in ["vial", "cap", "pipette"] {
            let reaches = ends.instances[thing].bounds.bottom();
            assert!(
                reaches < view.y,
                "The {thing} ends down to {reaches}, the frame from {}",
                view.y
            );
        }
        for ball in ["ball-0", "ball-1", "ball-2"] {
            let holder = ends.instances[ball].inside.as_deref();
            assert_eq!(holder, Some("vial"), "{ball} ends outside the grinding vial");
        }
        let (sat, sits) =
            (offset(opens, "extract-vial", "rack"), offset(ends, "extract-vial", "rack"));
        assert!(
            (sat[0] - sits[0]).abs() < TOLERANCE && (sat[1] - sits[1]).abs() < TOLERANCE,
            "The extract vial opens {sat:?} from the rack and ends {sits:?} from it"
        );
        let [lid, strap, check, extract] =
            ["extract-cap", "extract-strap", "check", "extract-vial"]
                .map(|thing| &ends.instances[thing]);
        let unstrapped = tracks["extract-strap"].pose_at(0.0).opacity;
        assert!(
            lid.rotate.abs() < TOLERANCE && unstrapped < NOTHING && strap.opacity > 1.0 - NOTHING,
            "The cap ends turned {} degrees, its strap shows {unstrapped} as the scene opens and {} as it ends",
            lid.rotate,
            strap.opacity
        );
        let outside = view.overhang(&check.bounds);
        assert!(
            check.scale_x > NOTHING
                && outside <= 0.0
                && (extract.bounds.right() < check.bounds.x
                    || check.bounds.bottom() < extract.bounds.y),
            "The check spans {:?}, {outside} units outside the frame, and the extract vial {:?}",
            check.bounds,
            extract.bounds
        );
        let shows = instants(&composed)
            .into_iter()
            .find(|&instant| !hidden(&tracks["check"].pose_at(instant)))
            .expect("The check shows.");
        let (vial, hung) = (&tracks["vial"], opens.instances["vial"].bounds.bottom());
        let reaches = hung + vial.pose_at(shows).translate_y - vial.pose_at(0.0).translate_y;
        assert!(
            reaches < view.y,
            "The grinding vial reaches down to {reaches} as the check shows at {shows:.3} s"
        );
    }
}

/// `extract-take` draws the pipette under both vials and under the rack. The
/// code, the rim and the wall of a vial show over the tip that is down in
/// it, and so does the front plate of the rack.
#[test]
fn extract_take_draws_the_pipette_under_the_vials_and_their_codes() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::extract_take(collection.lab(sample)).expect("The scene builds.");
        let drawn = |thing: &str| {
            let instances = &composed.output.spec().instances;
            let place = instances.iter().position(|instance| instance.id == thing);
            place.expect("The thing stands in the scene.")
        };
        let tool = drawn("pipette");
        for thing in ["vial", "extract-vial", "rack"] {
            assert!(tool < drawn(thing), "The pipette is drawn over the {thing}");
        }
    }
}

/// `beads-wash` opens with the grinding vial above the frame, holding what
/// `extract-take` leaves in it. It is as full of an extract tinted as much by
/// the same paint, its pellet packed the same way, and its balls lie in it
/// where they lay.
#[test]
fn beads_wash_opens_holding_what_extract_take_leaves() {
    /// Share the scene, which states the end of `extract-take` as numbers,
    /// may open off it by.
    const READ: f64 = 0.001;
    /// Units of the vial a ball may open off where it lay.
    const LAIN: f64 = 0.01;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let before = scenes::extract_take(collection.lab(sample)).expect("The scene builds.");
        let after = scenes::beads_wash(collection.lab(sample)).expect("The scene builds.");
        let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
        let held = |state: &SceneState| {
            let vial = &state.instances["vial"];
            let tint = vial.extracts.first().expect("The extract is tinted.");
            let sediment = vial.sediment.as_ref().expect("The powder is packed.");
            let layer = sediment.layers.first().expect("The powder lies in a layer.");
            (
                [
                    vial.parts["liquid"].scale_y,
                    tint.share,
                    layer.afloat,
                    layer.pellet,
                    sediment.towards,
                ],
                tint.paint.clone(),
            )
        };
        let ((left, paint), (holds, painted)) = (held(ends), held(opens));
        assert_eq!(paint, painted, "The extract is tinted otherwise");
        let measures = ["level", "tint", "powder afloat", "pellet", "way of the pellet"];
        for ((measure, ended), opened) in measures.into_iter().zip(left).zip(holds) {
            assert!(
                (ended - opened).abs() < READ,
                "The {measure} ends at {ended} and opens at {opened}"
            );
        }
        for ball in ["ball-0", "ball-1", "ball-2"] {
            let (lay, lies) = (offset(ends, ball, "vial"), offset(opens, ball, "vial"));
            assert_eq!(
                opens.instances[ball].inside.as_deref(),
                Some("vial"),
                "{ball} opens outside the vial"
            );
            assert!(
                (lay[0] - lies[0]).abs() < LAIN && (lay[1] - lies[1]).abs() < LAIN,
                "{ball} lay {lay:?} from the foot of the vial and opens {lies:?} from it"
            );
        }
        let (view, reaches) =
            (after.output.spec().view_box, opens.instances["vial"].bounds.bottom());
        assert!(reaches < view.y, "The vial opens down to {reaches}, the frame from {}", view.y);
    }
}

/// `beads-wash` ends with the washed beads in the jar of clean beads under
/// its shut lid. Nothing is spilled on the way, what carried the beads or the
/// washes has left the frame, and the check shows whole in the frame, clear
/// of the jar.
#[test]
fn beads_wash_ends_with_the_beads_in_the_jar() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::beads_wash(collection.lab(sample)).expect("The scene builds.");
        let raised = warnings(&composed);
        assert!(!raised.contains_key("Spilled"), "The washes raise {raised:?}");
        let (view, ends) = (composed.output.spec().view_box, composed.output.exit_state());
        for ball in ["ball-0", "ball-1", "ball-2"] {
            assert_eq!(
                ends.instances[ball].inside.as_deref(),
                Some("jar"),
                "{ball} ends outside the jar"
            );
        }
        let lid = ends.instances["lid"].rotate;
        assert!(lid.abs() < TOLERANCE, "The lid ends turned {lid} degrees");
        for thing in ["vial", "beaker", "waste", "tray", "detergent", "water", "ethanol"] {
            let spans = ends.instances[thing].bounds;
            assert!(apart(view, spans), "The {thing} ends over {spans:?} in a frame of {view:?}");
        }
        let [check, jar] = ["check", "jar"].map(|thing| &ends.instances[thing]);
        let outside = view.overhang(&check.bounds);
        assert!(
            check.scale_x > NOTHING && outside <= 0.0 && apart(jar.bounds, check.bounds),
            "The check spans {:?}, {outside} units outside the frame, and the jar {:?}",
            check.bounds,
            jar.bounds
        );
    }
}

/// `beads-sonicate` runs the ultrasonic bath over the beads lying on the
/// floor of its basin. Each bubble shows only in the detergent, between the
/// walls of the basin and under the surface its shimmer marks. The beads
/// tremble while the bath runs, never sinking into the floor nor leaving
/// where they lie by more than a fifth of their width, and lie where they
/// lay once it stops.
#[test]
fn beads_sonicate_raises_bubbles_in_the_detergent() {
    let collection = Collection::read();
    let composed =
        scenes::beads_sonicate(collection.stage(Sample::Filter)).expect("The scene builds.");
    let (spec, tracks) = (composed.output.spec(), &composed.output.timeline().tracks);
    let spans = |thing: &str, instant: f64| {
        let placed = spec
            .instances
            .iter()
            .find(|placed| placed.id == thing)
            .expect("The thing is in the scene.");
        let drawn = composed
            .output
            .instances()
            .iter()
            .find(|drawn| drawn.id == thing)
            .expect("The thing is drawn.");
        let view = collection
            .registry
            .asset(&drawn.drawing)
            .expect("The drawing is registered.")
            .info()
            .view_box;
        let pose = tracks[thing].pose_at(instant);
        let [across, down] = numbers(&placed.at);
        let bounds = Rect::new(
            view.x + across + pose.translate_x,
            view.y + down + pose.translate_y,
            view.width,
            view.height,
        );
        (bounds, pose)
    };
    let (detergent, _) = spans("shimmer-rising", 0.0);
    let surface = detergent.y + detergent.height / 2.0;
    let bubbles: Vec<&str> =
        tracks.keys().filter(|name| name.starts_with("bubble-")).map(String::as_str).collect();
    assert!(!bubbles.is_empty(), "No bubble rises");
    let (mut trembled, instants) = (false, instants(&composed));
    for &instant in &instants {
        for &bubble in &bubbles {
            let (bounds, pose) = spans(bubble, instant);
            assert!(
                hidden(&pose)
                    || (bounds.bottom() > surface
                        && bounds.y > surface
                        && bounds.x > detergent.x
                        && bounds.right() < detergent.right()),
                "{bubble} spans {bounds:?} at {instant:.3} s, the detergent from {surface} down between {} and {}",
                detergent.x,
                detergent.right()
            );
        }
        for ball in ["ball-0", "ball-1", "ball-2"] {
            let (lay, lies) = (tracks[ball].pose_at(0.0), tracks[ball].pose_at(instant));
            let reach = spans(ball, 0.0).0.width * lay.scale_x / 5.0;
            let (across, down) =
                (lies.translate_x - lay.translate_x, lies.translate_y - lay.translate_y);
            assert!(
                down < TOLERANCE && across.hypot(down) <= reach,
                "{ball} stands {across} across and {down} down from where it lies at {instant:.3} s, beyond {reach}"
            );
            for ((measure, lay), (_, lies)) in
                measures(&lay).into_iter().zip(measures(&lies)).skip(2)
            {
                assert!(
                    (lay - lies).abs() < TOLERANCE,
                    "The {measure} of {ball} goes from {lay} to {lies} by {instant:.3} s"
                );
            }
            trembled |= across.hypot(down) > TOLERANCE;
        }
    }
    assert!(trembled, "No bead trembles");
    let stops = *instants.last().expect("The scene lasts.");
    for ball in ["ball-0", "ball-1", "ball-2"] {
        let (lay, lies) = (tracks[ball].pose_at(0.0), tracks[ball].pose_at(stops));
        let moved = (lies.translate_x - lay.translate_x).hypot(lies.translate_y - lay.translate_y);
        assert!(moved < TOLERANCE, "{ball} ends {moved} units from where it lay");
    }
}

/// Returns the longest stretch of `composed` over which no track changes its
/// pose, as the second it starts at and the seconds it lasts.
fn longest_rest(composed: &Built<StandardScene>) -> (f64, f64) {
    let tracks = &composed.output.timeline().tracks;
    let instants = instants(composed);
    let (mut longest, mut since) = ((0.0, 0.0), 0.0);
    for (&before, &instant) in instants.iter().zip(&instants[1..]) {
        let still = tracks.values().all(|track| {
            let (was, stands) =
                (measures(&track.pose_at(before)), measures(&track.pose_at(instant)));
            was.iter().zip(&stands).all(|(was, stands)| (was.1 - stands.1).abs() < TOLERANCE)
        });
        if !still {
            since = instant;
        }
        let rested = instant - since;
        if rested > longest.1 {
            longest = (since, rested);
        }
    }
    longest
}

/// Returns what a camera at the pose `camera` of its track shows of a scene
/// whose view box is `view`.
fn filmed(view: Rect, camera: &Pose) -> Rect {
    let (width, height) = (view.width / camera.scale_x, view.height / camera.scale_x);
    Rect::new(
        view.x + (view.width - width) / 2.0 - camera.translate_x / camera.scale_x,
        view.y + (view.height - height) / 2.0 - camera.translate_y / camera.scale_x,
        width,
        height,
    )
}

/// Whether the pose of `track` at the second `instant` differs from its pose
/// at the second `before`.
fn stirs(track: &Track, before: f64, instant: f64) -> bool {
    let (was, stands) = (measures(&track.pose_at(before)), measures(&track.pose_at(instant)));
    was.iter().zip(&stands).any(|(was, stands)| (was.1 - stands.1).abs() > TOLERANCE)
}

/// `extract-weigh` opens on what `extract-take` ends on. The extract vial
/// hangs as far from the rack on the bench, as full of an extract tinted as
/// much by the same paint, its cap shut under its strap, and the camera
/// shows the rack where the frame of `extract-take` holds it.
#[test]
fn extract_weigh_opens_as_extract_take_ends() {
    /// Share the scene, which reads the end of `extract-take` from the
    /// stored poses, may open off it by.
    const READ: f64 = 0.001;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let before = scenes::extract_take(collection.lab(sample)).expect("The scene builds.");
        let after = scenes::extract_weigh(collection.lab(sample)).expect("The scene builds.");
        let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
        let (hung, hangs) =
            (offset(ends, "extract-vial", "rack"), offset(opens, "extract-vial", "bench-rack"));
        assert!(
            (hung[0] - hangs[0]).abs() < TOLERANCE && (hung[1] - hangs[1]).abs() < TOLERANCE,
            "The extract vial ends {hung:?} from its rack and opens {hangs:?} from it"
        );
        let (view, frame) =
            (before.output.spec().view_box, shown(opens, after.output.spec().view_box));
        let (stood, stands) = (&ends.instances["rack"], &opens.instances["bench-rack"]);
        let (was, shows) =
            ([stood.x - view.x, stood.y - view.y], [stands.x - frame.x, stands.y - frame.y]);
        assert!(
            (view.width - frame.width).abs() < TOLERANCE
                && (was[0] - shows[0]).abs() < TOLERANCE
                && (was[1] - shows[1]).abs() < TOLERANCE,
            "The rack ends {was:?} into a frame {} wide and opens {shows:?} into one {} wide",
            view.width,
            frame.width
        );
        for thing in ["extract-cap", "extract-strap"] {
            let (ended, opened) = (&ends.instances[thing], &opens.instances[thing]);
            assert!(
                (ended.rotate - opened.rotate).abs() < TOLERANCE
                    && (ended.opacity - opened.opacity).abs() < TOLERANCE,
                "The {thing} ends turned {} degrees and showing {}, and opens turned {} and showing {}",
                ended.rotate,
                ended.opacity,
                opened.rotate,
                opened.opacity
            );
        }
        let held = |state: &SceneState| {
            let vial = &state.instances["extract-vial"];
            let tint = vial.extracts.first().expect("The extract is tinted.");
            ([vial.parts["liquid"].scale_y, tint.share], tint.paint.clone())
        };
        let ((given, paint), (holds, painted)) = (held(ends), held(opens));
        assert_eq!(paint, painted, "The extract is painted otherwise");
        for ((measure, ends), opens) in ["level", "tint"].into_iter().zip(given).zip(holds) {
            assert!(
                (ends - opens).abs() < READ,
                "The {measure} ends at {ends} and opens at {opens}"
            );
        }
    }
}

/// `extract-weigh` reads the code of the balance while the vial waits above
/// the rack on the pan. From the first move of the line of the scanner to
/// its last the vial and the camera hold still, the foot of the vial hangs
/// above the rack, and the frame holds the vial whole with its cap and the
/// line of the scanner, which goes down inside the base of the balance.
#[test]
fn extract_weigh_reads_the_code_of_the_balance_while_the_vial_waits() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::extract_weigh(collection.lab(sample)).expect("The scene builds.");
        let (view, opens) = (composed.output.spec().view_box, composed.output.entry_state());
        let tracks = &composed.output.timeline().tracks;
        let [beam, vial, camera] =
            ["beam", "extract-vial", "camera--frame"].map(|thing| &tracks[thing]);
        let instants = instants(&composed);
        let scans: Vec<f64> = instants
            .iter()
            .zip(&instants[1..])
            .filter(|&(&before, &instant)| stirs(beam, before, instant))
            .map(|(_, &instant)| instant)
            .collect();
        let (Some(&reads), Some(&read)) = (scans.first(), scans.last()) else {
            panic!("The line of the scanner never moves");
        };
        let stands = |thing: &str, track: &Track, instant: f64| {
            let waits = opens.instances[thing].bounds;
            let (rest, pose) = (track.pose_at(0.0), track.pose_at(instant));
            Rect::new(
                waits.x + pose.translate_x - rest.translate_x,
                waits.y + pose.translate_y - rest.translate_y,
                waits.width,
                waits.height,
            )
        };
        let (base, rack) = (opens.instances["balance"].bounds, opens.instances["rack"].bounds);
        for (&before, &instant) in instants.iter().zip(&instants[1..]) {
            if instant < reads || instant > read {
                continue;
            }
            for (thing, track) in [("vial", vial), ("camera", camera)] {
                assert!(
                    !stirs(track, before, instant),
                    "The {thing} moves at {instant:.3} s, the code is read from {reads:.3} s to {read:.3} s"
                );
            }
            let frame = filmed(view, &camera.pose_at(instant));
            let (hangs, line) =
                (stands("extract-vial", vial, instant), stands("beam", beam, instant));
            let held =
                [("vial", hangs), ("cap", stands("extract-cap", vial, instant)), ("line", line)];
            for (thing, spans) in held {
                let outside = frame.overhang(&spans);
                assert!(
                    outside <= 0.0,
                    "{outside} units of the {thing} are out of the frame at {instant:.3} s"
                );
            }
            assert!(
                base.x < line.x
                    && line.right() < base.right()
                    && base.y < line.y
                    && line.bottom() < base.bottom(),
                "The line spans {line:?} at {instant:.3} s and the base of the balance {base:?}"
            );
            let clear = rack.y - hangs.bottom();
            assert!(clear > 0.0, "The foot of the vial hangs {clear} units above the rack");
        }
    }
}

/// `extract-weigh` lowers the vial into the rack on the pan before the pan
/// gives. The pan holds still until the vial hangs in the rack as it ends
/// the scene in it, the line of the display lies flat until then, swings
/// while the pan gives and lies flat again as the scene ends.
#[test]
fn extract_weigh_gives_the_pan_once_the_vial_hangs_in_the_rack() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::extract_weigh(collection.lab(sample)).expect("The scene builds.");
        let tracks = &composed.output.timeline().tracks;
        let [pan, vial, rack, wave] =
            ["pan", "extract-vial", "rack", "wave"].map(|thing| &tracks[thing]);
        let instants = instants(&composed);
        let last = *instants.last().expect("The scene lasts.");
        let hangs =
            |instant: f64| vial.pose_at(instant).translate_y - rack.pose_at(instant).translate_y;
        let height = |instant: f64| wave.pose_at(instant).scale_y.abs();
        let (mut given, mut swung) = (false, 0.0_f64);
        for (&before, &instant) in instants.iter().zip(&instants[1..]) {
            if stirs(pan, before, instant) {
                given = true;
                let off = hangs(before) - hangs(last);
                assert!(
                    off.abs() < TOLERANCE,
                    "The pan gives at {instant:.3} s, the vial {off} units off where it hangs"
                );
            }
            assert!(
                given || height(instant) < NOTHING,
                "The line of the display swings at {instant:.3} s, before the pan gives"
            );
            swung = swung.max(height(instant));
        }
        assert!(
            given && swung > NOTHING && height(last) < NOTHING,
            "The pan gives, {given}, the line of the display swings {swung} high and ends {} high",
            height(last)
        );
    }
}

/// `extract-weigh` ends with the shut vial hung in the rack on the pan as
/// high over its foot as it hung in the rack on the bench, in the middle of
/// the rack and as full as it opened, and the camera on the close shot of the
/// balance. The check shows whole in the frame, clear of the vial.
#[test]
fn extract_weigh_ends_with_the_vial_hung_on_the_balance() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::extract_weigh(collection.lab(sample)).expect("The scene builds.");
        let view = composed.output.spec().view_box;
        let (opens, ends) = (composed.output.entry_state(), composed.output.exit_state());
        let (hung, hangs) =
            (offset(opens, "extract-vial", "bench-rack"), offset(ends, "extract-vial", "rack"));
        assert!(
            hangs[0].abs() < TOLERANCE && (hung[1] - hangs[1]).abs() < TOLERANCE,
            "The vial opens {hung:?} from the rack on the bench and ends {hangs:?} from the rack on the pan"
        );
        let filming = &composed.output.timeline().tracks["camera--frame"];
        let frame = filmed(view, &filming.pose_at(composed.output.spec().duration.as_secs_f64()));
        assert!(
            (frame.x - view.x).abs() < TOLERANCE
                && (frame.y - view.y).abs() < TOLERANCE
                && (frame.width - view.width).abs() < TOLERANCE,
            "The camera ends on {frame:?}, the close shot of the balance is {view:?}"
        );
        let [lid, strap, check, vial] = ["extract-cap", "extract-strap", "check", "extract-vial"]
            .map(|thing| &ends.instances[thing]);
        let (held, holds) =
            (opens.instances["extract-vial"].parts["liquid"].scale_y, vial.parts["liquid"].scale_y);
        assert!(
            lid.rotate.abs() < TOLERANCE
                && strap.opacity > 1.0 - NOTHING
                && (held - holds).abs() < TOLERANCE,
            "The cap ends turned {} degrees, its strap showing {}, the vial {holds} full of {held}",
            lid.rotate,
            strap.opacity
        );
        let outside = view.overhang(&check.bounds);
        assert!(
            check.scale_x > NOTHING
                && outside <= 0.0
                && (vial.bounds.right() < check.bounds.x || check.bounds.bottom() < vial.bounds.y),
            "The check spans {:?}, {outside} units outside the frame, and the vial {:?}",
            check.bounds,
            vial.bounds
        );
    }
}

/// The extract of `extract-weigh` stays in the foot of its vial while the
/// vial rises out of the rack on the bench, is carried to the balance and
/// comes down into the rack on the pan. At no instant does it leave the foot
/// of the vial bare, or reach higher in the vial than where the scene opens
/// it at rest by more than a ninth of the depth of the vial.
#[test]
fn extract_weigh_keeps_the_extract_in_the_foot_of_the_vial() {
    /// Share of the depth of the vial the extract may reach over where it
    /// opens at rest.
    const RISE: f64 = 1.0 / 9.0;
    /// Units of the drawing of the vial the extract may stand off the foot
    /// by.
    const BARE: f64 = 1.0;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::extract_weigh(collection.lab(sample)).expect("The scene builds.");
        let liquid = &composed.output.timeline().tracks["extract-vial--surface-liquid"];
        let spans = |instant: f64| {
            let outline = liquid.outline_at(instant).expect("The liquid has an outline.");
            outline.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(top, foot), corner| {
                (top.min(corner.y), foot.max(corner.y))
            })
        };
        let (rests, foot) = spans(0.0);
        let full = composed.output.entry_state().instances["extract-vial"].parts["liquid"].scale_y;
        let depth = (foot - rests) / full;
        for instant in instants(&composed) {
            let (top, lowest) = spans(instant);
            assert!(
                lowest > foot - BARE,
                "The extract leaves the foot of the vial bare at {instant:.3} s, down to {lowest} of {foot} only"
            );
            let reaches = (rests - top) / depth;
            assert!(
                reaches < RISE,
                "The extract reaches {reaches} of the depth of the vial over where it rests at {instant:.3} s"
            );
        }
    }
}

/// Returns the numbers of `position`.
fn numbers(position: &Position) -> [f64; 2] {
    match position {
        Position::At(place) => *place,
        Position::Anchor(point) => panic!("The place is stated at {point:?}"),
    }
}

/// Returns what `composed` states of `thing`.
fn stated<'a>(composed: &'a Built<StandardScene>, thing: &str) -> &'a InstanceSpec {
    let instances = &composed.output.spec().instances;
    instances.iter().find(|instance| instance.id == thing).expect("The thing stands in the scene.")
}

/// Returns where the pivot of `thing` stands at the second `instant` of
/// `composed`, on what it rides when it rides a thing that stands still at the
/// size of its drawing, whose origin is the zero of its units.
fn standing(composed: &Built<StandardScene>, thing: &str, instant: f64) -> [f64; 2] {
    let rides = stated(composed, thing).attach.as_ref().map_or([0.0, 0.0], |attach| {
        let holder = &composed.output.entry_state().instances[&attach.to];
        [holder.x, holder.y]
    });
    let track = &composed.output.timeline().tracks[thing];
    let (rest, pose) = (track.pose_at(0.0), track.pose_at(instant));
    [
        track.pivot.x + rides[0] + pose.translate_x - rest.translate_x,
        track.pivot.y + rides[1] + pose.translate_y - rest.translate_y,
    ]
}

/// Returns what the camera of `state` shows of a scene whose view box is
/// `view`, the view box itself when the camera is on the whole of it.
fn framed(state: &SceneState, view: Rect) -> Rect {
    if state.camera.is_some() { shown(state, view) } else { view }
}

/// Returns the seconds of `composed` at which `track` moves, from the first
/// to the last.
fn stirring(composed: &Built<StandardScene>, track: &Track) -> Vec<f64> {
    let instants = instants(composed);
    instants
        .iter()
        .zip(&instants[1..])
        .filter(|&(&before, &instant)| stirs(track, before, instant))
        .map(|(_, &instant)| instant)
        .collect()
}

/// `extract-store` opens on what `extract-weigh` ends on. The shut extract
/// vial hangs as far from the rack on the pan, the rack and the pan stand as
/// far from the balance, the vial is as full of an extract tinted as much by
/// the same paint, its cap shut under its strap, and the camera shows the
/// balance where the frame of `extract-weigh` holds it.
#[test]
fn extract_store_opens_as_extract_weigh_ends() {
    /// Share the scene, which reads the end of `extract-weigh` from the
    /// stored poses, may open off it by.
    const READ: f64 = 0.001;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let before = scenes::extract_weigh(collection.lab(sample)).expect("The scene builds.");
        let after = scenes::extract_store(collection.lab(sample)).expect("The scene builds.");
        let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
        for (thing, other) in [("extract-vial", "rack"), ("rack", "pan"), ("pan", "balance")] {
            let (stood, stands) = (offset(ends, thing, other), offset(opens, thing, other));
            assert!(
                (stood[0] - stands[0]).abs() < TOLERANCE
                    && (stood[1] - stands[1]).abs() < TOLERANCE,
                "The {thing} ends {stood:?} from the {other} and opens {stands:?} from it"
            );
        }
        let (left, shows) = (
            framed(ends, before.output.spec().view_box),
            framed(opens, after.output.spec().view_box),
        );
        let (stood, stands) = (&ends.instances["balance"], &opens.instances["balance"]);
        let (was, is) =
            ([stood.x - left.x, stood.y - left.y], [stands.x - shows.x, stands.y - shows.y]);
        assert!(
            (left.width - shows.width).abs() < TOLERANCE
                && (was[0] - is[0]).abs() < TOLERANCE
                && (was[1] - is[1]).abs() < TOLERANCE,
            "The balance ends {was:?} into a frame {} wide and opens {is:?} into one {} wide",
            left.width,
            shows.width
        );
        for thing in ["extract-cap", "extract-strap"] {
            let (ended, opened) = (&ends.instances[thing], &opens.instances[thing]);
            assert!(
                (ended.rotate - opened.rotate).abs() < TOLERANCE
                    && (ended.opacity - opened.opacity).abs() < TOLERANCE,
                "The {thing} ends turned {} degrees and showing {}, and opens turned {} and showing {}",
                ended.rotate,
                ended.opacity,
                opened.rotate,
                opened.opacity
            );
        }
        let held = |state: &SceneState| {
            let vial = &state.instances["extract-vial"];
            let tint = vial.extracts.first().expect("The extract is tinted.");
            ([vial.parts["liquid"].scale_y, tint.share], tint.paint.clone())
        };
        let ((given, paint), (holds, painted)) = (held(ends), held(opens));
        assert_eq!(paint, painted, "The extract is painted otherwise");
        for ((measure, ends), opens) in ["level", "tint"].into_iter().zip(given).zip(holds) {
            assert!(
                (ends - opens).abs() < READ,
                "The {measure} ends at {ends} and opens at {opens}"
            );
        }
    }
}

/// `extract-store` turns the vial over where it waits above the rack. The
/// vial seen from above first shows inside what the vial spans from its
/// side, which is gone by then, and a square as wide as the vial about its
/// middle lies whole in the frame and clear of the rack.
#[test]
fn extract_store_turns_the_vial_over_where_it_waits() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::extract_store(collection.lab(sample)).expect("The scene builds.");
        let (view, opens) = (composed.output.spec().view_box, composed.output.entry_state());
        let tracks = &composed.output.timeline().tracks;
        let [vial, top, camera] =
            ["extract-vial", "top", "camera--frame"].map(|thing| &tracks[thing]);
        let shows = instants(&composed)
            .into_iter()
            .find(|&instant| !hidden(&top.pose_at(instant)))
            .expect("The vial shows from above.");
        assert!(hidden(&vial.pose_at(shows)), "The vial shows from its side at {shows:.3} s");
        let (hung, middle) =
            (opens.instances["extract-vial"].bounds, standing(&composed, "top", shows));
        let risen = vial.pose_at(shows).translate_y - vial.pose_at(0.0).translate_y;
        assert!(
            hung.x < middle[0]
                && middle[0] < hung.right()
                && hung.y + risen < middle[1]
                && middle[1] < hung.bottom() + risen,
            "The vial shows from above at {middle:?}, off the vial, which spans {hung:?} {risen} units down"
        );
        let seen = Rect::new(
            middle[0] - hung.width / 2.0,
            middle[1] - hung.width / 2.0,
            hung.width,
            hung.width,
        );
        let outside = filmed(view, &camera.pose_at(shows)).overhang(&seen);
        let clear = opens.instances["rack"].bounds.y - seen.bottom();
        assert!(
            outside <= 0.0 && clear > 0.0,
            "{outside} units of the vial seen from above are out of the frame, and it ends {clear} units above the rack"
        );
    }
}

/// `extract-store` sets the vial in the first place of the box. When the box
/// starts to turn the vial seen from above stands on the mark of the place,
/// at the size of its drawing, the mark showed before the vial came down,
/// and the frame holds the box whole.
#[test]
fn extract_store_sets_the_vial_in_the_place_its_mark_shows() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::extract_store(collection.lab(sample)).expect("The scene builds.");
        let (view, opens) = (composed.output.spec().view_box, composed.output.entry_state());
        let tracks = &composed.output.timeline().tracks;
        let [top, mark, camera] = ["top", "mark", "camera--frame"].map(|thing| &tracks[thing]);
        let (turns, _) = changing(&composed, "box", |pose| pose.scale_y);
        let set = turns - 2.0 / f64::from(RATE);
        let (stands, marked) = (standing(&composed, "top", set), standing(&composed, "mark", set));
        assert!(
            (stands[0] - marked[0]).abs() < TOLERANCE && (stands[1] - marked[1]).abs() < TOLERANCE,
            "The vial stands at {stands:?} and the mark of its place at {marked:?}"
        );
        let (rest, pose) = (top.pose_at(0.0), top.pose_at(set));
        let size = stated(&composed, "top").scale * pose.scale_x / rest.scale_x;
        assert!(
            (size - 1.0).abs() < TOLERANCE,
            "The vial stands in its place at {size} of its drawing"
        );
        let marks = instants(&composed)
            .into_iter()
            .find(|&instant| !hidden(&mark.pose_at(instant)))
            .expect("The mark shows.");
        let lands = *stirring(&composed, top).last().expect("The vial moves.");
        assert!(
            marks < lands,
            "The mark shows at {marks:.3} s and the vial is down at {lands:.3} s"
        );
        let outside = filmed(view, &camera.pose_at(set)).overhang(&opens.instances["box"].bounds);
        assert!(outside <= 0.0, "{outside} units of the box are out of the frame at {set:.3} s");
    }
}

/// `extract-store` shuts the box before its code is read. From the first
/// move of the line of the scanner to its last the lid, the body and the
/// camera hold still and the line goes down inside the front of the body.
/// The scene ends with the lid level on the body, over its middle, the box
/// seen from above gone, and the check whole in the frame, clear of the box.
#[test]
fn extract_store_shuts_the_box_before_its_code_is_read() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::extract_store(collection.lab(sample)).expect("The scene builds.");
        let ends = composed.output.exit_state();
        let tracks = &composed.output.timeline().tracks;
        let [beam, lid, front, camera] =
            ["beam", "lid", "front", "camera--frame"].map(|thing| &tracks[thing]);
        let scans = stirring(&composed, beam);
        let (Some(&reads), Some(&read)) = (scans.first(), scans.last()) else {
            panic!("The line of the scanner never moves");
        };
        let [body, cover, check] = ["front", "lid", "check"].map(|thing| &ends.instances[thing]);
        let instants = instants(&composed);
        for (&before, &instant) in instants.iter().zip(&instants[1..]) {
            if instant < reads || instant > read {
                continue;
            }
            for (thing, track) in [("lid", lid), ("body", front), ("camera", camera)] {
                assert!(
                    !stirs(track, before, instant),
                    "The {thing} moves at {instant:.3} s, the code is read from {reads:.3} s to {read:.3} s"
                );
            }
            let line = standing(&composed, "beam", instant);
            assert!(
                body.bounds.x < line[0]
                    && line[0] < body.bounds.right()
                    && body.bounds.y < line[1]
                    && line[1] < body.bounds.bottom(),
                "The line stands at {line:?} at {instant:.3} s and the body spans {:?}",
                body.bounds
            );
        }
        let off = cover.bounds.center().x - body.bounds.center().x;
        assert!(
            cover.rotate.abs() < TOLERANCE
                && cover.opacity > 1.0 - NOTHING
                && off.abs() < TOLERANCE
                && cover.bounds.y < body.bounds.y
                && cover.bounds.bottom() > body.bounds.y,
            "The lid ends turned {} degrees, showing {}, {off} units off the middle of the body, over {:?} of a body over {:?}",
            cover.rotate,
            cover.opacity,
            cover.bounds,
            body.bounds
        );
        assert!(!ends.instances.contains_key("box"), "The box seen from above still shows");
        let frame = shown(ends, composed.output.spec().view_box);
        let outside = frame.overhang(&check.bounds);
        assert!(
            check.scale_x > NOTHING
                && outside <= 0.0
                && frame.overhang(&body.bounds.union(&cover.bounds)) <= 0.0
                && check.bounds.bottom() < cover.bounds.y,
            "The check spans {:?}, {outside} units outside the frame, and the lid {:?}",
            check.bounds,
            cover.bounds
        );
    }
}

/// Units of paper on either side of the lid of the vial box in its drawing,
/// which its bounds count.
const LID_PAPER: f64 = 2.5;

/// `extract-store` shows one box from above and from its front. The lid that
/// shuts it ends as wide as the box seen from above opens, over the same
/// middle.
#[test]
fn extract_store_keeps_the_width_of_the_box_as_it_turns() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::extract_store(collection.lab(sample)).expect("The scene builds.");
        let (opens, ends) = (composed.output.entry_state(), composed.output.exit_state());
        let (above, cover) = (opens.instances["box"].bounds, &ends.instances["lid"]);
        let wide = cover.bounds.width - 2.0 * LID_PAPER * cover.scale_x;
        assert!(
            (above.width - wide).abs() < TOLERANCE
                && (above.center().x - cover.bounds.center().x).abs() < TOLERANCE,
            "The box is {} units wide from above about {} and its lid {wide} about {}",
            above.width,
            above.center().x,
            cover.bounds.center().x
        );
    }
}

/// Returns what `bounds` spans of `frame`, as shares of its width and of its
/// height.
fn share_of(frame: Rect, bounds: Rect) -> [f64; 4] {
    [
        (bounds.x - frame.x) / frame.width,
        (bounds.y - frame.y) / frame.height,
        bounds.width / frame.width,
        bounds.height / frame.height,
    ]
}

/// `vial-box-freeze` opens on what `extract-store` ends on. The shut box
/// spans of its frame what the body and the lid span of the last frame of
/// `extract-store`, and neither the freezer nor its door shows.
#[test]
fn vial_box_freeze_opens_as_extract_store_ends() {
    /// Units of paper round the whole vial box in its drawing, which its
    /// bounds count.
    const BOX_PAPER: f64 = 3.0;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let before = scenes::extract_store(collection.lab(sample)).expect("The scene builds.");
        let after = approved(scenes::vial_box_freeze)(&collection).expect("The scene builds.");
        let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
        let (left, shows) = (
            shown(ends, before.output.spec().view_box),
            shown(opens, after.output.spec().view_box),
        );
        let lid = &ends.instances["lid"];
        let parts = ends.instances["front"].bounds.union(&lid.bounds);
        let more = (BOX_PAPER - LID_PAPER) * lid.scale_x;
        let shut = Rect::new(
            parts.x - more,
            parts.y - more,
            parts.width + 2.0 * more,
            parts.height + 2.0 * more,
        );
        let (spanned, spans) =
            (share_of(left, shut), share_of(shows, opens.instances["box"].bounds));
        for (was, is) in spanned.into_iter().zip(spans) {
            assert!(
                (was - is).abs() < TOLERANCE,
                "The box ends over {spanned:?} of its frame and opens over {spans:?}"
            );
        }
        for thing in ["freezer", "door"] {
            let bounds = opens.instances[thing].bounds;
            assert!(apart(shows, bounds), "The {thing} spans {bounds:?} of the frame {shows:?}");
        }
    }
}

/// `vial-box-freeze` draws back to the freezer before its code is read. The
/// box stays whole in the frame while the camera moves, and from the first
/// move of the line of the scanner to its last the camera holds the frame of
/// the freezer and the box waits beside it.
#[test]
fn vial_box_freeze_draws_back_before_the_code_of_the_freezer_is_read() {
    let collection = Collection::read();
    let composed = approved(scenes::vial_box_freeze)(&collection).expect("The scene builds.");
    let (view, opens) = (composed.output.spec().view_box, composed.output.entry_state());
    let tracks = &composed.output.timeline().tracks;
    let [beam, kept, camera] = ["beam", "box", "camera--frame"].map(|thing| &tracks[thing]);
    let (scans, moves) = (stirring(&composed, beam), stirring(&composed, camera));
    let (Some(&reads), Some(&read), Some(&held)) = (scans.first(), scans.last(), moves.last())
    else {
        panic!("The line of the scanner or the camera never moves");
    };
    assert!(held < reads, "The camera moves until {held:.3} s, the code is read from {reads:.3} s");
    let stows = *stirring(&composed, kept).first().expect("The box moves.");
    assert!(read < stows, "The box moves at {stows:.3} s, the code is read until {read:.3} s");
    let waits = opens.instances["box"].bounds;
    for instant in instants(&composed).into_iter().filter(|&instant| instant <= held) {
        let outside = filmed(view, &camera.pose_at(instant)).overhang(&waits);
        assert!(
            outside <= 0.0,
            "{outside} units of the box are out of the frame at {instant:.3} s"
        );
    }
    let frame = filmed(view, &camera.pose_at(reads));
    assert!(
        (frame.x - view.x).abs() < TOLERANCE
            && (frame.y - view.y).abs() < TOLERANCE
            && (frame.width - view.width).abs() < TOLERANCE,
        "The camera holds {frame:?} while the code is read, the frame of the freezer is {view:?}"
    );
}

/// `vial-box-freeze` ends with the box where `vial-box-retrieve` finds it,
/// as far from the freezer on its shelf, behind a door as shut.
#[test]
fn vial_box_freeze_ends_with_the_box_where_vial_box_retrieve_finds_it() {
    let collection = Collection::read();
    let before = approved(scenes::vial_box_freeze)(&collection).expect("The scene builds.");
    let after = approved(scenes::vial_box_retrieve)(&collection).expect("The scene builds.");
    let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
    for thing in ["box", "door"] {
        let (stood, stands) = (offset(ends, thing, "freezer"), offset(opens, thing, "freezer"));
        assert!(
            (stood[0] - stands[0]).abs() < TOLERANCE && (stood[1] - stands[1]).abs() < TOLERANCE,
            "The {thing} ends {stood:?} from the freezer and is found {stands:?} from it"
        );
    }
    let (shut, found) = (&ends.instances["door"], &opens.instances["door"]);
    assert!(
        (shut.scale_x - found.scale_x).abs() < TOLERANCE,
        "The door ends at {} of its width and is found at {}",
        shut.scale_x,
        found.scale_x
    );
}

/// A function that composes a scene from the collection.
type Compose = fn(&Collection) -> Result<Built<StandardScene>, BuildError>;

/// The scenes held to their beat, each under its name.
const SCENES: [(&str, Compose); 62] = [
    ("site-video", |collection| scenes::site_video(collection.stage(Sample::Filter))),
    ("sample-video", |collection| scenes::sample_video(collection.stage(Sample::Filter))),
    ("splat-recording", |collection| scenes::splat_recording(collection.stage(Sample::Filter))),
    ("ecosystem-photo", |collection| scenes::ecosystem_photo(collection.stage(Sample::Filter))),
    ("sample-photo", |collection| scenes::sample_photo(collection.stage(Sample::Filter))),
    ("labelled-sample-photo", |collection| {
        scenes::labelled_sample_photo(collection.stage(Sample::Filter))
    }),
    ("detail-photo-leaf", |collection| scenes::detail_photo_leaf(collection.stage(Sample::Filter))),
    ("detail-photo-flower", |collection| {
        scenes::detail_photo_flower(collection.stage(Sample::Filter))
    }),
    ("detail-photo-herbivory", |collection| {
        scenes::detail_photo_herbivory(collection.stage(Sample::Filter))
    }),
    ("detail-photo-refuge", |collection| {
        scenes::detail_photo_refuge(collection.stage(Sample::Filter))
    }),
    ("label-photo", |collection| scenes::label_photo(collection.stage(Sample::Filter))),
    ("blade-clean", |collection| scenes::blade_clean(collection.stage(Sample::Filter))),
    ("leaf-cut-scalpel", |collection| scenes::leaf_cut_scalpel(collection.stage(Sample::Filter))),
    ("leaf-cut-scissors", |collection| scenes::leaf_cut_scissors(collection.stage(Sample::Filter))),
    ("flower-cut-scalpel", |collection| {
        scenes::flower_cut_scalpel(collection.stage(Sample::Filter))
    }),
    ("root-cut-scalpel", |collection| scenes::root_cut_scalpel(collection.stage(Sample::Filter))),
    ("root-cut-scissors", |collection| scenes::root_cut_scissors(collection.stage(Sample::Filter))),
    ("fruit-cut-scissors", |collection| {
        scenes::fruit_cut_scissors(collection.stage(Sample::Filter))
    }),
    ("fruit-cut-scalpel", |collection| scenes::fruit_cut_scalpel(collection.stage(Sample::Filter))),
    ("bark-cut-gouge", bark_cut_gouge),
    ("leaf-wrap", |collection| scenes::leaf_wrap(collection.stage(Sample::Filter))),
    ("tube-scan", |collection| scenes::tube_scan(collection.stage(Sample::Filter))),
    ("box-preserve", |collection| scenes::box_preserve(collection.stage(Sample::Filter))),
    ("box-freeze", |collection| {
        scenes::box_freeze(collection.stage(Sample::Filter), Displays::default())
    }),
    ("box-retrieve", |collection| {
        scenes::box_retrieve(collection.stage(Sample::Filter), Displays::default())
    }),
    ("tube-retrieve", |collection| scenes::tube_retrieve(collection.stage(Sample::Filter))),
    ("tube-dry", |collection| {
        scenes::tube_dry(collection.stage(Sample::Filter), Displays::default())
    }),
    ("tube-dried", |collection| {
        scenes::tube_dried(collection.stage(Sample::Filter), Displays::default())
    }),
    ("packet-weigh", |collection| scenes::packet_weigh(collection.stage(Sample::Filter))),
    ("fraction-weigh", |collection| scenes::fraction_weigh(collection.lab(Sample::Filter))),
    ("packet-return", |collection| scenes::packet_return(collection.lab(Sample::Filter))),
    ("balls-drop", |collection| scenes::balls_drop(collection.lab(Sample::Filter))),
    ("vial-clamp", |collection| scenes::vial_clamp(collection.lab(Sample::Filter))),
    ("vial-grind", |collection| scenes::vial_grind(collection.lab(Sample::Filter))),
    ("ethanol-dose", |collection| scenes::ethanol_dose(collection.lab(Sample::Filter))),
    ("wet-grind", |collection| scenes::wet_grind(collection.lab(Sample::Filter))),
    ("centrifuge-spin", |collection| scenes::centrifuge_spin(collection.lab(Sample::Filter))),
    ("extract-take", |collection| scenes::extract_take(collection.lab(Sample::Filter))),
    ("extract-weigh", |collection| scenes::extract_weigh(collection.lab(Sample::Filter))),
    ("extract-store", |collection| scenes::extract_store(collection.lab(Sample::Filter))),
    ("vial-box-freeze", |collection| {
        scenes::vial_box_freeze(collection.stage(Sample::Filter), Displays::default())
    }),
    ("beads-wash", |collection| scenes::beads_wash(collection.lab(Sample::Filter))),
    ("beads-sonicate", |collection| scenes::beads_sonicate(collection.stage(Sample::Filter))),
    ("insect-catch", |collection| scenes::insect_catch(collection.stage(Sample::Insect))),
    ("insect-place", |collection| scenes::insect_place(collection.lab(Sample::Insect))),
    ("box-preserve-insect", |collection| scenes::box_preserve(collection.stage(Sample::Insect))),
    ("box-freeze-insect", |collection| {
        scenes::box_freeze(collection.stage(Sample::Insect), Displays::default())
    }),
    ("box-retrieve-insect", |collection| {
        scenes::box_retrieve(collection.stage(Sample::Insect), Displays::default())
    }),
    ("tube-retrieve-insect", |collection| scenes::tube_retrieve(collection.stage(Sample::Insect))),
    ("tube-dry-insect", |collection| {
        scenes::tube_dry(collection.stage(Sample::Insect), Displays::default())
    }),
    ("tube-dried-insect", |collection| {
        scenes::tube_dried(collection.stage(Sample::Insect), Displays::default())
    }),
    ("packet-weigh-insect", |collection| scenes::packet_weigh(collection.stage(Sample::Insect))),
    ("balls-drop-insect", |collection| scenes::balls_drop(collection.lab(Sample::Insect))),
    ("vial-clamp-insect", |collection| scenes::vial_clamp(collection.lab(Sample::Insect))),
    ("vial-grind-insect", |collection| scenes::vial_grind(collection.lab(Sample::Insect))),
    ("ethanol-dose-insect", |collection| scenes::ethanol_dose(collection.lab(Sample::Insect))),
    ("wet-grind-insect", |collection| scenes::wet_grind(collection.lab(Sample::Insect))),
    ("centrifuge-spin-insect", |collection| {
        scenes::centrifuge_spin(collection.lab(Sample::Insect))
    }),
    ("extract-take-insect", |collection| scenes::extract_take(collection.lab(Sample::Insect))),
    ("extract-weigh-insect", |collection| scenes::extract_weigh(collection.lab(Sample::Insect))),
    ("extract-store-insect", |collection| scenes::extract_store(collection.lab(Sample::Insect))),
    ("beads-wash-insect", |collection| scenes::beads_wash(collection.lab(Sample::Insect))),
];

/// The scenes of what is measured, each under its name, with a vial of the
/// sample in the first place of the holder.
const MEASURED: [(&str, Compose); 6] = [
    ("vial-place", |collection| {
        let cell = Cell::new(3, 3).expect("The box has the cell.");
        let boxed = VialBox::default().with(cell, Content::Sample);
        let carried = Carried { from: Cell::FIRST, to: Seat::FIRST, content: Content::Blank };
        scenes::vial_place(collection.stage(Sample::Filter), &boxed, &first_vial(), carried)
    }),
    ("vial-box-retrieve", |collection| {
        scenes::vial_box_retrieve(collection.stage(Sample::Filter), Displays::default())
    }),
    ("holder-dock", |collection| {
        scenes::holder_dock(collection.stage(Sample::Filter), &first_vial(), Solvents::STOCKED)
    }),
    ("system-scan", |collection| {
        scenes::system_scan(collection.stage(Sample::Filter), Solvents::STOCKED)
    }),
    ("sequence-start-positive", |collection| started(collection, Polarity::Positive)),
    ("sequence-start-negative", |collection| started(collection, Polarity::Negative)),
];

/// Returns the scene of the first vial measured in `polarity`.
fn started(
    collection: &Collection,
    polarity: Polarity,
) -> Result<Built<StandardScene>, BuildError> {
    let stage = collection.stage(Sample::Filter);
    scenes::sequence_start(stage, polarity, &first_vial(), Solvents::STOCKED, Seat::FIRST)
}

/// Returns the scene of the bark cut off the tree, the plant sampled there.
fn bark_cut_gouge(collection: &Collection) -> Result<Built<StandardScene>, BuildError> {
    let cast = collection.casts[0].clone().fill("source", "tree");
    scenes::bark_cut_gouge(Stage { cast: &cast, ..collection.stage(Sample::Filter) })
}

/// Returns the drawing `text` with everything in it `across` times as wide and
/// `down` times as tall.
fn stretched(text: &str, [across, down]: [f64; 2]) -> String {
    let (root, content) = text.split_once('>').expect("A drawing has a root.");
    let content = content.trim_end().strip_suffix("</svg>").expect("A drawing ends its root.");
    let (before, after) = root.split_once("viewBox=\"").expect("A drawing has a view box.");
    let (sides, after) = after.split_once('"').expect("A view box ends.");
    let sides: Vec<String> = sides
        .split_whitespace()
        .zip([across, down, across, down])
        .map(|(side, by)| (by * side.parse::<f64>().expect("A side is a number.")).to_string())
        .collect();
    let sides = sides.join(" ");
    format!(
        "{before}viewBox=\"{sides}\"{after}><g transform=\"scale({across} {down})\">{content}</g></svg>"
    )
}

/// Returns how `large` first departs from `drawn`, two builds of one scene.
fn departure(drawn: &Built<StandardScene>, large: &Built<StandardScene>) -> Option<String> {
    let (raised, warned) = (warnings(drawn), warnings(large));
    if raised != warned {
        return Some(format!("warns {warned:?} for {raised:?}"));
    }
    let [ours, theirs] = [drawn, large].map(|built| &built.output.timeline().tracks);
    if !ours.keys().eq(theirs.keys()) {
        return Some("has other tracks".to_owned());
    }
    ours.iter().zip(theirs.values()).find_map(|((name, track), other)| {
        let apart = |wanted: f64, got: f64| (wanted - got).abs() >= TOLERANCE;
        if placement(track).into_iter().zip(placement(other)).any(|(one, two)| apart(one, two)) {
            return Some(format!(
                "places `{name}` at {:?} for {:?}",
                placement(other),
                placement(track)
            ));
        }
        instants(drawn).into_iter().find_map(|instant| {
            let poses = [track, other].map(|track| measures(&track.pose_at(instant)));
            poses[0].into_iter().zip(poses[1]).find_map(|((measure, wanted), (_, got))| {
                apart(wanted, got).then(|| {
                    format!("has {measure} {got} of `{name}` at {instant:.3} s for {wanted}")
                })
            })
        })
    })
}

/// Returns the project with each asset of the cast and each of `others` drawn
/// `by` times as wide and as tall.
fn redrawn(others: &[&str], by: [f64; 2]) -> Collection {
    let mut collection = Collection::read();
    let fills = ["cast.toml", "samples/insect.toml", "samples/soil.toml"].into_iter();
    let fills = fills.flat_map(|name| {
        let fills = std::fs::read_to_string(folder().join(name)).expect("The fills are read.");
        toml::from_str::<BTreeMap<String, Fill>>(&fills).expect("The fills parse.")
    });
    let drawings =
        fills.flat_map(|(_, fill)| core::iter::once(fill.drawing).chain(fill.views.into_values()));
    for drawing in drawings.chain(others.iter().map(|&other| other.to_owned())) {
        // A part has no file of its own.
        let whole = drawing.split_once('/').map_or(drawing.as_str(), |(whole, _)| whole);
        let text = std::fs::read_to_string(folder().join(format!("assets/{whole}.svg")))
            .expect("A drawing is read.");
        let other = SvgAsset::parse(&stretched(&text, by)).expect("A drawing parses.");
        collection.registry.register_asset(whole, other);
    }
    collection
}

/// Returns what `check` finds against each scene, several checked at once.
fn found_in_scenes(check: impl Fn(&str, Compose) -> Option<String> + Sync) -> Vec<String> {
    /// Threads the scenes are built on.
    const WORKERS: usize = 8;
    let scenes: Vec<_> = SCENES.iter().chain(&MEASURED).collect();
    let next = AtomicUsize::new(0);
    let worker = || -> Vec<String> {
        core::iter::from_fn(|| scenes.get(next.fetch_add(1, Ordering::Relaxed)).copied())
            .filter_map(|&(name, compose)| check(name, compose))
            .collect()
    };
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..WORKERS).map(|_| scope.spawn(worker)).collect();
        workers.into_iter().flat_map(|worker| worker.join().expect("A worker ends.")).collect()
    })
}

/// Every scene plays alike when the assets are drawn twice as large, each
/// being brought to the room the scene has for it. How a cut part falls hangs
/// on the least change of an outline, so a cut is held to where the part
/// ends, inside the filter.
#[test]
fn scenes_play_alike_whatever_size_the_assets_are_drawn_at() {
    let (collection, large) = (Collection::read(), redrawn(&[], [2.0, 2.0]));
    // The tree also stands in a scene as scenery, which no room is given to.
    let wooded = redrawn(&["tree"], [2.0, 2.0]);
    let departing = found_in_scenes(|name, compose| {
        let large = if name == "bark-cut-gouge" { &wooded } else { &large };
        let large = match compose(large) {
            Ok(large) => large,
            Err(error) => return Some(format!("`{name}` fails, {error}")),
        };
        if let Some((part, _)) = name.split_once("-cut-") {
            let exit = large.output.exit_state();
            let holder = exit.instances.get(part).and_then(|freed| freed.inside.as_deref());
            return (holder != Some("filter")).then(|| format!("`{name}` drops the {part}"));
        }
        let drawn = compose(&collection).expect("The scene builds.");
        departure(&drawn, &large).map(|how| format!("`{name}` {how}"))
    });
    assert!(departing.is_empty(), "{}", departing.join("\n"));
}

/// Every scene plays with assets of other proportions. Each thing ends in what
/// holds it with the assets of the project, and nothing goes wrong that goes
/// right with them. Bodies recorded with one drawing may still settle at the
/// end, leave the frame or break into more grains with another, and a cut leaf
/// may miss a filter narrower than itself.
#[test]
fn scenes_play_with_assets_of_other_proportions() {
    /// What any scene may warn of with other drawings alone.
    const RECORDED: [&str; 3] = ["ElementLimit", "OutOfBounds", "Settling"];
    /// What the scenes of a name may warn of with other drawings alone. A low
    /// reagent bottle lets its last liquid swing out as it turns back, and a
    /// box narrower than the tube cannot hold it.
    const ALLOWED: [(&str, &str); 2] =
        [("beads-wash", "Spilled"), ("box-preserve", "PassingThrough")];
    let collection = Collection::read();
    let shapes = [[1.15, 0.9], [0.9, 1.15]].map(|by| (by, redrawn(&[], by)));
    let holders = |built: &Built<StandardScene>| -> BTreeMap<String, Option<String>> {
        let exit = built.output.exit_state();
        exit.instances.iter().map(|(id, left)| (id.clone(), left.inside.clone())).collect()
    };
    let failing = found_in_scenes(|name, compose| {
        let drawn = compose(&collection).expect("The scene builds.");
        let (raised, held) = (warnings(&drawn), holders(&drawn));
        let failures: Vec<String> = shapes
            .iter()
            .filter_map(|(by, project)| {
                let other = match compose(project) {
                    Ok(other) => other,
                    Err(error) => return Some(format!("`{name}` by {by:?} fails, {error}")),
                };
                let warned: Vec<String> = warnings(&other)
                    .into_keys()
                    .filter(|code| {
                        !raised.contains_key(code)
                            && !STATED.contains(&code.as_str())
                            && !RECORDED.contains(&code.as_str())
                            && !ALLOWED
                                .iter()
                                .any(|(scene, allowed)| name.starts_with(scene) && code == allowed)
                    })
                    .collect();
                let astray: Vec<String> = holders(&other)
                    .into_iter()
                    .filter(|(id, holder)| {
                        !name.contains("-cut-") && held.get(id).is_some_and(|held| held != holder)
                    })
                    .map(|(id, holder)| format!("{id} in {holder:?}"))
                    .collect();
                (!warned.is_empty() || !astray.is_empty())
                    .then(|| format!("`{name}` by {by:?} warns {warned:?} and ends {astray:?}"))
            })
            .collect();
        (!failures.is_empty()).then(|| failures.join("\n"))
    });
    assert!(failing.is_empty(), "{}", failing.join("\n"));
}

/// Every scene keeps its beat. From its opening to its seam, nothing a scene
/// shows stands still for longer than half a second.
#[test]
fn no_scene_rests_longer_than_half_a_second() {
    /// Seconds a scene may rest for.
    const REST: f64 = 0.5;
    let collection = Collection::read();
    let resting: Vec<String> = SCENES
        .iter()
        .filter_map(|(name, compose)| {
            let composed = compose(&collection).expect("The scene builds.");
            let (from, lasts) = longest_rest(&composed);
            (lasts > REST + TOLERANCE)
                .then(|| format!("`{name}` for {lasts:.2} s from {from:.2} s"))
        })
        .collect();
    assert!(resting.is_empty(), "Nothing moves in {}", resting.join(", "));
}

/// While the camera of `splat-recording` goes round the plant, each low plant
/// of the ring shows once at every instant, behind the plant or before it, and
/// its two drawings stand within a hundredth of the frame of each other as it
/// changes sides. Once the
/// camera is round, the plant and its paper edge face it as they did at first
/// and all twelve directions are marked.
#[test]
fn splat_recording_shows_each_thing_of_the_ring_once() {
    /// Seconds between which the camera goes round.
    const ROUND: (f64, f64) = (1.2, 5.2);
    let collection = Collection::read();
    let composed =
        scenes::splat_recording(collection.stage(Sample::Filter)).expect("The scene builds.");
    let tracks = &composed.output.timeline().tracks;
    for index in 0..6 {
        let sides = ["behind", "before"].map(|side| &tracks[&format!("low-{side}-{index}")]);
        let mut shown = None;
        for instant in instants(&composed).into_iter().filter(|&instant| instant <= ROUND.1) {
            let poses = sides.map(|side| side.pose_at(instant));
            let front = poses[1].opacity > 0.5;
            assert!(
                (poses[0].opacity + poses[1].opacity - 1.0).abs() < TOLERANCE,
                "Plant {index} shows {} times at {instant:.3} s",
                poses[0].opacity + poses[1].opacity
            );
            if shown.replace(front).is_some_and(|before| before != front) {
                let apart = (poses[0].translate_x - poses[1].translate_x)
                    .hypot(poses[0].translate_y - poses[1].translate_y);
                assert!(apart < 2.4, "Plant {index} jumps by {apart:.2} at {instant:.3} s");
            }
        }
    }
    for part in ["plant--part-left", "plant--part-stalk", "edge--part-left", "edge--part-stalk"] {
        let faces = [0.0, ROUND.1].map(|instant| tracks[part].pose_at(instant).scale_x);
        assert!(faces.iter().all(|face| (face - 1.0).abs() < TOLERANCE), "{part} faces {faces:?}");
    }
    for index in 0..12 {
        let mark = &tracks[&format!("directions--part-direction-{index}")];
        let sizes = [0.0, ROUND.1 + 0.05].map(|instant| mark.pose_at(instant).scale_x);
        assert!(sizes[0] < 0.5 && sizes[1] > 0.95, "Direction {index} is marked {sizes:?}");
    }
}

/// The video that plays inside the card shows what the camera filmed. Each
/// thing the camera passes goes across the picture as far as it went across
/// the frame, at the size of the picture, and ends where it stood in the frame
/// as the recording stopped.
#[test]
fn videos_play_again_what_the_camera_filmed() {
    /// Seconds between which the camera travels.
    const TRAVEL: (f64, f64) = (1.35, 4.25);
    /// Size of the picture inside the card.
    const PICTURE: f64 = 0.22;
    let collection = Collection::read();
    for compose in [scenes::site_video, scenes::sample_video] {
        let composed = compose(collection.stage(Sample::Filter)).expect("The scene builds.");
        let timeline = composed.output.timeline();
        let ends = timeline.duration;
        let crossed = |track: &str, from: f64, to: f64| {
            let track = &timeline.tracks[track];
            track.pose_at(to).translate_x - track.pose_at(from).translate_x
        };
        let travelled = crossed("camera--frame", TRAVEL.0, TRAVEL.1);
        assert!(travelled > 0.0, "The camera travels {travelled}");
        let instances = &composed.output.spec().instances;
        let taped: Vec<_> = instances
            .iter()
            .filter_map(|picture| {
                let filmed = picture.id.strip_prefix("taped-")?;
                Some((picture, instances.iter().find(|thing| thing.id == filmed)?))
            })
            .collect();
        assert!(taped.len() > 10, "The card shows {} things", taped.len());
        for (picture, thing) in taped {
            let passed = travelled / thing.depth.unwrap_or(1.0);
            let played = crossed(&picture.id, 0.0, ends);
            assert!(
                (played - passed * PICTURE).abs() < TOLERANCE,
                "`{}` goes by {played:.3} in the card and by {passed:.3} in the frame",
                thing.id
            );
        }
    }
}

/// `centrifuge-spin` leaves the two facing vials to be taken in. For half a
/// second from the instant the blank sits in its bore the vials, the
/// centrifuge and the camera hold their poses, and the lid stays above the
/// frame.
#[test]
fn centrifuge_spin_holds_the_facing_vials_for_half_a_second() {
    /// Seconds the vials are held for once the blank sits.
    const GRACE: f64 = 0.5;
    let collection = Collection::read();
    for sample in Sample::ALL {
        let composed = scenes::centrifuge_spin(collection.lab(sample)).expect("The scene builds.");
        let opens = composed.output.entry_state();
        let tracks = &composed.output.timeline().tracks;
        let instants = instants(&composed);
        let changes = |thing: &str, before: f64, instant: f64| {
            let track = &tracks[thing];
            let (was, stands) =
                (measures(&track.pose_at(before)), measures(&track.pose_at(instant)));
            was.iter().zip(&stands).any(|(was, stands)| (was.1 - stands.1).abs() > TOLERANCE)
        };
        let sits = instants
            .iter()
            .zip(&instants[1..])
            .rfind(|&(&before, &instant)| changes("blank", before, instant))
            .map(|(_, &instant)| instant)
            .expect("The blank moves.");
        let frame = filmed(composed.output.spec().view_box, &tracks["camera--frame"].pose_at(sits));
        let (lid, hangs) = (&tracks["lid"], opens.instances["lid"].bounds.bottom());
        let raised = lid.pose_at(0.0).translate_y;
        let held = instants
            .iter()
            .zip(&instants[1..])
            .skip_while(|&(_, &instant)| instant <= sits)
            .take_while(|&(_, &instant)| instant <= sits + GRACE);
        for (&before, &instant) in held {
            for thing in ["vial", "blank", "centrifuge", "camera--frame"] {
                assert!(
                    !changes(thing, before, instant),
                    "The {thing} moves at {instant:.3} s, the blank sits at {sits:.3} s"
                );
            }
            let shows = hangs + lid.pose_at(instant).translate_y - raised - frame.y;
            assert!(
                shows < 0.0,
                "The lid shows {shows} units into the frame at {instant:.3} s, the blank sits at {sits:.3} s"
            );
        }
    }
}

/// The crate registers every drawing of its folder `assets`, and no drawing
/// that fills a key of the cast of the project.
#[test]
fn the_crate_brings_every_drawing_that_fills_no_key() {
    let mut registry = Registry::empty();
    aps_animations::register(&mut registry);
    let registered: BTreeSet<String> = registry.assets().map(|(name, _)| name.to_owned()).collect();
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let kept: BTreeSet<String> = std::fs::read_dir(folder)
        .expect("The drawings are listed.")
        .map(|entry| {
            let path = entry.expect("A drawing is listed.").path();
            let name = path.file_stem().and_then(|stem| stem.to_str());
            name.expect("A drawing has a name.").to_owned()
        })
        .collect();
    assert_eq!(registered, kept);
    for file in ["cast.toml", "samples/insect.toml", "samples/soil.toml"] {
        let fills: BTreeMap<String, Fill> = toml::from_str(&text(file)).expect("The fills parse.");
        for (key, fill) in fills {
            for drawing in core::iter::once(fill.drawing).chain(fill.views.into_values()) {
                assert!(!registered.contains(&drawing), "`{drawing}` of {file} fills `{key}`");
            }
        }
    }
}

/// Every view of an asset shows the part its main drawing does, as an asset
/// model of the database names one part for all its views, and each drawing
/// holds that part.
#[test]
fn every_view_of_an_asset_shows_the_same_part() {
    let collection = Collection::read();
    for file in ["cast.toml", "samples/insect.toml", "samples/soil.toml"] {
        let fills: BTreeMap<String, Fill> = toml::from_str(&text(file)).expect("The fills parse.");
        for (key, fill) in fills {
            let part = |drawing: &str| drawing.split_once('/').map(|(_, part)| part.to_owned());
            let shown = part(&fill.drawing);
            for drawing in core::iter::once(&fill.drawing).chain(fill.views.values()) {
                assert_eq!(part(drawing), shown, "`{drawing}` of {file} fills `{key}`");
                assert!(collection.registry.asset(drawing).is_some(), "{file} names `{drawing}`");
            }
        }
    }
}

/// The digest of the poses changes with every drawing that fills a key of the
/// scenes they are computed from, and with the drawing of every body there
/// that fills none.
#[test]
fn the_digest_of_the_poses_covers_every_drawing_of_the_lab() {
    let mut collection = Collection::read();
    for sample in Sample::ALL {
        let lab = collection.lab(sample);
        let stage = lab.stage;
        let specs = [
            scenes::vial_grind(lab),
            scenes::ethanol_dose(lab),
            scenes::wet_grind(lab),
            scenes::centrifuge_spin(lab),
        ]
        .map(|built| built.expect("The scene builds.").output.spec().clone());
        let cast = stage.cast.clone();
        let inputs = Poses::inputs(stage.registry, &cast).expect("The cast fills the lab.");
        let mut bodies = BTreeSet::new();
        for spec in &specs {
            let needs = spec.needs(stage.registry).expect("The scene states what it needs.");
            for placeholder in needs.placeholders.into_keys() {
                let other = cast.clone().fill(placeholder.key.as_str(), "check");
                assert_ne!(
                    Poses::inputs(stage.registry, &other).ok(),
                    Some(inputs),
                    "`{}` of `{}` takes no part",
                    placeholder.key,
                    spec.id
                );
            }
            let moved = spec.instances.iter().filter(|instance| instance.mechanics.is_some());
            bodies.extend(moved.filter_map(|instance| {
                match &instance.drawn {
                    Drawn::Placeholder(_) => None,
                    Drawn::Redraw(redraw) => Some(redraw.drawing.clone()),
                    Drawn::Scene(drawing) => Some(drawing.clone()),
                }
            }));
        }
        for body in bodies {
            let mut registry = Collection::read().registry;
            registry.register_asset(
                body.as_str(),
                SvgAsset::parse(&text("assets/check.svg")).expect("The drawing parses."),
            );
            assert_ne!(
                Poses::inputs(&registry, &cast).ok(),
                Some(inputs),
                "`{body}` takes no part"
            );
        }
        let material = Material { toughness: Some(1.0), ..Material::default() };
        for name in ["insect", "leaf", "soil"] {
            collection.registry.register_material(name, material);
        }
        let weaker = Poses::inputs(&collection.registry, &cast).expect("The cast fills the lab.");
        assert_ne!(weaker, inputs, "The material of {} takes no part", sample.name());
        collection = Collection::read();
    }
}

/// The digest of the poses stays the same when the drawing of the sample goes
/// by another name.
#[test]
fn the_digest_of_the_poses_ignores_the_names_of_the_drawings() {
    let mut collection = Collection::read();
    let insect = SvgAsset::parse(&text("assets/insect.svg")).expect("The drawing parses.");
    collection.registry.register_asset("beetle", insect);
    let cast = &collection.casts[Sample::Insect as usize];
    let [insect, beetle] = ["insect", "beetle"].map(|name| {
        Poses::inputs(&collection.registry, &cast.clone().fill("sample", name))
            .expect("The cast fills the lab.")
    });
    assert_eq!(insect, beetle);
}

/// The stored poses were computed from the drawings and the materials of the
/// project as they are.
#[test]
fn the_stored_poses_belong_to_the_drawings() {
    let collection = Collection::read();
    let digests: BTreeMap<String, [u8; 32]> =
        toml::from_str(&text("digests.toml")).expect("The digests parse.");
    for sample in Sample::ALL {
        let cast = &collection.casts[sample as usize];
        let inputs = Poses::inputs(&collection.registry, cast).expect("The cast fills the lab.");
        assert_eq!(
            digests.get(sample.name()),
            Some(&inputs),
            "Run `cargo xtask poses` for {}",
            sample.name()
        );
    }
}

/// A scene of the lab shows nothing of the parts of the poses after the one it
/// opens on.
#[test]
fn a_scene_shows_the_poses_up_to_the_part_it_opens_on() {
    let collection = Collection::read();
    let drawn = |scene: LabScene, stage, poses: &Poses| {
        let built = scene.compose(Lab { stage, poses }).expect("The scene builds.");
        built.output.render(&svgoat::RenderCtx::default()).into_string()
    };
    for scene in [
        LabScene::BallsDrop,
        LabScene::BeadsWash,
        LabScene::CentrifugeSpin,
        LabScene::EthanolDose,
        LabScene::ExtractStore,
        LabScene::ExtractTake,
        LabScene::ExtractWeigh,
        LabScene::FractionWeigh,
        LabScene::InsectPlace,
        LabScene::PacketReturn,
        LabScene::VialClamp,
        LabScene::VialGrind,
        LabScene::WetGrind,
    ] {
        // The insect comes in no filter.
        let filtered = matches!(scene, LabScene::FractionWeigh | LabScene::PacketReturn);
        let [shown, other] = if filtered {
            [Sample::Filter, Sample::Insect]
        } else {
            [Sample::Insect, Sample::Filter]
        };
        let lab = collection.lab(shown);
        let other = collection.lab(other).poses;
        let mut later = lab.poses.clone();
        for (part, replace) in [
            (Part::Ground, (|poses, other| poses.ground = other.ground.clone()) as Replace),
            (Part::Dosed, |poses, other| poses.dosed = other.dosed.clone()),
            (Part::Mixed, |poses, other| poses.mixed = other.mixed.clone()),
            (Part::Packed, |poses, other| poses.packed = other.packed.clone()),
        ] {
            if part > scene.opens_on() {
                replace(&mut later, other);
            }
        }
        let [all, some] = [lab.poses, &later].map(|poses| drawn(scene, lab.stage, poses));
        assert!(all == some, "{scene:?} shows a later part");
    }
}

/// Puts a part of the second poses in the place of that of the first.
type Replace = fn(&mut Poses, &Poses);

/// The theme of the crate is the one of the project.
#[test]
fn the_crate_has_the_theme_of_the_project() {
    assert_eq!(aps_animations::theme(), &Collection::read().theme);
}

/// The views of an asset model, as the database would state them.
struct Rows(Vec<(String, DrawingId, String, Option<String>)>);

impl Rows {
    /// Returns the views of the model that `fill` draws. `numbers` holds the
    /// number each drawing has in the database.
    fn of(fill: &Fill, numbers: &mut BTreeMap<String, u128>) -> Self {
        let front = core::iter::once(("front", &fill.drawing));
        let others = fill.views.iter().map(|(view, drawing)| (view.as_str(), drawing));
        let rows = front.chain(others).map(|(view, drawing)| {
            let (whole, part) = drawing
                .split_once('/')
                .map_or((drawing.as_str(), None), |(whole, part)| (whole, Some(part.to_owned())));
            let next = numbers.values().max().map_or(1, |last| last + 1);
            let id = *numbers.entry(whole.to_owned()).or_insert(next);
            let svg = text(&format!("assets/{whole}.svg"));
            (view.to_owned(), DrawingId { namespace: 7, id }, svg, part)
        });
        Self(rows.collect())
    }

    /// Returns the rows as [`models::cast`] takes them.
    fn views(&self) -> Vec<ModelView<'_>> {
        let views = self.0.iter().map(|(view, drawing, svg, part)| {
            ModelView { view, drawing: *drawing, svg, part: part.as_deref() }
        });
        views.collect()
    }
}

/// Returns a registry with the animations, the materials of the project and
/// the drawings of the crate alone.
fn without_models() -> Registry {
    let mut registry = Registry::standard();
    aps_animations::register(&mut registry);
    let materials: BTreeMap<String, Material> =
        toml::from_str(&text("materials.toml")).expect("The materials parse.");
    for (name, material) in materials {
        registry.register_material(name, material);
    }
    registry
}

/// The rows of the database that state the drawings of the project give the
/// digest and the scenes that its files give.
#[test]
fn rows_of_the_database_play_as_the_files_of_the_project() {
    let collection = Collection::read();
    for sample in Sample::ALL {
        let mut fills: BTreeMap<String, Fill> =
            toml::from_str(&text("cast.toml")).expect("The fills parse.");
        if sample != Sample::Filter {
            fills.retain(|key, _| key != "sample" && key != "wrap");
            let own = text(&format!("samples/{}.toml", sample.name()));
            fills.extend(toml::from_str::<BTreeMap<_, _>>(&own).expect("The fills parse."));
        }
        let mut numbers = BTreeMap::new();
        let rows: Vec<(String, Rows)> =
            fills.iter().map(|(key, fill)| (key.clone(), Rows::of(fill, &mut numbers))).collect();
        let views: Vec<(&str, Vec<ModelView<'_>>)> =
            rows.iter().map(|(key, rows)| (key.as_str(), rows.views())).collect();
        let mut registry = without_models();
        let cast =
            models::cast(&mut registry, views.iter().map(|(key, views)| (*key, views.as_slice())))
                .expect("The rows draw every model.");
        let filed = collection.lab(sample);
        assert_eq!(
            Poses::inputs(&registry, &cast).expect("The rows fill the lab."),
            Poses::inputs(filed.stage.registry, filed.stage.cast).expect("The cast fills the lab."),
            "{} has another digest",
            sample.name()
        );
        let stage = Stage { registry: &registry, theme: &collection.theme, cast: &cast };
        let stored = Lab { stage, ..filed };
        for (ours, theirs) in [
            (scenes::balls_drop(filed), scenes::balls_drop(stored)),
            (scenes::packet_weigh(filed.stage), scenes::packet_weigh(stage)),
        ] {
            let ours = ours.expect("The scene builds.");
            let theirs = theirs.expect("The scene builds from rows.");
            let how = departure(&ours, &theirs);
            assert!(how.is_none(), "`{}` of {} {how:?}", ours.output.spec().id, sample.name());
        }
    }
}

/// A model of several keys is drawn in each, a model without views leaves its
/// key open, and a drawing in the place of an older one is the one shown.
#[test]
fn a_model_fills_the_keys_it_stands_beside() {
    let (insect, soil) = (text("assets/insect.svg"), text("assets/soil.svg"));
    let drawing = DrawingId { namespace: 1, id: 2 };
    let shown = |svg| [ModelView { view: "front", drawing, svg, part: None }];
    let mut registry = without_models();
    let (old, new) = (shown(&insect), shown(&soil));
    let cast = models::cast(&mut registry, [("sample", &old[..]), ("wrap", &old), ("vial", &[])])
        .expect("The rows draw every model.");
    let fill = cast.get("sample").expect("The sample is filled.");
    assert_eq!(cast.get("wrap"), Some(fill));
    assert_eq!(cast.get("vial"), None);
    models::cast(&mut registry, [("sample", &new[..])]).expect("The rows draw every model.");
    let wanted = SvgAsset::parse(&soil).expect("The drawing parses.").info().view_box;
    let held = registry.asset(&fill.drawing).expect("The drawing is registered.");
    assert_eq!(held.info().view_box, wanted);
}

/// A model whose views cannot be shown is refused by the key it fills, the
/// view and what is wrong with it.
#[test]
fn a_model_that_cannot_be_drawn_is_refused() {
    let plant = text("assets/plant.svg");
    let view = ModelView {
        view: "front",
        drawing: DrawingId { namespace: 1, id: 1 },
        svg: &plant,
        part: None,
    };
    let refused = |view: ModelView<'_>| {
        models::cast(&mut without_models(), [("sample", &[view][..])])
            .expect_err("The model cannot be drawn.")
    };
    assert_eq!(
        refused(ModelView { part: Some("wing"), ..view }),
        ModelError::NoPart { key: "sample".into(), view: "front".into(), part: "wing".into() }
    );
    assert_eq!(
        refused(ModelView { view: "above", ..view }),
        ModelError::NoFront("sample".to_owned())
    );
    let broken = refused(ModelView { svg: "<svg", ..view });
    assert!(
        matches!(&broken, ModelError::Drawing { key, view, .. } if key == "sample" && view == "front"),
        "{broken}"
    );
}

/// Returns the scenes that show the steel balls, each with its name.
fn ball_scenes(
    collection: &Collection,
    sample: Sample,
) -> [(&'static str, Result<Built<StandardScene>, BuildError>); 9] {
    [
        ("balls-drop", scenes::balls_drop(collection.lab(sample))),
        ("vial-clamp", scenes::vial_clamp(collection.lab(sample))),
        ("vial-grind", scenes::vial_grind(collection.lab(sample))),
        ("ethanol-dose", scenes::ethanol_dose(collection.lab(sample))),
        ("wet-grind", scenes::wet_grind(collection.lab(sample))),
        ("centrifuge-spin", scenes::centrifuge_spin(collection.lab(sample))),
        ("extract-take", scenes::extract_take(collection.lab(sample))),
        ("beads-wash", scenes::beads_wash(collection.lab(sample))),
        ("beads-sonicate", scenes::beads_sonicate(collection.stage(Sample::Filter))),
    ]
}

/// Every steel ball draws its lines in proportion to the size it is shown
/// at, as the vial that holds it does, in each scene that shows the balls.
#[test]
fn steel_balls_draw_their_lines_in_proportion() {
    let collection = Collection::read();
    for (scene, built) in
        Sample::ALL.into_iter().flat_map(|sample| ball_scenes(&collection, sample))
    {
        let built = built.expect("The scene builds.");
        let tracks = &built.output.timeline().tracks;
        for ball in ["ball-0", "ball-1", "ball-2"] {
            assert_eq!(tracks[ball].strokes, Strokes::Sized, "The lines of {ball} in {scene}");
        }
    }
}

/// The glint of every steel ball faces the daylight, which comes from the
/// upper left, where each scene that shows the balls opens and where it
/// ends, however far the ball has rolled. A ball that is let go shows as the
/// copy held before it until then, each with its glint.
#[test]
fn steel_balls_shine_towards_the_daylight() {
    /// Direction from a ball towards the daylight.
    const DAYLIGHT: [f64; 2] = [-3.0, -4.0];
    /// Degrees the glint of a ball may stand off the daylight.
    const OFF: f64 = 15.0;
    let collection = Collection::read();
    for (scene, built) in
        Sample::ALL.into_iter().flat_map(|sample| ball_scenes(&collection, sample))
    {
        let built = built.expect("The scene builds.");
        let tracks = &built.output.timeline().tracks;
        let length = built.output.spec().duration.as_secs_f64();
        let instants = [(built.output.entry_state(), 0.0), (built.output.exit_state(), length)];
        for (state, instant) in instants {
            for ball in ["ball-0", "ball-1", "ball-2"] {
                let copy = |name: &str| {
                    name.strip_prefix(ball)
                        .and_then(|rest| rest.strip_prefix("--held"))
                        .is_some_and(|number| {
                            !number.is_empty() && number.bytes().all(|digit| digit.is_ascii_digit())
                        })
                };
                let (shown, _) = tracks
                    .iter()
                    .filter(|(name, _)| name.as_str() == ball || copy(name))
                    .find(|(_, track)| !hidden(&track.pose_at(instant)))
                    .unwrap_or_else(|| panic!("{ball} of {scene} shows at {instant} s"));
                let glint = tracks
                    .get(&format!("{shown}--shine--daylight--0"))
                    .unwrap_or_else(|| panic!("{shown} of {scene} carries no glint of daylight"));
                let corners = glint.outline_at(instant).expect("The glint has an outline.");
                let (across, down) = corners.iter().fold((0.0, 0.0), |(across, down), corner| {
                    (across + corner.x, down + corner.y)
                });
                let faces = down.atan2(across).to_degrees() + state.instances[ball].rotate;
                let wanted = DAYLIGHT[1].atan2(DAYLIGHT[0]).to_degrees();
                let off = (faces - wanted + 180.0).rem_euclid(360.0) - 180.0;
                assert!(
                    off.abs() <= OFF,
                    "The glint of {ball} stands {off:.1} degrees off the daylight at {instant} s of {scene}"
                );
            }
        }
    }
}

/// Returns the holder of the fixtures, one sample at its first place.
fn first_vial() -> Holder {
    Holder::default().with(Seat::FIRST, Content::Sample)
}

/// The starts of the names of the tracks the fixtures lack, the vial of every
/// place of the sampler, its bar and the solvent bottles on the
/// chromatograph.
const SAMPLER: [&str; 3] = ["chromatograph--part-vial-", "chromatograph--part-bar", "bottle-"];

/// The chromatograph, which the drawing with places frames with the line
/// that feeds it, and the parts of it that this drawing sets otherwise.
const SET: [&str; 4] = [
    "chromatograph",
    "chromatograph--part-holder",
    "chromatograph--part-arm",
    "chromatograph--part-needle",
];

/// The scene reads the chromatograph with places, whose code plate stands 14
/// units lower, and its scanner with it.
#[test]
fn system_scan_plays_as_its_fixture() {
    departs_from_its_fixture(
        "system-scan",
        |collection| scenes::system_scan(collection.stage(Sample::Filter), Solvents::STOCKED),
        Departures {
            added: &SAMPLER,
            placed: &[SET[0], SET[1], "beam", "bracket-0", "bracket-1", "bracket-2", "bracket-3"],
            ..Departures::default()
        },
    );
}

/// The scene hides the vial seen from above by its opacity while the vial
/// shows from its side, and thins it to a line on the way, where the fixture
/// keeps it in sight at a thousandth of its height. The camera of the scene
/// goes level to the vial seen from its side, which keeps its size before it
/// shows. The camera of the fixture rests 65.934 units higher, on the middle
/// of the cap of that vial, which is a thousandth of its height as the camera
/// comes, until it has gone on to the holder at 4.35 s.
/// The 80 vials that stay in the box of the scene stand outside the frame
/// as the box does, and each raises the warning the box raises.
#[test]
fn vial_place_plays_as_its_fixture() {
    let boxed = (0..9)
        .flat_map(|row| (0..9).filter_map(move |column| Cell::new(column, row)))
        .filter(|&cell| cell != Cell::FIRST)
        .fold(VialBox::default(), |boxed, cell| boxed.with(cell, Content::Sample));
    departs_from_its_fixture(
        "vial-place",
        |collection| {
            scenes::vial_place(
                collection.stage(Sample::Filter),
                &boxed,
                &Holder::default(),
                Carried { from: Cell::FIRST, to: Seat::FIRST, content: Content::Sample },
            )
        },
        Departures {
            differences: &[
                ("cap", "size down", 1.45, 3.6),
                ("cap", "opacity", 1.6, 3.45),
                ("camera--frame", "offset down", 0.7, 4.35),
            ],
            added: &["boxed-"],
            warned: &[("OutOfBounds", 80)],
            ..Departures::default()
        },
    );
}

/// The camera of `vial-place` goes across from the box to the vial seen from
/// its side and on to the holder, and stays level, which shows that vial
/// whole.
#[test]
fn vial_place_keeps_its_camera_level() {
    let collection = Collection::read();
    let composed = scenes::vial_place(
        collection.stage(Sample::Filter),
        &VialBox::default(),
        &first_vial(),
        Carried {
            from: Cell::new(4, 3).expect("The box has the cell."),
            to: Seat::new(4, 2).expect("The holder has the place."),
            content: Content::Blank,
        },
    )
    .expect("The scene builds.");
    let frames = composed.output.spec().duration.as_millis() * u128::from(RATE) / 1000;
    let frames = u32::try_from(frames).expect("The scene is short.");
    let camera = &composed.output.timeline().tracks["camera--frame"];
    for frame in 0..=frames {
        let instant = f64::from(frame) / f64::from(RATE);
        let down = camera.pose_at(instant).translate_y;
        assert!(down.abs() < TOLERANCE, "The camera is {down} units down at {instant:.3} s");
    }
}

/// The vial of `vial-place` leaves from where a vial of its cell stands in
/// the box and ends where a vial of its place stands in the holder.
#[test]
fn vial_place_takes_a_vial_from_its_cell_to_its_place() {
    let collection = Collection::read();
    let cell = Cell::new(4, 3).expect("The box has the cell.");
    let seat = Seat::new(4, 2).expect("The holder has the place.");
    let carried = scenes::vial_place(
        collection.stage(Sample::Filter),
        &VialBox::default(),
        &first_vial(),
        Carried { from: cell, to: seat, content: Content::Sample },
    )
    .expect("The scene builds.");
    let standing = scenes::vial_place(
        collection.stage(Sample::Filter),
        &VialBox::default().with(cell, Content::Sample),
        &Holder::default().with(seat, Content::Sample),
        Carried { from: Cell::FIRST, to: Seat::FIRST, content: Content::Sample },
    )
    .expect("The scene builds.");
    let stands = |scene: &Built<StandardScene>, vial: &str| numbers(&stated(scene, vial).at);
    let left = stands(&carried, "cap");
    let landed = carried.output.timeline().tracks["cap"].pose_at(6.0);
    for (got, wanted) in [
        (left, stands(&standing, "boxed-d5")),
        (
            [left[0] + landed.translate_x, left[1] + landed.translate_y],
            stands(&standing, "held-c5"),
        ),
    ] {
        assert!(
            (got[0] - wanted[0]).abs() < TOLERANCE && (got[1] - wanted[1]).abs() < TOLERANCE,
            "The vial is at {got:?}, and a vial stands at {wanted:?}"
        );
    }
}

#[test]
fn holder_dock_plays_as_its_fixture() {
    departs_from_its_fixture(
        "holder-dock",
        |collection| {
            scenes::holder_dock(collection.stage(Sample::Filter), &first_vial(), Solvents::STOCKED)
        },
        Departures { added: &SAMPLER, placed: &SET, ..Departures::default() },
    );
}

/// The sampler shows the vial of every place the record fills and none in a
/// place it leaves empty.
#[test]
fn holder_dock_shows_the_vials_of_the_record() {
    let collection = Collection::read();
    let held =
        first_vial().with(Seat::new(4, 2).expect("The holder has the place."), Content::Blank);
    let composed = scenes::holder_dock(collection.stage(Sample::Filter), &held, Solvents::STOCKED)
        .expect("The scene builds.");
    let tracks = &composed.output.timeline().tracks;
    for (vial, shows) in [("a1", true), ("c5", true), ("a2", false), ("d4", false), ("f9", false)] {
        let opacity = tracks
            .get(&format!("chromatograph--part-vial-{vial}"))
            .map_or(1.0, |track| track.pose_at(2.0).opacity);
        assert!((opacity > 0.5) == shows, "The vial at {vial} has the opacity {opacity}");
    }
}

/// The solvent of every bottle on the chromatograph of `holder-dock` lies
/// level until the door slams, climbs a wall by over a unit as the
/// chromatograph gives, and lies level again when the scene ends.
#[test]
fn holder_dock_slam_moves_the_solvents() {
    let collection = Collection::read();
    let composed =
        scenes::holder_dock(collection.stage(Sample::Filter), &first_vial(), Solvents::STOCKED)
            .expect("The scene builds.");
    let tracks = &composed.output.timeline().tracks;
    for number in 1..=4 {
        let surface = &tracks[&format!("bottle-{number}--surface-liquid")];
        let top = |instant: f64| {
            surface
                .outline_at(instant)
                .expect("The solvent has an outline.")
                .iter()
                .map(|corner| corner.y)
                .fold(f64::INFINITY, f64::min)
        };
        let level = top(0.0);
        assert!(
            (top(2.2) - level).abs() < TOLERANCE,
            "The solvent of bottle {number} moves before the door slams"
        );
        let climbed = (0..=RATE)
            .map(|frame| level - top(2.25 + f64::from(frame) / f64::from(RATE)))
            .fold(0.0, f64::max);
        assert!(climbed > 1.0, "The solvent of bottle {number} climbs {climbed} units");
        assert!(
            (top(4.0) - level).abs() < 0.1,
            "The solvent of bottle {number} still moves when the scene ends"
        );
    }
}

/// Asserts that `sequence-start` in `polarity` plays as its fixture but for
/// its sampler, its spectrum and its end. The needle of the scene slides 9
/// units out of its shaft and back between 0.5 s and 1.2 s, where the needle
/// of the fixture stretches, and the camera of the scene opens close on the
/// sampler and draws back to the whole system, which the fixture shows
/// throughout. The scene gathers peaks where the fixture shows a survey
/// spectrum, a precursor and a fragment spectrum, sends its baseline to the
/// cloud from 5.7 s, and confirms beside the cloud once the spectrum is in
/// it, where the fixture confirms at 4.9 s.
fn sequence_start_plays_as_its_fixture(name: &str, polarity: Polarity) {
    departs_from_its_fixture(
        name,
        |collection| {
            scenes::sequence_start(
                collection.stage(Sample::Filter),
                polarity,
                &first_vial(),
                Solvents::STOCKED,
                Seat::FIRST,
            )
        },
        Departures {
            differences: &[
                ("chromatograph--part-needle", "size down", 0.5, 1.2),
                ("chromatograph--part-needle", "offset down", 0.5, 1.2),
                ("camera--frame", "offset across", 0.0, 1.6),
                ("camera--frame", "offset down", 0.0, 1.6),
                ("camera--frame", "size across", 0.0, 1.6),
                ("camera--frame", "size down", 0.0, 1.6),
                ("baseline", "offset across", 5.7, 6.0),
                ("baseline", "offset down", 5.7, 6.0),
                ("baseline", "size across", 5.7, 6.0),
                ("baseline", "size down", 5.7, 6.0),
                ("check", "size across", 4.9, 6.0),
                ("check", "size down", 4.9, 6.0),
                ("check", "opacity", 4.9, 6.0),
            ],
            added: &[SAMPLER[0], SAMPLER[1], SAMPLER[2], "frame", "peaks", "cloud"],
            left: &["survey", "precursor", "fragments"],
            placed: &[SET[0], SET[1], SET[2], SET[3], "check"],
            ..Departures::default()
        },
    );
}

#[test]
fn sequence_start_positive_plays_as_its_fixture() {
    sequence_start_plays_as_its_fixture("sequence-start-positive", Polarity::Positive);
}

#[test]
fn sequence_start_negative_plays_as_its_fixture() {
    sequence_start_plays_as_its_fixture("sequence-start-negative", Polarity::Negative);
}

/// Returns the instants of `composed` that the tests compare, from its start
/// to its end.
fn instants(composed: &Built<StandardScene>) -> Vec<f64> {
    let frames = composed.output.spec().duration.as_millis() * u128::from(RATE) / 1000;
    let frames = u32::try_from(frames).expect("The scene is short.");
    (0..=frames).map(|frame| f64::from(frame) / f64::from(RATE)).collect()
}

/// Every ion of `sequence-start` that goes into the detector leaves one more
/// peak standing on the baseline, and no peak stands before its ion is in.
/// Once every peak stands the cloud shows, the spectrum goes into it, and the
/// check shows only when the spectrum is gone.
#[test]
fn sequence_start_gathers_a_peak_for_each_ion() {
    let collection = Collection::read();
    let composed = scenes::sequence_start(
        collection.stage(Sample::Filter),
        Polarity::Positive,
        &first_vial(),
        Solvents::STOCKED,
        Seat::FIRST,
    )
    .expect("The scene builds.");
    let tracks = &composed.output.timeline().tracks;
    let instants = instants(&composed);
    let named = |start: &'static str| {
        tracks.iter().filter(move |(name, _)| name.starts_with(start)).map(|(_, track)| track)
    };
    let standing: Vec<usize> = instants
        .iter()
        .map(|&instant| {
            named("peaks--part-peak-").filter(|peak| peak.pose_at(instant).scale_y > 0.5).count()
        })
        .collect();
    let mut landed = vec![0_usize; instants.len()];
    for ion in named("ion-") {
        let mut landings = 0;
        for (frame, pair) in instants.windows(2).enumerate() {
            if !hidden(&ion.pose_at(pair[0])) && hidden(&ion.pose_at(pair[1])) {
                landings += 1;
            }
            landed[frame + 1] += landings;
        }
    }
    let (slack, risen, last) = (3, 24, instants.len() - 1);
    for (frame, ((&stand, &inside), instant)) in
        standing.iter().zip(&landed).zip(&instants).enumerate()
    {
        let soon = landed[(frame + slack).min(last)];
        assert!(stand <= soon, "{stand} peaks stand at {instant:.3} s, when {soon} ions are in");
        let later = standing[(frame + risen).min(last)];
        assert!(
            inside <= later,
            "{inside} ions are in at {instant:.3} s, and {later} peaks stand 0.4 s later"
        );
    }
    let peaks = named("peaks--part-peak-").count();
    assert!(peaks > 1 && standing.last() == Some(&peaks) && landed.last() == Some(&peaks));
    let first = |happens: &dyn Fn(usize) -> bool| {
        (0..instants.len()).find(|&frame| happens(frame)).expect("It happens in the scene.")
    };
    let shows = |name: &str, frame: usize| !hidden(&tracks[name].pose_at(instants[frame]));
    let gathered = first(&|frame| standing[frame] == peaks);
    let clouded = first(&|frame| shows("cloud", frame));
    let taken =
        first(&|frame| frame > clouded && !shows("peaks", frame) && !shows("baseline", frame));
    let confirmed = first(&|frame| shows("check", frame));
    assert!(
        gathered <= clouded && clouded < taken && taken <= confirmed,
        "The peaks all stand at frame {gathered}, the cloud shows at {clouded}, the spectrum \
         is gone at {taken} and the check shows at {confirmed}"
    );
}

/// The peaks of `sequence-start` rise scattered over the baseline, none
/// beside the one that rose before it.
#[test]
fn sequence_start_scatters_its_peaks() {
    let collection = Collection::read();
    let composed = scenes::sequence_start(
        collection.stage(Sample::Filter),
        Polarity::Positive,
        &first_vial(),
        Solvents::STOCKED,
        Seat::FIRST,
    )
    .expect("The scene builds.");
    let instants = instants(&composed);
    let mut risen: Vec<(f64, u32)> = composed
        .output
        .timeline()
        .tracks
        .iter()
        .filter_map(|(name, peak)| {
            let place = name.strip_prefix("peaks--part-peak-")?.parse().ok()?;
            let rises = instants.iter().find(|&&instant| peak.pose_at(instant).scale_y > 0.5)?;
            Some((*rises, place))
        })
        .collect();
    risen.sort_by(|one, other| one.0.total_cmp(&other.0));
    assert!(risen.len() > 2, "{} peaks rise", risen.len());
    for pair in risen.windows(2) {
        assert!(
            pair[0].1.abs_diff(pair[1].1) > 1,
            "The peak {} rises right after the peak {} beside it",
            pair[1].1,
            pair[0].1
        );
    }
}

/// The solvent of every bottle of `sequence-start` stands as given until the
/// needle has left the vial and lower when the scene ends, which is where the
/// sequence given the solvents after a sequence opens. A bottle with less
/// than a sequence draws ends empty, and an empty one stays so.
#[test]
fn sequence_start_draws_the_solvents() {
    let collection = Collection::read();
    let shares = [0.5, 1.0, 0.0, 0.01];
    let solvents = Solvents::new(shares).expect("The shares are of a bottle.");
    let levels = |composed: &Built<StandardScene>, instant: f64| {
        [1, 2, 3, 4].map(|number| {
            composed.output.timeline().tracks[&format!("bottle-{number}--part-liquid")]
                .pose_at(instant)
                .scale_y
        })
    };
    let sequence = |polarity: Polarity, solvents: Solvents| {
        scenes::sequence_start(
            collection.stage(Sample::Filter),
            polarity,
            &first_vial(),
            solvents,
            Seat::FIRST,
        )
        .expect("The scene builds.")
    };
    let running = sequence(Polarity::Positive, solvents);
    let following = sequence(Polarity::Negative, solvents.after_sequence());
    let end = running.output.spec().duration.as_secs_f64();
    let (opening, waiting, left) =
        (levels(&running, 0.0), levels(&running, 1.2), levels(&running, end));
    let carried = levels(&following, 0.0);
    for bottle in 0..4 {
        assert!(
            (opening[bottle] - shares[bottle]).abs() < TOLERANCE
                && (waiting[bottle] - shares[bottle]).abs() < TOLERANCE,
            "Bottle {bottle} stands at {} then {} before the sequence runs, given {}",
            opening[bottle],
            waiting[bottle],
            shares[bottle]
        );
        assert!(
            (left[bottle] - carried[bottle]).abs() < TOLERANCE,
            "Bottle {bottle} ends at {} and the sequence that follows opens at {}",
            left[bottle],
            carried[bottle]
        );
    }
    assert!(left[0] < shares[0] - 0.05 && left[1] < shares[1] - 0.05, "The levels end at {left:?}");
    assert!(left[2].abs() < TOLERANCE && left[3].abs() < TOLERANCE, "The levels end at {left:?}");
}

/// Solvents are shares of a full bottle, so no bottle holds less than nothing
/// or more than itself.
#[test]
fn solvents_are_shares_of_a_bottle() {
    assert!(Solvents::new([0.0, 1.0, 0.5, 0.5]).is_some());
    for share in [-0.1, 1.1, f64::NAN] {
        assert!(Solvents::new([0.5, share, 0.5, 0.5]).is_none(), "A bottle holds {share}");
    }
}

/// The arm of `sequence-start` stands over the vial it injects while its
/// needle is in it, and is back at its rest once the camera has drawn back.
#[test]
fn sequence_start_reaches_the_vial_it_injects() {
    let collection = Collection::read();
    let injected = Seat::new(4, 2).expect("The holder has the place.");
    let held = first_vial().with(injected, Content::Sample);
    let composed = scenes::sequence_start(
        collection.stage(Sample::Filter),
        Polarity::Positive,
        &held,
        Solvents::STOCKED,
        injected,
    )
    .expect("The scene builds.");
    let tracks = &composed.output.timeline().tracks;
    let offsets = |instant: f64| {
        [
            tracks["chromatograph--part-arm"].pose_at(instant).translate_x,
            tracks["chromatograph--part-bar"].pose_at(instant).translate_y,
            tracks["chromatograph--part-needle"].pose_at(instant).translate_y,
        ]
    };
    for (instant, wanted) in [(0.85, [24.0, 10.4, 9.0]), (2.0, [0.0, 0.0, 0.0])] {
        for (got, wanted) in offsets(instant).into_iter().zip(wanted) {
            assert!(
                (got - wanted).abs() < TOLERANCE,
                "A part of the arm is {got} units off at {instant} s, and {wanted} is where it stands"
            );
        }
    }
}

/// Returns the curve an entry of `playlists.toml`, or a fade of one, states,
/// which is the smooth one when it states none.
fn curve(stated: &toml::Table) -> Easing {
    stated.get("easing").map_or(Easing::SMOOTH, |easing| {
        parse_easing(easing.as_str().expect("A curve is a text.")).expect("The curve is known.")
    })
}

/// Returns the time the number `key` of a table of `playlists.toml` states
/// in seconds.
fn seconds(stated: &toml::Table, key: &str) -> Duration {
    Duration::from_secs_f64(stated[key].as_float().expect("Seconds are a number."))
}

/// Returns the instances a fade of `playlists.toml` names.
fn faded(stated: &toml::Table) -> Vec<String> {
    let instances = stated["instances"].as_array().expect("The instances are listed.");
    instances.iter().map(|name| name.as_str().expect("An instance is named.").to_owned()).collect()
}

/// Returns the join an entry of a playlist of `playlists.toml` states, as
/// `svgoat` reads an entry that moves the camera through a stated framing.
fn stated_join(entry: &toml::Table) -> Join {
    let framing = |key: &str| {
        entry.get(key).map(|framing| {
            let number = |name: &str| framing[name].as_float().expect("A framing holds numbers.");
            CameraState { x: number("x"), y: number("y"), zoom: number("zoom") }
        })
    };
    let table = |value: &toml::Value| value.as_table().expect("A fade is a table.").clone();
    let span = |fade: &toml::Table| {
        MoveFade { start: seconds(fade, "start"), end: seconds(fade, "end"), easing: curve(fade) }
    };
    let fade_out = entry.get("fade-out").map(table).map(|fade| {
        FadeOut {
            instances: faded(&fade),
            fade: Fade { duration: seconds(&fade, "seconds"), easing: curve(&fade) },
        }
    });
    let dissolve = entry.get("dissolve").map(table).map_or_else(Dissolve::default, |dissolve| {
        let leaving = dissolve.get("fade-out").and_then(toml::Value::as_array);
        Dissolve {
            fade_in: dissolve.get("fade-in").map(table).map(|fade| span(&fade)),
            fade_out: leaving
                .into_iter()
                .flatten()
                .map(table)
                .map(|fade| MoveFadeOut { instances: faded(&fade), fade: span(&fade) })
                .collect(),
        }
    });
    Join::Reframe(Box::new(Reframe {
        to: framing("to"),
        from: framing("from"),
        camera: CameraMove { duration: seconds(entry, "camera"), easing: curve(entry) },
        fade_out,
        dissolve,
    }))
}

/// The playlist of the lab opens with the scenes of `freezer-to-balance` of
/// `playlists.toml` in their order, and enters each through the join its
/// entry states there.
#[test]
fn lab_playlist_enters_its_first_scenes_as_the_playlist_file_states() {
    let collection = Collection::read();
    let played = playlists::freezer_to_balance(collection.lab(Sample::Filter), Displays::default())
        .expect("The playlist builds.");
    let file =
        std::fs::read_to_string(folder().join("playlists.toml")).expect("The playlists are read.");
    let file: toml::Table = toml::from_str(&file).expect("The playlists parse.");
    let stated = file["playlist"]
        .as_array()
        .expect("The playlists are listed.")
        .iter()
        .find(|playlist| playlist["id"].as_str() == Some("freezer-to-balance"))
        .expect("The playlist is stated.");
    let entries = stated["scenes"].as_array().expect("The scenes are listed.");
    let (scenes, joins) = (played.output.scenes(), played.output.joins());
    assert_eq!(Some(scenes[0].id()), entries[0].as_str());
    assert!(entries.len() > 1 && scenes.len() >= entries.len());
    for (index, entry) in entries.iter().enumerate().skip(1) {
        let entry = entry.as_table().expect("A later scene states its entry.");
        let name = entry["scene"].as_str().expect("The scene is named.");
        assert_eq!(scenes[index].id(), name);
        assert_eq!(joins[index - 1], stated_join(entry), "The playlist enters `{name}` otherwise");
    }
}

/// The playlist of the lab runs through the scenes of the procedure, eighteen
/// for a sample a fraction is weighed of and seventeen for an insect, which
/// goes into the vial whole. It states every join, so `svgoat` bridges none
/// with a fade of its own, and a join that leaves a scene with a check fades
/// that check before the next scene shows.
#[test]
fn lab_playlist_states_every_join_and_fades_every_check() {
    let collection = Collection::read();
    for (sample, count) in [(Sample::Filter, 18), (Sample::Insect, 17), (Sample::Soil, 18)] {
        let compose = match sample {
            Sample::Filter | Sample::Soil => playlists::freezer_to_balance,
            Sample::Insect => playlists::whole_freezer_to_balance,
        };
        let played =
            compose(collection.lab(sample), Displays::default()).expect("The playlist builds.");
        let unjoined = played
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == DiagnosticCode::StateMismatch)
            .count();
        assert_eq!(unjoined, 0, "`svgoat` bridges {unjoined} joins with a fade of its own");
        let (scenes, joins) = (played.output.scenes(), played.output.joins());
        assert_eq!(scenes.len(), count);
        for (join, pair) in joins.iter().zip(scenes.windows(2)) {
            let (leaves, enters) = (pair[0].id(), pair[1].id());
            let fades = join
                .reframe()
                .and_then(|reframe| reframe.fade_out.as_ref())
                .is_some_and(|fade| fade.instances.iter().any(|instance| instance == "check"));
            assert!(
                fades || !pair[0].exit_state().instances.contains_key("check"),
                "The check of `{leaves}` still shows when `{enters}` is entered"
            );
        }
    }
}

/// Returns what the reading `holder` of `spec` shows, its signs left to right.
fn shown_reading(spec: &SceneSpec, holder: &str) -> String {
    let mut signs: Vec<(f64, char)> = spec
        .instances
        .iter()
        .filter(|instance| instance.attach.as_ref().is_some_and(|attach| attach.to == holder))
        .map(|instance| {
            let sign =
                match drawing_of(instance).strip_prefix("sign-").expect("A reading holds signs.") {
                    "minus" => '−',
                    "degree" => '°',
                    other => other.chars().next().expect("A sign is named."),
                };
            (numbers(&instance.at)[0], sign)
        })
        .collect();
    signs.sort_by(|left, right| left.0.total_cmp(&right.0));
    signs.into_iter().map(|(_, sign)| sign).collect()
}

/// The freeze dryer reads the cold it is given and counts up through a
/// quarter of the hours it is given at a time.
#[test]
fn tube_dry_counts_up_to_the_hours_it_is_given() {
    let collection = Collection::read();
    let displays =
        Displays { dryer_cold: Celsius::new(-55), drying: Hours::new(72), ..Displays::default() };
    let composed =
        scenes::tube_dry(collection.stage(Sample::Filter), displays).expect("The scene builds.");
    let spec = composed.output.spec();
    assert_eq!(shown_reading(spec, "cold"), "−55°");
    let counted: Vec<String> =
        (0..5).map(|index| shown_reading(spec, &format!("time-{index}"))).collect();
    assert_eq!(counted, ["0h", "18h", "36h", "54h", "72h"]);
    let dried =
        scenes::tube_dried(collection.stage(Sample::Filter), displays).expect("The scene builds.");
    assert_eq!(shown_reading(dried.output.spec(), "time"), "72h");
}

/// The freezer of the samples and the deep freezer of the extracts each read
/// the temperature they are given, in every scene that shows them.
#[test]
fn the_freezers_read_the_temperatures_they_are_given() {
    let collection = Collection::read();
    let displays = Displays {
        freezer: Celsius::new(-20),
        deep_freezer: Celsius::new(-45),
        ..Displays::default()
    };
    for (compose, reads) in [
        (scenes::box_retrieve as Shown, "−20°"),
        (scenes::box_freeze, "−20°"),
        (scenes::vial_box_retrieve, "−45°"),
        (scenes::vial_box_freeze, "−45°"),
    ] {
        let composed =
            compose(collection.stage(Sample::Filter), displays).expect("The scene builds.");
        let spec = composed.output.spec();
        assert_eq!(shown_reading(spec, "reading"), reads, "`{}` reads otherwise", spec.id);
    }
}

/// A scene with a display, composed from the values it shows.
type Shown = fn(Stage<'_>, Displays) -> Result<Built<StandardScene>, BuildError>;

/// Returns the drawing of its own that a scene shows as `instance`.
fn drawing_of(instance: &InstanceSpec) -> &str {
    match &instance.drawn {
        Drawn::Scene(drawing) => drawing,
        drawn => panic!("{} is drawn by {drawn:?}", instance.id),
    }
}

/// Returns `compose` with the readings the approved scenes show.
fn approved(compose: Shown) -> impl Fn(&Collection) -> Result<Built<StandardScene>, BuildError> {
    move |collection| compose(collection.stage(Sample::Filter), Displays::default())
}

/// A scene that shows the sample.
type Sampled = fn(Stage<'_>) -> Result<Built<StandardScene>, BuildError>;

/// Returns `compose` with the sample in its filter, which the approved scenes
/// show.
fn wrapped(compose: Sampled) -> impl Fn(&Collection) -> Result<Built<StandardScene>, BuildError> {
    move |collection| compose(collection.stage(Sample::Filter))
}

/// A scene that shows the sample and a display.
type SampledAndShown = fn(Stage<'_>, Displays) -> Result<Built<StandardScene>, BuildError>;

/// Returns `compose` with the sample in its filter and the readings the
/// approved scenes show.
fn wrapped_and_shown(
    compose: SampledAndShown,
) -> impl Fn(&Collection) -> Result<Built<StandardScene>, BuildError> {
    move |collection| compose(collection.stage(Sample::Filter), Displays::default())
}

/// `insect-catch` ends with the insect in the capped tube, whole and lying
/// where a sample rests in a tube, which the scenes after it place.
#[test]
fn insect_catch_ends_with_the_insect_where_the_capped_tube_shows_it() {
    /// Units and degrees the insect may lie off its place by.
    const OFF: f64 = 0.5;
    /// Units from the mouth of a tube down to where a sample rests in it.
    const RESTS: f64 = 100.0;
    let collection = Collection::read();
    let composed =
        scenes::insect_catch(collection.stage(Sample::Insect)).expect("The scene builds.");
    let ends = composed.output.exit_state();
    let (insect, tube) = (&ends.instances["sample"], &ends.instances["tube"]);
    assert_eq!(insect.inside.as_deref(), Some("tube"), "The insect ends outside the tube");
    assert!(insect.opacity > 1.0 - NOTHING, "The insect does not show");
    let turned = insect.rotate.rem_euclid(360.0);
    assert!(turned.min(360.0 - turned) < OFF, "The insect ends turned by {turned} degrees");
    let drawn = collection.registry.asset("insect").expect("The drawing is registered.").info();
    let (middle, origin) = (drawn.view_box.center(), drawn.origin);
    let lies = insect.bounds.center();
    let (caught, shown) =
        ([lies.x - tube.x, lies.y - tube.y], [middle.x - origin.x, middle.y - origin.y + RESTS]);
    assert!(
        (caught[0] - shown[0]).abs() < OFF && (caught[1] - shown[1]).abs() < OFF,
        "The insect lies {caught:?} from the mouth and is drawn {shown:?} from it"
    );
}

/// `tube-dry` takes the insect as it was collected and ends with it dried, as
/// `tube-dried` opens, while a wrap shows the same all along.
#[test]
fn tube_dry_dries_the_insect_for_the_scenes_after_it() {
    let collection = Collection::read();
    for (sample, collected, dried) in [
        (Sample::Filter, "packet", "packet"),
        (Sample::Insect, "sample", "dried"),
        (Sample::Soil, "packet", "packet"),
    ] {
        let dries = scenes::tube_dry(collection.stage(sample), Displays::default())
            .expect("The scene builds.");
        let taken = scenes::tube_dried(collection.stage(sample), Displays::default())
            .expect("The scene builds.");
        let shows = |state: &SceneState| -> Vec<(String, String)> {
            (state.instances.iter())
                .filter(|(_, held)| {
                    held.inside.as_deref() == Some("tube") && held.opacity > NOTHING
                })
                .map(|(thing, held)| (thing.clone(), held.asset.clone()))
                .collect()
        };
        let (opens, ends) = (shows(dries.output.entry_state()), shows(dries.output.exit_state()));
        let after = shows(taken.output.entry_state());
        assert_eq!(opens.iter().map(|(thing, _)| thing).collect::<Vec<_>>(), [collected]);
        assert_eq!(ends.iter().map(|(thing, _)| thing).collect::<Vec<_>>(), [dried]);
        assert_eq!(ends[0].1, after[0].1, "The tube comes out holding another drawing");
    }
}

/// `insect-place` opens on the insect as `packet-weigh` leaves it on the pan,
/// and ends with it as `balls-drop` opens, whole in the vial on the balance.
#[test]
fn insect_place_joins_the_scenes_around_it() {
    /// Units, degrees and ratios a thing may stand off by.
    const OFF: f64 = 0.05;
    let collection = Collection::read();
    let weighed = scenes::packet_weigh(collection.stage(Sample::Insect)).expect("It builds.");
    let placed = scenes::insect_place(collection.lab(Sample::Insect)).expect("The scene builds.");
    let dropped = scenes::balls_drop(collection.lab(Sample::Insect)).expect("It builds.");
    for (before, after, things) in [
        (&weighed, &placed, &["balance", "pan", "sample"][..]),
        (&placed, &dropped, &["balance", "pan", "rack", "sample"][..]),
    ] {
        let (ends, opens) = (before.output.exit_state(), after.output.entry_state());
        for thing in things {
            let stands = |state: &SceneState| {
                let (balance, thing) =
                    (state.instances["balance"].bounds, &state.instances[*thing]);
                let bounds = thing.bounds;
                [bounds.x - balance.x, bounds.y - balance.y, bounds.width, bounds.height]
            };
            let (stood, stands) = (stands(ends), stands(opens));
            assert!(
                stood.iter().zip(&stands).all(|(last, first)| (last - first).abs() < OFF),
                "The {thing} ends on {stood:?} and opens on {stands:?}"
            );
        }
    }
}

/// A scene names the view that the asset in its cast has no drawing in.
#[test]
fn a_scene_names_the_view_its_asset_lacks() {
    let collection = Collection::read();
    let leaf = collection.stage(Sample::Filter);
    let plain = leaf.cast.clone().fill("source", "plant").fill("vial-box", "vial-box-front");
    let stage = Stage { cast: &plain, ..leaf };
    for (refused, view) in [
        (scenes::detail_photo_flower(stage), "detail-flower"),
        (scenes::splat_recording(stage), "cloud"),
        (scenes::vial_box_retrieve(stage, Displays::default()), "shelved-shut"),
    ] {
        let refused = refused.expect_err("The view is missing.");
        assert!(matches!(refused, BuildError::UnmetNeeds { .. }), "{refused:?}");
        assert!(refused.to_string().contains(&format!("`{view}`")), "{refused}");
    }
}

/// A scene names the asset that its cast fills with nothing.
#[test]
fn a_scene_names_the_asset_its_cast_leaves_out() {
    let collection = Collection::read();
    let empty = Cast::default();
    let refused = scenes::blade_clean(Stage { cast: &empty, ..collection.stage(Sample::Filter) });
    assert!(matches!(&refused, Err(BuildError::Unfilled { .. })), "{:?}", refused.err());
}
