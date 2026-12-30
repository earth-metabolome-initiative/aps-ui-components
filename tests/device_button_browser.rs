//! `DeviceButton` in a browser, answering taps and changes of its link.
//! `wasm-bindgen-test` runs it in a browser.
#![cfg(target_arch = "wasm32")]

use aps_ui_components::components::{DeviceButton, DeviceLink};
use leptos::{mount::mount_to, prelude::*, web_sys::HtmlElement};
use rosetta_uuid::Uuid;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
async fn a_device_shows_the_link_a_tap_or_an_app_gives_it() {
    let link = RwSignal::new(None);
    let container: HtmlElement = document().create_element("div").unwrap().unchecked_into();
    document().body().unwrap().append_child(&container).unwrap();
    let mounted = mount_to(container.clone(), move || {
        view! {
            <DeviceButton
                name="Balance"
                link
                on_open=move |()| link.set(Some(DeviceLink::Bluetooth))
            >
                "icon"
            </DeviceButton>
        }
    });
    let button: HtmlElement = container.query_selector("button").unwrap().unwrap().unchecked_into();
    let label = || button.get_attribute("aria-label").unwrap();
    assert_eq!(label(), "Balance, not connected");
    button.click();
    leptos::task::tick().await;
    assert_eq!(label(), "Balance, connected");
    assert!(button.query_selector("[data-link=bluetooth]").unwrap().is_some());
    link.set(Some(DeviceLink::App { app: Uuid::from([7; 16]), name: "Scale bot".to_owned() }));
    leptos::task::tick().await;
    assert_eq!(label(), "Balance, run by Scale bot");
    assert!(button.query_selector("[data-link=bluetooth]").unwrap().is_none());
    assert!(button.query_selector("[data-shape=square]").unwrap().is_some());
    drop(mounted);
    container.remove();
}
