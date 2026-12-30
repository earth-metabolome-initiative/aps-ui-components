//! What the tab of a phase shows and announces.

use aps_ui_components::components::{Editor, PhaseTab, Progress};
use leptos::prelude::*;
use rosetta_uuid::Uuid;

/// The HTML of the tab "Weigh" at `progress`, with `people` there.
fn tab(progress: Progress, open: bool, people: Vec<(Editor, String)>) -> String {
    Owner::new().with(|| {
        view! {
            <PhaseTab name="Weigh" progress open people on_open=|()| ()>
                "icon"
            </PhaseTab>
        }
        .to_html()
    })
}

/// The `stroke-dasharray` and `stroke-dashoffset` of the arc in `colour`.
fn arc(html: &str, colour: &str) -> Option<(String, String)> {
    let circle = html.split("<circle").find(|circle| circle.contains(colour))?;
    let attribute = |name: &str| {
        let (_, rest) = circle.split_once(&format!("{name}=\""))?;
        Some(rest.split_once('"')?.0.to_owned())
    };
    Some((attribute("stroke-dasharray")?, attribute("stroke-dashoffset")?))
}

#[test]
fn the_arcs_share_the_ring_in_order() {
    let html = tab(Progress { untouched: 1, waiting: 2, done: 4, failed: 1 }, false, vec![]);
    let expected = |drawn: &str, from: &str| Some((format!("{drawn} 1"), from.to_owned()));
    assert_eq!(arc(&html, "situation-completed"), expected("0.5000", "0.0000"), "{html}");
    assert_eq!(arc(&html, "situation-aborted"), expected("0.1250", "-0.5000"), "{html}");
    assert_eq!(arc(&html, "situation-in-progress"), expected("0.2500", "-0.6250"), "{html}");
}

#[test]
fn a_phase_without_samples_draws_no_arc() {
    let html = tab(Progress::default(), false, vec![]);
    assert_eq!(html.matches("<circle").count(), 1, "{html}");
    assert!(html.contains(r#"aria-label="Weigh""#), "{html}");
}

#[test]
fn the_name_tells_what_the_colours_do() {
    let html = tab(Progress { untouched: 1, waiting: 2, done: 4, failed: 1 }, false, vec![]);
    assert!(html.contains(r#"aria-label="Weigh, 4 of 8 done, 1 failed, 2 waiting""#), "{html}");
}

#[test]
fn only_the_open_tab_is_current() {
    assert!(tab(Progress::default(), true, vec![]).contains(r#"aria-current="step""#));
    assert!(!tab(Progress::default(), false, vec![]).contains("aria-current"));
}

#[test]
fn users_and_apps_sit_on_their_own_corner_and_the_rest_is_counted() {
    let ada = (Editor::User(Uuid::utc_v7()), "Ada".to_owned());
    let bob = (Editor::User(Uuid::utc_v7()), "Bob".to_owned());
    let bot = (Editor::App(Uuid::utc_v7()), "Scale bot".to_owned());
    let html = tab(Progress::default(), false, vec![ada, bot, bob]);
    assert_eq!(html.matches("data-shape=").count(), 2, "{html}");
    assert!(html.contains("+1"), "{html}");
    assert!(html.contains(r#"aria-label="Weigh, Ada, Scale bot, Bob here""#), "{html}");
}
