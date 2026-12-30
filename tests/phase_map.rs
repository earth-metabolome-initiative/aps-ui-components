//! How the tabs of a run draw their lanes, outlines and people.

use aps_ui_components::{
    components::{Editor, PhaseMap, Progress},
    overview::{Lane, OverviewStep, Row},
};
use leptos::prelude::*;
use rosetta_uuid::Uuid;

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

/// Cutting, then an extraction of two steps with Ada at both, beside a
/// weighing, then freezing.
fn run() -> Vec<Step> {
    let ada = (Editor::User(Uuid::from([7; 16])), "Ada".to_owned());
    let inside = |step| Step { parent: Some("extraction"), people: vec![ada.clone()], ..step };
    vec![
        step("cut", &[]),
        step("extraction", &["cut"]),
        inside(step("spin", &[])),
        inside(step("collect", &["spin"])),
        Step { lane: Lane::Side, row: Row::Shared, ..step("weigh", &["cut"]) },
        step("freeze", &["extraction", "weigh"]),
    ]
}

/// The HTML of the tabs of `steps` at the step `open`.
fn html(steps: Vec<Step>, open: &'static str) -> String {
    Owner::new().with(|| {
        view! { <PhaseMap steps open=Some(open) icon=|_| ().into_any() on_open=|_| () /> }.to_html()
    })
}

#[test]
fn a_folded_procedure_names_a_person_at_two_of_its_steps_once() {
    let html = html(run(), "cut");
    assert!(html.contains("aria-label=\"extraction, Ada here\""), "{html}");
    assert!(!html.contains("data-outline"), "{html}");
}

#[test]
fn an_open_procedure_lies_in_an_outline_around_its_columns() {
    let html = html(run(), "spin");
    // It spans the second and third of four columns, on the main lane.
    let outline =
        "left:calc(37.500% - 23.0px);right:calc(37.500% - 23.0px);top:3.0px;height:50.0px";
    assert!(html.contains(outline), "{html}");
    assert!(html.contains("aria-label=\"spin, Ada here\""), "{html}");
    assert!(!html.contains("aria-label=\"extraction"), "{html}");
}

#[test]
fn only_the_lines_into_an_open_choice_are_dotted() {
    let steps = |choice| {
        run().into_iter().map(move |step| Step { choice: choice && step.key == "weigh", ..step })
    };
    let dotted = |choice| html(steps(choice).collect(), "cut").matches("stroke-dasharray").count();
    assert_eq!((dotted(true), dotted(false)), (1, 0));
}
