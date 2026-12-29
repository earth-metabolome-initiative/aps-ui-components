//! `SamplesSheet` in a browser, opening, closing and following its samples.
//! `wasm-bindgen-test` runs it in a browser.
#![cfg(target_arch = "wasm32")]

use std::time::Duration;

use aps_ui_components::components::{
    ContainerModel, Editor, SampleCard, SampleState, SampleTime, SampleTimeKind, SamplesSheet,
};
use leptos::{
    mount::mount_to,
    prelude::*,
    web_sys::{HtmlDialogElement, HtmlElement},
};
use rosetta_uuid::Uuid;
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

struct Page<Mounted> {
    mounted: Option<Mounted>,
    container: HtmlElement,
    samples: RwSignal<Vec<SampleCard<u8>>>,
    open: RwSignal<bool>,
    current: RwSignal<Option<u8>>,
}

impl<Mounted> Drop for Page<Mounted> {
    fn drop(&mut self) {
        self.mounted.take();
        self.container.remove();
    }
}

/// The container model `name`, told from the others by its first letter.
fn model(name: &str) -> ContainerModel {
    let id = u128::from(name.as_bytes()[0]);
    ContainerModel {
        key: (Uuid::from([0; 16]), Uuid::from(id.to_be_bytes())),
        name: name.to_owned(),
    }
}

fn sample(key: u8, container: &str) -> SampleCard<u8> {
    SampleCard {
        key,
        number: usize::from(key),
        name: "L. vulgare".to_owned(),
        container: model(container),
        state: SampleState::Untouched,
        time: None,
        people: vec![],
    }
}

/// Three samples in vials and tubes, with the button that opens their sheet.
fn mount() -> Page<impl Sized> {
    let samples = RwSignal::new(vec![sample(1, "Vials"), sample(2, "Tubes"), sample(3, "Vials")]);
    let open = RwSignal::new(false);
    let current = RwSignal::new(Some(3));
    let container: HtmlElement = document().create_element("div").unwrap().unchecked_into();
    document().body().unwrap().append_child(&container).unwrap();
    let mounted = mount_to(container.clone(), move || {
        view! {
            <button id="count" on:click=move |_| open.set(true)>"3"</button>
            <SamplesSheet
                samples
                open
                current
                picture=|_| ().into_any()
                on_open=move |key| current.set(Some(key))
                on_close=move |()| open.set(false)
            />
        }
    });
    Page { mounted: Some(mounted), container, samples, open, current }
}

impl<Mounted> Page<Mounted> {
    fn dialog(&self) -> HtmlDialogElement {
        self.container.query_selector("dialog").unwrap().unwrap().unchecked_into()
    }

    /// Opens the sheet as a tap on the count does.
    async fn show(&self) {
        let count: HtmlElement =
            self.container.query_selector("#count").unwrap().unwrap().unchecked_into();
        count.focus().unwrap();
        count.click();
        JsFuture::from(sleep(20)).await.unwrap();
        assert!(self.dialog().open());
    }

    /// Whether the sheet is closed and the focus back on the count.
    async fn left(&self) -> bool {
        JsFuture::from(sleep(20)).await.unwrap();
        let focus = document().active_element().map(|element| element.id());
        !self.dialog().open() && !self.open.get_untracked() && focus.as_deref() == Some("count")
    }

    fn texts(&self, selector: &str) -> Vec<String> {
        let found = self.container.query_selector_all(selector).unwrap();
        (0..found.length())
            .map(|index| found.item(index).unwrap().text_content().unwrap())
            .collect()
    }

    fn card(&self, number: u8) -> HtmlElement {
        self.container
            .query_selector(&format!("li button[aria-label^='Sample {number},']"))
            .unwrap()
            .unwrap()
            .unchecked_into()
    }
}

#[wasm_bindgen_test]
async fn the_sheet_draws_nothing_until_it_opens() {
    let page = mount();
    assert!(!page.dialog().open());
    assert!(page.texts("li").is_empty());
    page.show().await;
    assert_eq!(page.texts("h3"), ["Vials2", "Tubes1"]);
    assert_eq!(page.texts("li b"), ["1", "3", "2"]);
    let focus = document().active_element().unwrap();
    assert!(page.dialog().contains(Some(&focus)));
}

#[wasm_bindgen_test]
async fn a_tap_opens_the_sample_and_closes_the_sheet() {
    let page = mount();
    page.show().await;
    assert_eq!(page.card(3).get_attribute("aria-current").as_deref(), Some("true"));
    page.card(2).click();
    assert!(page.left().await);
    assert_eq!(page.current.get_untracked(), Some(2));
}

#[wasm_bindgen_test]
async fn the_outside_the_button_and_the_browser_close_it() {
    let page = mount();
    page.show().await;
    page.dialog().click();
    assert!(page.left().await);
    page.show().await;
    let close: HtmlElement =
        page.container.query_selector("[aria-label=Close]").unwrap().unwrap().unchecked_into();
    close.click();
    assert!(page.left().await);
    // Escape makes the browser close it by itself.
    page.show().await;
    page.dialog().close();
    assert!(page.left().await);
    assert_eq!(page.current.get_untracked(), Some(3));
}

#[wasm_bindgen_test]
async fn a_sample_changes_in_place_and_may_come_or_go() {
    let page = mount();
    page.show().await;
    let first = page.card(1);
    let minutes = |minutes| Duration::from_mins(minutes);
    page.samples.update(|samples| {
        samples[0].state = SampleState::Waiting;
        samples[0].time = Some(SampleTime {
            kind: SampleTimeKind::Limit,
            elapsed: minutes(33),
            length: minutes(30),
        });
        samples[0].people = vec![(Editor::User(Uuid::from([7; 16])), "Ada".to_owned())];
        samples[1].state = SampleState::Failed;
        samples.push(sample(4, "Vials"));
    });
    leptos::task::tick().await;
    assert!(first.is_same_node(Some(&page.card(1))));
    assert_eq!(
        first.get_attribute("aria-label").as_deref(),
        Some("Sample 1, L. vulgare, waiting, +3 min, Ada here"),
    );
    assert_eq!(page.texts("li b"), ["1", "3", "4", "2"]);
    // The last sample of the tubes moves, and its heading goes.
    page.samples.update(|samples| {
        samples[1].container = model("Vials");
        samples[1].state = SampleState::Done;
        samples.remove(2);
    });
    leptos::task::tick().await;
    assert_eq!(page.texts("h3"), ["Vials3"]);
    assert_eq!(page.texts("li b"), ["1", "2", "4"]);
    assert_eq!(
        page.card(2).get_attribute("aria-label").as_deref(),
        Some("Sample 2, L. vulgare, done"),
    );
    assert!(page.dialog().open());
}

#[wasm_bindgen_test]
async fn models_of_the_same_name_keep_their_own_shelves() {
    let page = mount();
    page.samples.update(|samples| samples[1].container.name = "Vials".to_owned());
    page.show().await;
    assert_eq!(page.texts("h3"), ["Vials2", "Vials1"]);
    assert_eq!(page.texts("li b"), ["1", "3", "2"]);
}
