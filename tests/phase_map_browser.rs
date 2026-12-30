//! `PhaseMap` in a browser, answering taps, scrolls and changes of the run.
//! `wasm-bindgen-test` runs it in a browser.
#![cfg(target_arch = "wasm32")]

use aps_ui_components::{
    components::{Editor, PhaseMap, Progress},
    overview::{Lane, OverviewStep, Row},
};
use leptos::{
    mount::mount_to,
    prelude::*,
    web_sys::{Event, HtmlElement},
};
use rosetta_uuid::Uuid;
use wasm_bindgen::{JsCast, prelude::wasm_bindgen};
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen(inline_js = r"
export function frames() {
    return new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
}
")]
extern "C" {
    /// Resolves once the browser has drawn.
    fn frames() -> js_sys::Promise;
}

type Step = OverviewStep<&'static str>;

fn step(key: &'static str, after: &[&'static str]) -> Step {
    OverviewStep {
        key,
        name: key.to_owned(),
        parent: None,
        after: after.to_vec(),
        lane: Lane::Main,
        row: Row::Own,
        choice: false,
        optional: false,
        progress: Progress::default(),
        people: vec![],
    }
}

/// Cutting, then an extraction of two steps with a sample and Ada at the
/// second, beside a choice of weighing, then freezing.
fn run() -> Vec<Step> {
    let inside = |step| Step { parent: Some("extraction"), ..step };
    let ada = (Editor::User(Uuid::from([7; 16])), "Ada".to_owned());
    vec![
        step("cut", &[]),
        Step { choice: true, ..step("extraction", &["cut"]) },
        inside(step("spin", &[])),
        inside(Step {
            progress: Progress { untouched: 0, waiting: 1, done: 0, failed: 0 },
            people: vec![ada],
            ..step("collect", &["spin"])
        }),
        Step { choice: true, lane: Lane::Side, row: Row::Shared, ..step("weigh", &["cut"]) },
        step("freeze", &["extraction", "weigh"]),
    ]
}

struct Page<Mounted> {
    mounted: Option<Mounted>,
    container: HtmlElement,
    steps: RwSignal<Vec<Step>>,
    open: RwSignal<Option<&'static str>>,
}

impl<Mounted> Drop for Page<Mounted> {
    fn drop(&mut self) {
        self.mounted.take();
        self.container.remove();
    }
}

/// The tabs of `steps` at the first one, in a screen `width` pixels wide.
async fn mount(steps: Vec<Step>, width: u32) -> Page<impl Sized> {
    let open = RwSignal::new(Some(steps[0].key));
    let steps = RwSignal::new(steps);
    let container: HtmlElement = document().create_element("div").unwrap().unchecked_into();
    // The tests run without the stylesheet, so the utilities that place the
    // tabs are given here.
    container.set_inner_html(
        "<style>.absolute{position:absolute}.relative{position:relative}.size-12{width:48px;height:48px}.overflow-x-auto{overflow-x:auto}</style>",
    );
    container.set_attribute("style", &format!("width: {width}px")).unwrap();
    document().body().unwrap().append_child(&container).unwrap();
    let mounted = mount_to(container.clone(), move || {
        view! {
            <PhaseMap
                steps
                open
                icon=|_| ().into_any()
                on_open=move |key| open.set(Some(key))
            />
        }
    });
    settled().await;
    Page { mounted: Some(mounted), container, steps, open }
}

/// Resolves once the tabs have followed a change.
async fn settled() {
    leptos::task::tick().await;
    JsFuture::from(frames()).await.unwrap();
}

impl<Mounted> Page<Mounted> {
    /// The labels of the tabs, up to their first comma.
    fn tabs(&self) -> Vec<String> {
        let buttons = self.container.query_selector_all("button").unwrap();
        (0..buttons.length())
            .map(|index| buttons.item(index).unwrap().unchecked_into::<HtmlElement>())
            .map(|button| button.get_attribute("aria-label").unwrap())
            .map(|label| label.split(',').next().unwrap().to_owned())
            .collect()
    }

