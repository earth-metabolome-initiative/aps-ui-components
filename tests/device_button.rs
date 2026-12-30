//! What the button of a device shows and announces.

use aps_ui_components::components::{DeviceButton, DeviceLink, Marker};
use leptos::prelude::*;
use rosetta_uuid::Uuid;

/// The HTML of the button of the balance behind `link`.
fn button(link: Option<DeviceLink>, live: bool) -> String {
    Owner::new().with(|| {
        view! { <DeviceButton name="Balance" link live on_open=|()| ()>"icon"</DeviceButton> }
            .to_html()
    })
}

#[test]
fn a_device_without_a_link_has_no_mark() {
    let html = button(None, false);
    assert!(html.contains(r#"aria-label="Balance, not connected""#), "{html}");
    assert!(!html.contains("<svg"), "{html}");
}

#[test]
fn a_device_read_over_bluetooth_is_ringed_only_while_it_runs() {
    let (still, live) =
        (button(Some(DeviceLink::Bluetooth), false), button(Some(DeviceLink::Bluetooth), true));
    assert!(still.contains(r#"data-link="bluetooth""#), "{still}");
    assert!(still.contains(r#"aria-label="Balance, connected""#), "{still}");
    assert!(live.contains(r#"aria-label="Balance, connected, running""#), "{live}");
    assert!(live.contains("border-accent") && !still.contains("border-accent"));
}

#[test]
fn a_device_run_by_an_app_carries_the_marker_of_the_app() {
    let app = Uuid::utc_v7();
    let html = button(Some(DeviceLink::App { app, name: "Scale bot".to_owned() }), false);
    let Marker { colour, icon } = Marker::app(app);
    let badge =
        format!(r#"data-shape="square" data-colour="{}" data-icon="{}""#, colour.name, icon.name);
    assert!(html.contains(&badge), "{html}");
    assert!(html.contains(r#"aria-label="Balance, run by Scale bot""#), "{html}");
}
