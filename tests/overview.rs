//! Where the steps of a run and the lines between them lie.

use aps_ui_components::{
    components::Progress,
    overview::{Lane, Line, Overview, OverviewStep, Row, Spot, lay_out},
};

/// The step `key` following `after`.
fn step(key: &'static str, after: &[&'static str]) -> OverviewStep<&'static str> {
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

/// `step` inside `parent`.
fn inside(parent: &'static str, step: OverviewStep<&'static str>) -> OverviewStep<&'static str> {
    OverviewStep { parent: Some(parent), ..step }
}

/// `step` on the side lane in `row`.
fn aside(row: Row, step: OverviewStep<&'static str>) -> OverviewStep<&'static str> {
    OverviewStep { lane: Lane::Side, row, ..step }
}

/// The place in the middle of `row`.
fn spot(lane: Lane, depth: u16, row: u16) -> Spot {
    Spot { lane, depth, y: f64::from(row) + 0.5 }
}

/// The places by step.
fn places(overview: &Overview<&'static str>) -> Vec<(&'static str, Spot)> {
    overview.steps.iter().map(|step| (step.key, step.spot)).collect()
}

#[test]
fn steps_done_at_the_same_time_share_a_row_and_meet_where_they_are_awaited() {
    let steps = [
        step("cut", &[]),
        step("mill", &["cut"]),
        aside(Row::Shared, step("weigh", &["cut"])),
        step("extract", &["mill"]),
        step("freeze", &["extract", "weigh"]),
    ];
    let overview = lay_out(&steps, |_| true);
    assert_eq!(overview.rows, 4);
    let weigh = spot(Lane::Side, 0, 1);
    assert_eq!(places(&overview)[2], ("weigh", weigh));
    let (cut, freeze) = (spot(Lane::Main, 0, 0), spot(Lane::Main, 0, 3));
    assert!(overview.lines.contains(&Line { from: cut, turn: 1.0, to: weigh, choice: false }));
    // It crosses right above the step awaiting both, below the extraction.
    assert!(overview.lines.contains(&Line { from: weigh, turn: 3.0, to: freeze, choice: false }));
}

#[test]
fn branches_of_a_choice_share_rows() {
    let choice = |step| OverviewStep { choice: true, ..step };
    let steps = [
        step("arrive", &[]),
        choice(step("plant", &["arrive"])),
        choice(aside(Row::Shared, step("insect", &["arrive"]))),
        step("label", &["plant"]),
        step("box", &["label", "insect"]),
    ];
    let overview = lay_out(&steps, |_| true);
    assert_eq!(places(&overview)[2], ("insect", spot(Lane::Side, 0, 1)));
    let dotted = overview.lines.iter().filter(|line| line.choice).count();
    assert_eq!((dotted, overview.lines.len()), (2, 5));
}

#[test]
fn a_taken_choice_closes_the_rows_of_the_other() {
    let steps =
        [step("arrive", &[]), step("plant", &["arrive"]), step("box", &["plant", "insect"])];
    let overview = lay_out(&steps, |_| true);
    assert_eq!((overview.rows, overview.lines.len()), (3, 2));
}

/// A run whose extraction ends with a procedure, before `after`.
fn nested(after: &[OverviewStep<&'static str>]) -> Vec<OverviewStep<&'static str>> {
    let mut steps = vec![
        step("extraction", &[]),
        inside("extraction", step("spin", &[])),
        inside("extraction", step("collect", &["spin"])),
        inside("collect", step("take", &[])),
        inside("collect", step("store", &["take"])),
    ];
    steps.extend_from_slice(after);
    steps
}

#[test]
fn a_folded_procedure_hides_everything_in_it() {
    let steps = nested(&[step("freeze", &["extraction"])]);
    // The inner one is unfolded and still hidden with the outer one.
    let overview = lay_out(&steps, |key| *key == "collect");
    let expected = [("extraction", spot(Lane::Main, 0, 0)), ("freeze", spot(Lane::Main, 0, 1))];
    assert_eq!(places(&overview), expected);
    assert_eq!(overview.lines.len(), 1);
}

#[test]
fn lines_leave_procedures_that_end_together_through_one_crossing() {
    let overview = lay_out(&nested(&[step("freeze", &["extraction"])]), |_| true);
    let store = spot(Lane::Main, 2, 4);
    assert_eq!(places(&overview)[4], ("store", store));
    let leaving: Vec<_> =
        overview.lines.iter().filter(|line| line.to.depth < line.from.depth).collect();
    let to = |depth, y| Spot { lane: Lane::Main, depth, y };
    // The outer one runs into the line to the freezer, the inner one into it.
    assert_eq!(leaving.len(), 2);
    assert_eq!(
        *leaving[0],
        Line { from: spot(Lane::Main, 1, 2), turn: 5.0, to: to(0, 5.25), choice: false }
    );
    assert_eq!(*leaving[1], Line { from: store, turn: 5.0, to: to(1, 5.0), choice: false });
}

#[test]
fn no_line_leaves_a_procedure_that_ends_the_run() {
    let overview = lay_out(&nested(&[]), |_| true);
    assert!(overview.lines.iter().all(|line| line.to.depth >= line.from.depth));
    assert!(overview.lines.iter().all(|line| line.to.y <= 5.0));
}

#[test]
fn a_procedure_on_the_side_lane_keeps_its_steps_there_in_rows_of_their_own() {
    let steps = [
        step("mill", &[]),
        aside(Row::Shared, step("check", &[])),
        inside("check", step("weigh", &[])),
        inside("check", aside(Row::Shared, step("photograph", &[]))),
        step("freeze", &["mill", "check"]),
    ];
    let overview = lay_out(&steps, |_| true);
    assert_eq!(
        places(&overview)[2..4],
        [("weigh", spot(Lane::Side, 1, 1)), ("photograph", spot(Lane::Side, 1, 2)),]
    );
    assert_eq!(overview.rows, 4);
}

#[test]
fn a_step_never_shares_the_row_of_the_one_it_follows() {
    let steps = [step("habitat", &[]), aside(Row::Shared, step("insect", &["habitat"]))];
    let overview = lay_out(&steps, |_| true);
    assert_eq!(overview.rows, 2);
    assert_eq!(places(&overview)[1], ("insect", spot(Lane::Side, 0, 1)));
}
