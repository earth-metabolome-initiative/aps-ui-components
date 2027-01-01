//! What `ScenePlayer` shows in place of a scene that cannot be shown.

use std::sync::Arc;

use aps_ui_components::{
    components::ScenePlayer,
    drawings::{DrawingsError, SceneError},
};
use leptos::prelude::*;

/// What the player shows for `error`.
fn shown(error: SceneError) -> String {
    let scene = Signal::stored(Err(Arc::new(error)));
    Owner::new().with(|| {
        view! { <ScenePlayer scene name="a cut" icon=|| view! { <i>"icon"</i> } /> }.to_html()
    })
}

#[test]
fn the_icon_stands_in_for_a_scene_without_its_drawing() {
    let absent = DrawingsError::Absent { key: "source".to_owned(), view: "front".to_owned() };
    let html = shown(SceneError::Drawings(absent));
    assert!(html.contains(r#"role="img" aria-label="a cut""#), "{html}");
    assert!(html.contains("<i>icon</i>"), "{html}");
    assert!(!html.contains("<button") && !html.contains("Preparing"), "{html}");
}

/// A scene that is being made says so under its icon.
#[test]
fn a_scene_on_its_way_says_so() {
    for error in [SceneError::Computing, SceneError::Composing] {
        let html = shown(error);
        assert!(html.contains("<i>icon</i>"), "{html}");
        assert!(html.contains("Preparing the animation"), "{html}");
    }
}