    fn tab(&self, name: &str) -> HtmlElement {
        self.container
            .query_selector(&format!("button[aria-label^='{name}']"))
            .unwrap()
            .unwrap()
            .unchecked_into()
    }

    fn screen(&self) -> HtmlElement {
        self.container.query_selector("nav").unwrap().unwrap().unchecked_into()
    }

    /// How many pixels the middle of the tab `name` lies from that of the
    /// screen.
    fn off(&self, name: &str) -> i32 {
        let place: HtmlElement = self.tab(name).parent_element().unwrap().unchecked_into();
        let screen = self.screen();
        (place.offset_left() + 24 - screen.scroll_left() - screen.client_width() / 2).abs()
    }
}

/// Twelve steps after each other, wider than a screen of 300 pixels.
fn long() -> Vec<Step> {
    ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"].map(|key| step(key, &[])).into()
}

#[wasm_bindgen_test]
async fn a_tap_opens_a_step_or_the_waiting_one_of_a_procedure() {
    let page = mount(run(), 600).await;
    assert_eq!(page.tabs(), ["cut", "extraction", "weigh", "freeze"]);
    let label = page.tab("extraction").get_attribute("aria-label").unwrap();
    assert_eq!(label, "extraction, Ada here");
    page.tab("extraction").click();
    settled().await;
    assert_eq!(page.open.get_untracked(), Some("collect"));
    assert_eq!(page.tab("collect").get_attribute("aria-current").as_deref(), Some("step"));
    let mut tabs = page.tabs();
    tabs.sort();
    assert_eq!(tabs, ["collect", "cut", "freeze", "spin", "weigh"]);
    assert!(page.container.query_selector("[data-outline]").unwrap().is_some());
    page.tab("freeze").click();
    settled().await;
    assert_eq!(page.tabs().len(), 4);
    assert!(page.container.query_selector("[data-outline]").unwrap().is_none());
}

#[wasm_bindgen_test]
async fn a_choice_takes_its_other_lane_away_and_the_page_below_stays() {
    let page = mount(run(), 600).await;
    let below = page.screen().offset_height();
    page.open.set(Some("weigh"));
    settled().await;
    page.steps.update(|steps| steps.retain(|step| step.key != "weigh"));
    settled().await;
    let mut tabs = page.tabs();
    tabs.sort();
    assert_eq!(tabs, ["cut", "extraction", "freeze"]);
    assert_eq!(page.screen().offset_height(), below);
    assert!(page.container.query_selector("[aria-current]").unwrap().is_none());
}

#[wasm_bindgen_test]
async fn the_open_tab_goes_to_the_middle_and_progress_leaves_the_tabs_where_they_are() {
    let page = mount(long(), 300).await;
    assert_eq!(page.screen().scroll_left(), 0);
    page.open.set(Some("f"));
    settled().await;
    assert!(page.off("f") <= 1, "{}", page.off("f"));
    let last = page.tab("l");
    page.screen().set_scroll_left(0);
    page.steps.update(|steps| steps[11].progress.done = 2);
    settled().await;
    assert_eq!(page.screen().scroll_left(), 0);
    assert!(last.is_same_node(Some(&page.tab("l"))));
    assert_eq!(last.get_attribute("aria-label").as_deref(), Some("l, 2 of 2 done"));
}

#[wasm_bindgen_test]
async fn a_turned_screen_brings_the_open_tab_back_to_the_middle() {
    let page = mount(long(), 300).await;
    page.open.set(Some("f"));
    settled().await;
    page.container.set_attribute("style", "width: 200px").unwrap();
    window().dispatch_event(&Event::new("resize").unwrap()).unwrap();
    settled().await;
    assert!(page.off("f") <= 1, "{}", page.off("f"));
}
