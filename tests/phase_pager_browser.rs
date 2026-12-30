//! `PhasePager` in a browser, answering fingers and arrow keys.
//! `wasm-bindgen-test` runs it in a browser.
#![cfg(target_arch = "wasm32")]

use aps_ui_components::{
    components::PhasePager,
    swipe::{Neighbours, Way},
};
use leptos::{
    mount::mount_to,
    prelude::*,
    web_sys::{
        EventTarget, HtmlElement, KeyboardEvent, KeyboardEventInit, PointerEvent, PointerEventInit,
    },
};
use wasm_bindgen::{JsCast, prelude::wasm_bindgen};
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen(inline_js = r"
export function sleep(milliseconds) {
    return new Promise(resolve => setTimeout(resolve, milliseconds));
}
")]
extern "C" {
    /// Resolves after `milliseconds`.
    fn sleep(milliseconds: u32) -> js_sys::Promise;
}

/// A pager 400 pixels wide on phase 5, with a button and a field.
struct Page<Mounted> {
    mounted: Option<Mounted>,
    container: HtmlElement,
    phase: RwSignal<i32>,
    neighbours: RwSignal<Neighbours>,
    taps: RwSignal<u32>,
    /// Whether the host leaves every phase closed.
    refuses: RwSignal<bool>,
}

impl<Mounted> Drop for Page<Mounted> {
    fn drop(&mut self) {
        self.mounted.take();
        self.container.remove();
    }
}

fn mount() -> Page<impl Sized> {
    let phase = RwSignal::new(5);
    let neighbours =
        RwSignal::new(Neighbours { previous: true, next: true, above: false, below: false });
    let taps = RwSignal::new(0);
    let refuses = RwSignal::new(false);
    let container: HtmlElement = document().create_element("div").unwrap().unchecked_into();
    container.set_attribute("style", "width: 400px").unwrap();
    document().body().unwrap().append_child(&container).unwrap();
    let mounted = mount_to(container.clone(), move || {
        let on_open = move |way| {
            if refuses.get_untracked() {
                return;
            }
            phase.update(|phase| {
                *phase += match way {
                    Way::Previous => -1,
                    Way::Next => 1,
                    Way::Above => -10,
                    Way::Below => 10,
                }
            });
        };
        view! {
            <PhasePager phase=Signal::derive(move || phase.get()) neighbours on_open>
                <button on:click=move |_| taps.update(|taps| *taps += 1)>{phase}</button>
                <input />
            </PhasePager>
        }
    });
    Page { mounted: Some(mounted), container, phase, neighbours, taps, refuses }
}

/// Whether `target` left the arrow key `name` to the browser.
fn key(target: &EventTarget, name: &str) -> bool {
    let init = KeyboardEventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    init.set_key(name);
    let event = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    target.dispatch_event(&event).unwrap()
}

impl<Mounted> Page<Mounted> {
    fn one(&self, selector: &str) -> HtmlElement {
        self.container.query_selector(selector).unwrap().unwrap().unchecked_into()
    }

    /// Sends a pointer event of `finger` at `x` and `y` to `selector`.
    fn pointer(&self, selector: &str, kind: &str, finger: i32, x: i32, y: i32) {
        let init = PointerEventInit::new();
        init.set_bubbles(true);
        init.set_pointer_id(finger);
        init.set_client_x(x);
        init.set_client_y(y);
        let event = PointerEvent::new_with_event_init_dict(kind, &init).unwrap();
        self.one(selector).dispatch_event(&event).unwrap();
    }

    /// Drags finger 1 from the button by `x` and `y` and lifts it there.
    fn swipe(&self, x: i32, y: i32) {
        self.pointer("button", "pointerdown", 1, 0, 0);
        self.pointer("button", "pointermove", 1, x, y);
        self.pointer("button", "pointerup", 1, x, y);
    }

    fn transform(&self) -> String {
        let page: HtmlElement = self.one("button").parent_element().unwrap().unchecked_into();
        page.style().get_property_value("transform").unwrap()
    }
}

#[wasm_bindgen_test]
async fn a_swipe_opens_the_phase_lying_there() {
    let page = mount();
    page.swipe(-150, 0);
    assert_eq!(page.phase.get_untracked(), 6);
    page.swipe(150, 0);
    assert_eq!(page.phase.get_untracked(), 5);
    page.swipe(0, -150);
    assert_eq!(page.phase.get_untracked(), 5);
    page.neighbours.update(|neighbours| neighbours.below = true);
    page.swipe(0, -150);
    assert_eq!(page.phase.get_untracked(), 15);
    assert_eq!(page.transform(), "");
    page.neighbours.update(|neighbours| neighbours.above = true);
    page.swipe(0, 150);
    assert_eq!(page.phase.get_untracked(), 5);
    assert_eq!(page.transform(), "");
}

#[wasm_bindgen_test]
async fn the_page_returns_when_the_host_opens_nothing() {
    let page = mount();
    page.refuses.set(true);
    page.swipe(-150, 0);
    assert_eq!(page.phase.get_untracked(), 5);
    assert_eq!(page.transform(), "");
}

#[wasm_bindgen_test]
async fn the_click_ending_a_swipe_is_no_tap() {
    let page = mount();
    page.swipe(-50, 0);
    page.one("button").click();
    assert_eq!(page.taps.get_untracked(), 0);
    JsFuture::from(sleep(20)).await.unwrap();
    page.swipe(3, 0);
    page.one("button").click();
    assert_eq!(page.taps.get_untracked(), 1);
}

#[wasm_bindgen_test]
async fn a_phase_opened_elsewhere_ends_the_swipe() {
    let page = mount();
    page.pointer("button", "pointerdown", 1, 0, 0);
    page.pointer("button", "pointermove", 1, -150, 0);
    assert_eq!(page.transform(), "translate(-150px, 0px)");
    page.phase.set(9);
    leptos::task::tick().await;
    assert_eq!(page.transform(), "translate(0px, 0px)");
    page.pointer("button", "pointerup", 1, -150, 0);
    assert_eq!(page.phase.get_untracked(), 9);
}

#[wasm_bindgen_test]
async fn a_cancelled_finger_opens_nothing() {
    let page = mount();
    page.pointer("button", "pointerdown", 1, 0, 0);
    page.pointer("button", "pointermove", 1, -150, 0);
    page.pointer("button", "pointercancel", 1, -150, 0);
    assert_eq!(page.transform(), "");
    page.pointer("button", "pointerup", 1, -150, 0);
    assert_eq!(page.phase.get_untracked(), 5);
}

#[wasm_bindgen_test]
async fn a_field_keeps_its_fingers_and_keys() {
    let page = mount();
    leptos::task::tick().await;
    page.pointer("input", "pointerdown", 1, 0, 0);
    page.pointer("input", "pointermove", 1, -150, 0);
    page.pointer("input", "pointerup", 1, -150, 0);
    assert!(key(&page.one("input"), "ArrowRight"));
    assert_eq!(page.phase.get_untracked(), 5);
}

#[wasm_bindgen_test]
async fn arrow_keys_open_phases_until_the_pager_leaves() {
    let mut page = mount();
    leptos::task::tick().await;
    assert!(!key(&page.one("button"), "ArrowRight"));
    assert_eq!(page.phase.get_untracked(), 6);
    assert!(key(&page.one("button"), "ArrowDown"));
    assert_eq!(page.phase.get_untracked(), 6);
    page.mounted.take();
    assert!(key(&window(), "ArrowRight"));
    assert_eq!(page.phase.get_untracked(), 6);
}
