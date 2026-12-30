//! `TemplateGraph` in a browser, drawing "Pizza night" of the snapshot that
//! `cargo xtask demo-snapshot examples/runner-demo/snapshot.sqlite` writes
//! with the vendored ELK, and answering taps and keys. `wasm-bindgen-test`
//! runs it in a browser.
#![cfg(target_arch = "wasm32")]

use std::{collections::BTreeMap, sync::Arc};

use aps::{aps_procedure_templates::ProcedureTemplateKey, procedure_templates};
use aps_ui_components::components::{ELK_SCRIPT, TemplateGraph};
use diesel::{Connection, ExpressionMethods, QueryDsl, RunQueryDsl, SqliteConnection};
use diesel_builders::LoadFirst;
use leptos::{mount::mount_to, prelude::*};
use procedure_template_visitor::ProcedureTemplateGraph;
use rosetta_uuid::Uuid;
use wasm_bindgen::{JsCast, prelude::wasm_bindgen};
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
use web_sys::{Element, HtmlElement, KeyboardEvent, KeyboardEventInit};

wasm_bindgen_test_configure!(run_in_browser);

/// The demo's snapshot.
const SNAPSHOT: &[u8] = include_bytes!("../examples/runner-demo/snapshot.sqlite");

/// How long the page may take to show what a test waits for.
const WITHIN_MILLISECONDS: f64 = 5_000.0;

#[wasm_bindgen(inline_js = r"
let real = null;
const held = [];
export function load_engine(source) {
    if (real === null) {
        new Function(source)();
        real = globalThis.ELK;
    }
    globalThis.ELK = real;
}
export function hold_layouts() {
    held.length = 0;
    globalThis.ELK = class {
        layout(graph) {
            return new Promise((resolve, reject) => held.push({ graph, resolve, reject }));
        }
    };
}
export function held_layouts() {
    return held.length;
}
export async function answer(index) {
    const request = held[index];
    request.resolve(await new real().layout(request.graph));
}
export function refuse(index, message) {
    held[index].reject(new Error(message));
}
export function sleep(milliseconds) {
    return new Promise(resolve => setTimeout(resolve, milliseconds));
}
")]
extern "C" {
    /// Defines `ELK` from `source`, `elk.bundled.js`, once, and lays out
    /// every later request with it.
    fn load_engine(source: &str);
    /// Holds every later layout request until [`answer`] or [`refuse`].
    fn hold_layouts();
    /// How many layout requests arrived since [`hold_layouts`].
    fn held_layouts() -> u32;
    /// Answers the held request `index` with ELK's layout.
    fn answer(index: u32) -> js_sys::Promise;
    /// Rejects the held request `index` with an error of `message`.
    fn refuse(index: u32, message: &str);
    /// Resolves after `milliseconds`.
    fn sleep(milliseconds: u32) -> js_sys::Promise;
}

/// "Pizza night" of [`SNAPSHOT`] and its key.
fn pizza_night() -> (Arc<ProcedureTemplateGraph>, ProcedureTemplateKey) {
    let mut conn = SqliteConnection::establish(":memory:").unwrap();
    conn.deserialize_readonly_database_from_buffer(SNAPSHOT).unwrap();
    let (namespace_id, id): (Uuid, Uuid) = procedure_templates::table
        .filter(procedure_templates::name.eq("Pizza night"))
        .select((procedure_templates::namespace_id, procedure_templates::id))
        .first(&mut conn)
        .unwrap();
    let template = <(procedure_templates::namespace_id, (procedure_templates::id,))>::load_first(
        (namespace_id, (id,)),
        &mut conn,
    )
    .unwrap();
    let graph = ProcedureTemplateGraph::new(&(template,), &mut conn).unwrap();
    (Arc::new(graph), ProcedureTemplateKey { namespace_id, id })
}

/// "Pizza night" drawn in a container of the page, which leaves the page
/// with it.
struct Page<Mounted> {
    /// Keeps the graph mounted.
    _mounted: Mounted,
    /// The container.
    container: HtmlElement,
}

impl<Mounted> Drop for Page<Mounted> {
    fn drop(&mut self) {
        self.container.remove();
    }
}

