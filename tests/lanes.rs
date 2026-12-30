//! Where the tabs of a run lie and which step lies beside another.

use aps_ui_components::{
    components::Progress,
    lanes::{Lanes, Link, Outline, Tab, beside, entrance, lay_out},
    overview::{Lane, OverviewStep, Row},
    swipe::Way,
};

type Step = OverviewStep<&'static str>;

fn step(key: &'static str, after: &[&'static str]) -> Step {
    OverviewStep {
        key,
        name: key.to_owned(),
        parent: None,
        after: after.to_vec(),
        lane: Lane::Main,
        row: Row::Own,
        choice: false,
        optional: false,
        progress: Progress::default(),
        people: vec![],
    }
}

fn inside(parent: &'static str, step: Step) -> Step {
    Step { parent: Some(parent), ..step }
}

/// `step` on the side lane, in the column of the one before it.
fn aside(step: Step) -> Step {
    Step { lane: Lane::Side, row: Row::Shared, ..step }
}

/// A fraction of two steps, then a mill and a weighing side by side, an
/// extraction with another procedure in it, and the freezer after both lanes.
fn lab() -> Vec<Step> {
    vec![
        step("rack", &[]),
        step("fraction", &["rack"]),
        inside("fraction", step("weigh", &[])),
        inside("fraction", step("balls", &["weigh"])),
        step("mill", &["fraction"]),
        aside(step("again", &["fraction"])),
        step("extraction", &["mill"]),
        inside("extraction", step("ethanol", &[])),
        inside("extraction", step("collect", &["ethanol"])),
        inside("collect", step("take", &[])),
        inside("collect", step("plate", &["take"])),
        step("freezer", &["extraction", "again"]),
    ]
}

/// A choice between a plant of two steps and an insect, then the box.
fn field() -> Vec<Step> {
    let choice = |step| Step { choice: true, ..step };
    vec![
        step("habitat", &[]),
        choice(step("plant", &["habitat"])),
        aside(choice(step("insect", &["habitat"]))),
        step("label", &["plant"]),
        step("box", &["label", "insect"]),
    ]
}

fn columns(lanes: &Lanes<&'static str>) -> Vec<(&'static str, u16)> {
    lanes.tabs.iter().map(|tab| (tab.key, tab.column)).collect()
}

fn links(lanes: &Lanes<&'static str>) -> Vec<(&'static str, &'static str)> {
    lanes.links.iter().map(|link| (link.from, link.to)).collect()
}

#[test]
fn folded_procedures_are_one_tab_and_lanes_share_a_column() {
    let lanes = lay_out(&lab(), |_| false);
    assert_eq!(lanes.columns, 5);
    assert_eq!(
        columns(&lanes),
        [
            ("rack", 0),
            ("fraction", 1),
            ("mill", 2),
            ("again", 2),
            ("extraction", 3),
            ("freezer", 4)
        ]
    );
    assert_eq!(lanes.tabs[3], Tab { key: "again", lane: Lane::Side, column: 2 });
    assert_eq!(
        links(&lanes),
        [
            ("rack", "fraction"),
            ("fraction", "mill"),
            ("fraction", "again"),
            ("mill", "extraction"),
            ("extraction", "freezer"),
            ("again", "freezer"),
        ]
    );
    assert!(lanes.outlines.is_empty(), "{:?}", lanes.outlines);
}

#[test]
fn unfolded_procedures_show_their_steps_in_an_outline_per_level() {
    let lanes = lay_out(&lab(), |key| ["extraction", "collect"].contains(key));
    assert_eq!(lanes.columns, 7);
    let outline =
        |first, last, depth| Outline { first, last, top: Lane::Main, bottom: Lane::Main, depth };
    assert_eq!(lanes.outlines, [outline(3, 5, 0), outline(4, 5, 1)]);
    // The lines run through both procedures to the step inside.
    let links = links(&lanes);
    for link in [("mill", "ethanol"), ("ethanol", "take"), ("plate", "freezer")] {
        assert!(links.contains(&link), "{link:?} in {links:?}");
    }
}

#[test]
fn an_outline_covers_both_lanes_of_its_procedure() {
    let lanes = lay_out(
        &[
            step("extraction", &[]),
            inside("extraction", step("spin", &[])),
            inside("extraction", aside(step("weigh", &[]))),
        ],
        |_| true,
    );
    let [outline] = lanes.outlines[..] else { panic!("{lanes:?}") };
    assert_eq!((outline.first, outline.last), (0, 0));
    assert_eq!((outline.top, outline.bottom), (Lane::Main, Lane::Side));
}

#[test]
fn only_the_lines_into_an_open_choice_are_its_own() {
    let lanes = lay_out(&field(), |_| false);
    let choices: Vec<_> = lanes.links.iter().filter(|link| link.choice).cloned().collect();
    let link = |to| Link { from: "habitat", to, choice: true };
    assert_eq!(choices, [link("plant"), link("insect")]);
    // With the insect taken the columns close up.
    let taken: Vec<_> =
        field().into_iter().filter(|step| !["plant", "label"].contains(&step.key)).collect();
    let lanes = lay_out(&taken, |_| false);
    assert_eq!(columns(&lanes), [("habitat", 0), ("insect", 1), ("box", 2)]);
    assert_eq!(links(&lanes), [("habitat", "insect"), ("insect", "box")]);
}

#[test]
fn a_swipe_goes_into_and_out_of_procedures_and_between_lanes() {
    let go = |open, way| beside(&lab(), &open).step(way).copied();
    assert_eq!(go("rack", Way::Next), Some("weigh"));
    assert_eq!(go("rack", Way::Previous), None);
    assert_eq!(go("balls", Way::Next), Some("mill"));
    assert_eq!(go("mill", Way::Previous), Some("balls"));
    assert_eq!(go("mill", Way::Below), Some("again"));
    assert_eq!(go("again", Way::Above), Some("mill"));
    assert_eq!(go("again", Way::Below), None);
    assert_eq!(go("again", Way::Next), Some("freezer"));
    assert_eq!(go("freezer", Way::Previous), Some("plate"));
    let mill = beside(&lab(), &"mill").neighbours();
    assert!(mill.previous && mill.next && mill.below && !mill.above);
}

#[test]
fn a_folded_procedure_opens_where_a_sample_waits() {
    let mut steps = lab();
    assert_eq!(entrance(&steps, &"mill"), "mill");
    assert_eq!(entrance(&steps, &"extraction"), "ethanol");
    steps[10].progress.waiting = 1;
    assert_eq!(entrance(&steps, &"extraction"), "plate");
    assert_eq!(entrance(&steps, &"fraction"), "weigh");
}
