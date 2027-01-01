//! What `ScenePlayer` shows in place of a scene that cannot be shown.

use std::sync::Arc;

use aps_ui_components::{
    components::ScenePlayer,
    drawings::{DrawingsError, SceneError},
};
use leptos::prelude::*;

#[test]
fn the_icon_stands_in_for_a_scene_without_its_drawing() {
    let absent = DrawingsError::Absent { key: "source".to_owned(), view: "front".to_owned() };
    let scene = Signal::stored(Err(Arc::new(SceneError::Drawings(absent))));
    let html = Owner::new().with(|| {
        view! { <ScenePlayer scene name="a cut" icon=|| view! { <i>"icon"</i> } /> }.to_html()
    });
    assert!(html.contains(r#"role="img" aria-label="a cut""#), "{html}");
    assert!(html.contains("<i>icon</i>"), "{html}");
    assert!(!html.contains("<button"), "{html}");
}