/// Mounts `TemplateGraph` of "Pizza night" in a new container of the page.
fn mount() -> Page<impl Sized> {
    let (graph, template) = pizza_night();
    let container: HtmlElement = document().create_element("div").unwrap().unchecked_into();
    document().body().unwrap().append_child(&container).unwrap();
    let mounted = mount_to(container.clone(), move || {
        view! { <TemplateGraph graph template model_names=Arc::new(BTreeMap::new()) /> }
    });
    Page { _mounted: mounted, container }
}

impl<Mounted> Page<Mounted> {
    /// The elements of the page matching `selector`.
    fn all(&self, selector: &str) -> Vec<Element> {
        let found = self.container.query_selector_all(selector).unwrap();
        (0..found.length()).filter_map(|index| found.item(index)?.dyn_into().ok()).collect()
    }

    /// The element of the page matching `selector`.
    fn one(&self, selector: &str) -> Option<HtmlElement> {
        self.container.query_selector(selector).unwrap().map(JsCast::unchecked_into)
    }

    /// Each card's step name and how deep its step is nested.
    fn cards(&self) -> Vec<(String, usize)> {
        self.all("article[data-step]")
            .iter()
            .map(|card| {
                let name = card
                    .query_selector("header .font-semibold")
                    .unwrap()
                    .and_then(|name| name.text_content())
                    .unwrap_or_default();
                let depth = card.get_attribute("data-step").unwrap_or_default().split('/').count();
                (name, depth)
            })
            .collect()
    }

    /// Whether a card of the drawn template names `name`.
    fn has_card(&self, name: &str, depth: usize) -> bool {
        self.cards().iter().any(|(card, at)| card == name && *at == depth)
    }

    /// The card of the drawn template naming `name`.
    fn card(&self, name: &str) -> HtmlElement {
        self.all("article[data-step]")
            .into_iter()
            .find(|card| {
                card.query_selector("header .font-semibold")
                    .unwrap()
                    .and_then(|heading| heading.text_content())
                    .is_some_and(|heading| heading == name)
            })
            .unwrap_or_else(|| panic!("a card names {name}"))
            .unchecked_into()
    }

    /// The labels of the buttons opening each expanded step full screen.
    fn frames(&self) -> Vec<String> {
        self.all("[data-expanded] > button:first-child")
            .iter()
            .filter_map(|button| button.get_attribute("aria-label"))
            .collect()
    }

    /// The text of the path to a template open full screen.
    fn trail(&self) -> Option<String> {
        self.one("nav[aria-label='Template path']").and_then(|trail| trail.text_content())
    }

    /// The text of the error shown.
    fn alert(&self) -> Option<String> {
        self.one("[role=alert]").and_then(|alert| alert.text_content())
    }

    /// Clicks the button labelled `label`.
    fn press(&self, label: &str) {
        self.one(&format!("button[aria-label='{label}']"))
            .unwrap_or_else(|| panic!("a button is labelled {label}"))
            .click();
    }

    /// Waits until `holds` of the page, for at most [`WITHIN_MILLISECONDS`].
    async fn until(&self, what: &str, holds: impl Fn(&Self) -> bool) {
        let performance = window().performance().unwrap();
        let deadline = performance.now() + WITHIN_MILLISECONDS;
        while !holds(self) {
            assert!(
                performance.now() < deadline,
                "{what} within {WITHIN_MILLISECONDS} ms, the page shows {:?}",
                self.container.inner_html()
            );
            JsFuture::from(sleep(10)).await.unwrap();
        }
    }
}

/// Waits until `count` layout requests are held.
async fn held(count: u32) {
    let performance = window().performance().unwrap();
    let deadline = performance.now() + WITHIN_MILLISECONDS;
    while held_layouts() < count {
        assert!(performance.now() < deadline, "{count} layout requests");
        JsFuture::from(sleep(10)).await.unwrap();
    }
}

/// Presses Enter on `element`.
fn press_enter(element: &HtmlElement) {
    let init = KeyboardEventInit::new();
    init.set_key("Enter");
    init.set_bubbles(true);
    let event = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    element.dispatch_event(&event).unwrap();
}

