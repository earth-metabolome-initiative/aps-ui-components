//! How the overview of a run draws its lanes and its kinds of steps.

use aps_ui_components::{
    components::{Progress, RunOverview},
    overview::{Lane, OverviewStep, Row},
};
use leptos::prelude::*;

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

/// The HTML of the overview of `steps`, none of them open.
fn html(steps: Vec<Step>) -> String {
    html_at(steps, None)
}

/// The HTML of the overview of `steps` at the step `open`.
fn html_at(steps: Vec<Step>, open: Option<&'static str>) -> String {
    Owner::new().with(|| {
        view! { <RunOverview steps open icon=|_| ().into_any() on_open=|_| () /> }.to_html()
    })
}

/// The button of the step `key` in `html`.
fn button<'a>(html: &'a str, key: &str) -> &'a str {
    html.split("<button")
        .find(|button| button.contains(&format!("aria-label=\"{key}\"")))
        .and_then(|button| button.split("</button>").next())
        .unwrap()
}

#[test]
fn steps_done_at_the_same_time_lie_side_by_side_on_a_band() {
    let html = html(vec![
        step("cut", &[]),
        step("mill", &["cut"]),
        Step { lane: Lane::Side, row: Row::Together, ..step("weigh", &["cut"]) },
        step("freeze", &["mill", "weigh"]),
    ]);
    assert_eq!(html.matches("data-together").count(), 1);
    // The band covers the second of the three rows, where both steps lie.
    assert!(html.contains("top:calc(33.333% + 2px);bottom:calc(33.333% + 2px)"), "{html}");
    let (mill, weigh) = (button(&html, "mill"), button(&html, "weigh"));
    assert!(mill.contains("top:calc(50.000% - 24px);left:calc(0%"), "{mill}");
    assert!(weigh.contains("top:calc(50.000% - 24px);left:calc(62%"), "{weigh}");
    // The name on the left ends before the lane on the right.
    assert!(mill.contains("max-width:calc(62.000%"), "{mill}");
}

#[test]
fn the_lines_of_an_open_choice_are_dotted() {
    let branch = |key| Step { choice: true, ..step(key, &["cut"]) };
    let steps = |choice| {
        let side = Step { lane: Lane::Side, row: Row::Shared, ..branch("weigh") };
        vec![step("cut", &[]), Step { choice, ..branch("mill") }, Step { choice, ..side }]
    };
    assert!(html(steps(true)).contains("border-dotted"));
    assert!(!html(steps(false)).contains("border-dotted"));
}

#[test]
fn a_folded_procedure_and_a_step_that_can_be_skipped_look_their_own() {
    let html = html(vec![
        step("extraction", &[]),
        Step { parent: Some("extraction"), ..step("spin", &[]) },
        Step { optional: true, ..step("label", &["extraction"]) },
        step("freeze", &["label"]),
    ]);
    let [folded, optional, plain] = ["extraction", "label", "freeze"].map(|key| button(&html, key));
    let edge = "translate-1 ";
    assert!(folded.contains(edge) && !optional.contains(edge) && !plain.contains(edge), "{html}");
    let dashes = "stroke-dasharray";
    assert!(optional.contains(dashes) && !folded.contains(dashes) && !plain.contains(dashes));
}

#[test]
fn a_procedure_ending_with_the_one_around_it_joins_its_line() {
    let inside = |parent, key| Step { parent: Some(parent), ..step(key, &[]) };
    let html = html_at(
        vec![
            step("extraction", &[]),
            inside("extraction", "collect"),
            inside("collect", "spin"),
            step("freeze", &["extraction"]),
        ],
        Some("spin"),
    );
    // The line of "spin" runs 12 pixels past the column of "collect", where
    // the curve of the line of "collect" has levelled.
    assert!(html.contains("left:calc(0.000% + 50.00px)"), "{html}");
}
