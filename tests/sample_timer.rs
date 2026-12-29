//! What the time of a sample shows, for a limit and for a wait.

use std::time::Duration;

use aps_ui_components::components::{SampleTime, SampleTimeKind, SampleTimer};
use leptos::prelude::*;

/// The time of `kind`, 30 minutes long, with `elapsed` seconds gone.
fn time(kind: SampleTimeKind, elapsed: u64) -> SampleTime {
    SampleTime { kind, elapsed: Duration::from_secs(elapsed), length: Duration::from_mins(30) }
}

fn label(kind: SampleTimeKind, elapsed: u64) -> Option<String> {
    time(kind, elapsed).label()
}

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-9
}

#[test]
fn a_limit_shows_its_minutes_only_near_the_end() {
    use SampleTimeKind::Limit;
    assert_eq!(label(Limit, 0), None);
    assert_eq!(label(Limit, 20 * 60 - 1), None);
    assert_eq!(label(Limit, 20 * 60).as_deref(), Some("10 min"));
    assert_eq!(label(Limit, 30 * 60 - 1).as_deref(), Some("1 min"));
    assert_eq!(label(Limit, 30 * 60).as_deref(), Some("+1 min"));
    assert_eq!(label(Limit, 32 * 60 + 1).as_deref(), Some("+3 min"));
}

#[test]
fn a_wait_always_shows_its_time_until_it_ends() {
    use SampleTimeKind::Wait;
    assert_eq!(label(Wait, 0).as_deref(), Some("30 min"));
    assert_eq!(label(Wait, 30 * 60 - 1).as_deref(), Some("1 min"));
    assert_eq!(label(Wait, 30 * 60), None);
    let long = SampleTime { kind: Wait, elapsed: Duration::ZERO, length: Duration::from_mins(65) };
    assert_eq!(long.label().as_deref(), Some("1 h 5 min"));
    let whole = SampleTime { length: Duration::from_mins(120), ..long };
    assert_eq!(whole.label().as_deref(), Some("2 h"));
}

#[test]
fn a_limit_drains_and_a_wait_fills() {
    use SampleTimeKind::{Limit, Wait};
    assert!(close(time(Limit, 0).filled(), 1.0));
    assert!(close(time(Limit, 15 * 60).filled(), 0.5));
    assert!(close(time(Limit, 40 * 60).filled(), 1.0));
    assert!(close(time(Wait, 0).filled(), 0.0));
    assert!(close(time(Wait, 15 * 60).filled(), 0.5));
    assert!(close(time(Wait, 40 * 60).filled(), 1.0));
}

#[test]
fn a_time_without_length_is_over_at_once() {
    for kind in [SampleTimeKind::Limit, SampleTimeKind::Wait] {
        let time = SampleTime { kind, elapsed: Duration::ZERO, length: Duration::ZERO };
        assert!(close(time.filled(), 1.0));
    }
}

#[test]
fn a_sample_without_a_time_is_its_number_alone() {
    let html = Owner::new().with(|| view! { <SampleTimer number=7 time=None /> }.to_html());
    assert!(html.contains('7'), "{html}");
    assert!(!html.contains("<svg"), "{html}");
}

#[test]
fn the_ring_tells_a_wait_from_a_limit_and_a_near_end_from_a_far_one() {
    use SampleTimeKind::{Limit, Wait};
    for (kind, elapsed, stroke) in [
        (Limit, 0, "stroke-muted"),
        (Limit, 25 * 60, "stroke-text"),
        (Wait, 0, "stroke-situation-in-progress"),
        (Wait, 25 * 60, "stroke-situation-in-progress"),
    ] {
        let time = Some(time(kind, elapsed));
        let html = Owner::new().with(|| view! { <SampleTimer number=7 time /> }.to_html());
        assert!(html.contains(stroke), "{kind:?} after {elapsed} s: {html}");
    }
}

#[test]
fn a_late_sample_shows_how_late_it_is() {
    let late = Some(time(SampleTimeKind::Limit, 33 * 60));
    let html = Owner::new().with(|| view! { <SampleTimer number=7 time=late /> }.to_html());
    assert!(html.contains("+3 min"), "{html}");
    assert!(html.contains("situation-aborted"), "{html}");
}