#[wasm_bindgen_test]
async fn a_tap_or_enter_expands_a_card_in_place_and_its_fold_button_draws_it_again() {
    load_engine(ELK_SCRIPT);
    let page = mount();
    page.until("the night's cards", |page| page.has_card("first pizza", 1)).await;
    page.card("first pizza").click();
    page.until("first pizza expanded", |page| page.frames() == ["Open first pizza full screen"])
        .await;
    assert!(page.has_card("prepare the dough", 2) && page.has_card("second pizza", 1));
    press_enter(&page.card("second pizza"));
    page.until("both pizzas expanded", |page| page.frames().len() == 2).await;
    page.press("Fold second pizza");
    page.until("second pizza folded", |page| page.has_card("second pizza", 1)).await;
    assert_eq!(page.frames(), ["Open first pizza full screen"]);
}

#[wasm_bindgen_test]
async fn an_expanded_header_opens_its_template_full_screen_and_the_path_leads_back() {
    load_engine(ELK_SCRIPT);
    let page = mount();
    page.until("the night's cards", |page| page.has_card("first pizza", 1)).await;
    page.card("first pizza").click();
    page.until("first pizza expanded", |page| !page.frames().is_empty()).await;
    page.press("Open first pizza full screen");
    page.until("first pizza full screen", |page| page.trail().is_some()).await;
    assert_eq!(page.trail().unwrap(), "Pizza night/first pizza");
    assert!(page.one(".fixed.inset-0").is_some(), "the template covers the screen");
    assert!(page.has_card("prepare the dough", 1) && !page.has_card("second pizza", 1));
    page.one("nav[aria-label='Template path'] button").unwrap().click();
    page.until("the night again", |page| page.trail().is_none()).await;
    assert_eq!(page.frames(), ["Open first pizza full screen"]);
}

#[wasm_bindgen_test]
async fn an_answer_to_an_older_request_never_replaces_a_newer_one() {
    load_engine(ELK_SCRIPT);
    hold_layouts();
    let page = mount();
    held(1).await;
    assert!(page.one("[role=status]").is_some(), "the graph shows it is being laid out");
    JsFuture::from(answer(0)).await.unwrap();
    page.until("the night's cards", |page| page.has_card("first pizza", 1)).await;
    page.card("first pizza").click();
    held(2).await;
    page.card("second pizza").click();
    held(3).await;
    JsFuture::from(answer(2)).await.unwrap();
    page.until("both pizzas expanded", |page| page.frames().len() == 2).await;
    JsFuture::from(answer(1)).await.unwrap();
    JsFuture::from(sleep(100)).await.unwrap();
    assert_eq!(page.frames().len(), 2, "the older answer replaced the newer drawing");
}

#[wasm_bindgen_test]
async fn a_refused_layout_shows_its_error_above_the_last_drawing_until_the_next_answer() {
    load_engine(ELK_SCRIPT);
    hold_layouts();
    let page = mount();
    held(1).await;
    JsFuture::from(answer(0)).await.unwrap();
    page.until("the night's cards", |page| page.has_card("first pizza", 1)).await;
    page.card("first pizza").click();
    held(2).await;
    refuse(1, "ELK gave up");
    page.until("the error", |page| page.alert().is_some()).await;
    assert_eq!(page.alert().unwrap(), "the layout engine refused the graph: ELK gave up");
    assert!(page.has_card("first pizza", 1), "the last drawing stays");
    page.card("second pizza").click();
    held(3).await;
    JsFuture::from(answer(2)).await.unwrap();
    page.until("both pizzas expanded", |page| page.frames().len() == 2).await;
    assert_eq!(page.alert(), None);
}

#[wasm_bindgen_test]
async fn a_refused_first_layout_shows_only_its_error() {
    load_engine(ELK_SCRIPT);
    hold_layouts();
    let page = mount();
    held(1).await;
    refuse(0, "ELK gave up");
    page.until("the error", |page| page.alert().is_some()).await;
    assert!(page.one("[role=status]").is_none() && page.cards().is_empty());
}
