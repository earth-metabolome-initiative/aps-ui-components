//! `ContainerIcon`, for models with and without a drawing.

use aps_ui_components::components::{ContainerIcon, container_icon};
use leptos::prelude::*;

fn html(icon: Option<&'static str>) -> String {
    Owner::new().with(|| view! { <ContainerIcon icon /> }.to_html())
}

#[test]
fn a_model_without_a_drawing_shows_a_general_container() {
    let known = html(Some(container_icon::TUBE));
    let unknown = html(None);
    assert!(known.contains(container_icon::TUBE));
    assert!(unknown.contains("<svg"));
    assert_ne!(known, unknown);
}
