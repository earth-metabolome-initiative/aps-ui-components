//! The markers showing who is editing a field, hashed from the editor's uuid.

use std::collections::BTreeSet;

use aps_ui_components::components::{ANIMALS, EDITOR_COLOURS, Editor, EditorMarker, Marker, TOOLS};
use leptos::prelude::*;
use rosetta_uuid::Uuid;

/// The uuid whose high 64 bits are `high` and low 64 bits are `low`.
fn uuid(high: u64, low: u64) -> Uuid {
    Uuid::from(((u128::from(high) << 64) | u128::from(low)).to_be_bytes())
}

/// The HTML `view` renders.
fn render(view: impl FnOnce() -> AnyView) -> String {
    Owner::new().with(|| view().to_html())
}

/// The `(colour, icon)` names of `marker`.
fn names(marker: Marker) -> (&'static str, &'static str) {
    (marker.colour.name, marker.icon.name)
}

#[test]
fn a_marker_ignores_the_timestamp_bits_of_a_uuid() {
    for low in [0, 7, 0x8000_0000_0000_0001, u64::MAX] {
        assert_eq!(Marker::user(uuid(1, low)), Marker::user(uuid(u64::MAX, low)));
        assert_eq!(Marker::app(uuid(1, low)), Marker::app(uuid(u64::MAX, low)));
    }
}

#[test]
fn every_colour_meets_every_icon() {
    let users: BTreeSet<_> = (0..u64::try_from(EDITOR_COLOURS.len() * ANIMALS.len()).unwrap())
        .map(|low| names(Marker::user(uuid(0, low))))
        .collect();
    assert_eq!(users.len(), EDITOR_COLOURS.len() * ANIMALS.len());
    let apps: BTreeSet<_> = (0..u64::try_from(EDITOR_COLOURS.len() * TOOLS.len()).unwrap())
        .map(|low| names(Marker::app(uuid(0, low))))
        .collect();
    assert_eq!(apps.len(), EDITOR_COLOURS.len() * TOOLS.len());
}

#[test]
fn the_icon_sets_hold_no_duplicate() {
    let animals: BTreeSet<_> = ANIMALS.iter().map(|icon| icon.name).collect();
    let tools: BTreeSet<_> = TOOLS.iter().map(|icon| icon.name).collect();
    assert_eq!((animals.len(), tools.len()), (18, 13));
    assert!(animals.is_disjoint(&tools));
}

#[test]
fn the_theme_shades_every_editor_colour_for_light_and_dark() {
    let theme = include_str!("../style/theme.css");
    for colour in EDITOR_COLOURS {
        let token = format!("--color-editor-{}:", colour.name);
        assert_eq!(theme.matches(&token).count(), 2, "{token}");
        assert_eq!(colour.fill, format!("fill-editor-{}", colour.name));
    }
}

#[test]
fn a_user_is_round_an_app_triangular_and_a_delegated_app_both() {
    let user = Uuid::utc_v7();
    let app = Uuid::utc_v7();
    let badge = |marker: Marker, shape: &str| {
        format!(
            r#"data-shape="{shape}" data-colour="{}" data-icon="{}""#,
            marker.colour.name, marker.icon.name
        )
    };
    let shown = |editor: Editor| {
        render(move || view! { <EditorMarker editor name="Ada".to_owned() /> }.into_any())
    };

    let html = shown(Editor::User(user));
    assert!(html.contains(&badge(Marker::user(user), "round")), "{html}");
    assert_eq!(html.matches("data-shape=").count(), 1);
    assert!(html.contains(r#"aria-label="Ada""#), "{html}");

    let html = shown(Editor::App(app));
    assert!(html.contains(&badge(Marker::app(app), "triangle")), "{html}");
    assert_eq!(html.matches("data-shape=").count(), 1);

    let html = shown(Editor::Delegated { user, app });
    let round = html.find(&badge(Marker::user(user), "round")).expect(&html);
    let triangle = html.find(&badge(Marker::app(app), "triangle")).expect(&html);
    assert!(round < triangle);
    assert_eq!(html.matches("data-shape=").count(), 2);
}
