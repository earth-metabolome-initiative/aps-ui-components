//! `RunOverview` in a browser, answering taps and changes of the run.
//! `wasm-bindgen-test` runs it in a browser.
#![cfg(target_arch = "wasm32")]

use aps_ui_components::{
    components::{Editor, Progress, RunOverview},
    overview::{Lane, OverviewStep, Row},
};
use leptos::{mount::mount_to, prelude::*, web_sys::HtmlElement};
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

fn step(key: &'static str, parent: Option<&'static str>, after: &[&'static str]) -> Step {
    OverviewStep {
        key,
        name: key.to_owned(),
        parent,
        after: after.to_vec(),
        lane: Lane::Main,
        row: Row::Own,
        choice: false,
        optional: false,
        progress: Progress::default(),
        people: vec![],
    }
}

/// Cutting, then the extraction, two steps with Ada at the second, beside a
/// weighing, then freezing.
fn run() -> Vec<Step> {
    let ada = (Editor::User(Uuid::from([7; 16])), "Ada".to_owned());
    vec![
        step("cut", None, &[]),
        Step {
            progress: Progress { untouched: 1, waiting: 3, done: 0, failed: 0 },
            ..step("extraction", None, &["cut"])
        },
        step("spin", Some("extraction"), &[]),
        Step { people: vec![ada], ..step("collect", Some("extraction"), &["spin"]) },
        step("freeze", None, &["extraction"]),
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

/// The overview of `steps` in a screen 400 by `height` pixels.
fn mount(steps: Vec<Step>, height: u32) -> Page<impl Sized> {
    let steps = RwSignal::new(steps);
    let open = RwSignal::new(Some("cut"));
    let container: HtmlElement = document().create_element("div").unwrap().unchecked_into();
    // The tests run without the stylesheet, so the utilities that place the
    // rows are given here.
    container.set_inner_html(
        "<style>.absolute{position:absolute}.relative{position:relative}.h-full{height:100%}.h-12{height:48px}.overflow-y-auto{overflow-y:auto}</style>",
    );
    container.set_attribute("style", &format!("width: 400px; height: {height}px")).unwrap();
    document().body().unwrap().append_child(&container).unwrap();
    let mounted = mount_to(container.clone(), move || {
        view! {
            <RunOverview
                steps
                open
                icon=|_| ().into_any()
                on_open=move |key| open.set(Some(key))
            />
        }
    });
    Page { mounted: Some(mounted), container, steps, open }
}

impl<Mounted> Page<Mounted> {
    /// The rows from the top, by the start of their label.
    fn rows(&self) -> Vec<String> {
        let buttons = self.container.query_selector_all("button").unwrap();
        let mut rows: Vec<_> = (0..buttons.length())
            .map(|index| buttons.item(index).unwrap().unchecked_into::<HtmlElement>())
            .map(|button| {
                let label = button.get_attribute("aria-label").unwrap();
                (button.offset_top(), label.split(',').next().unwrap().to_owned())
            })
            .collect();
        rows.sort();
        rows.into_iter().map(|(_, label)| label).collect()
    }

    fn row(&self, name: &str) -> HtmlElement {
        self.container
            .query_selector(&format!("button[aria-label^='{name}']"))
            .unwrap()
            .unwrap()
            .unchecked_into()
    }

    async fn tap(&self, name: &str) {
        self.row(name).click();
        leptos::task::tick().await;
    }
}

const FOLDED: [&str; 3] = ["cut", "extraction", "freeze"];
const UNFOLDED: [&str; 5] = ["cut", "extraction", "spin", "collect", "freeze"];

#[wasm_bindgen_test]
async fn a_tap_opens_a_step_and_folds_a_procedure() {
    let page = mount(run(), 800);
    leptos::task::tick().await;
    assert_eq!(page.rows(), FOLDED);
    page.tap("extraction").await;
    assert_eq!(page.rows(), UNFOLDED);
    assert_eq!(page.open.get_untracked(), Some("cut"));
    assert_eq!(page.row("extraction").get_attribute("aria-expanded").as_deref(), Some("true"));
    page.tap("collect").await;
    assert_eq!(page.open.get_untracked(), Some("collect"));
    assert_eq!(page.row("collect").get_attribute("aria-current").as_deref(), Some("step"));
    page.tap("extraction").await;
    assert_eq!(page.rows(), FOLDED);
}

#[wasm_bindgen_test]
async fn an_untouched_procedure_follows_the_open_step_and_a_folded_one_does_not() {
    let page = mount(run(), 800);
    page.open.set(Some("spin"));
    leptos::task::tick().await;
    assert_eq!(page.rows(), UNFOLDED);
    page.open.set(Some("freeze"));
    leptos::task::tick().await;
    assert_eq!(page.rows(), FOLDED);
    page.tap("extraction").await;
    page.tap("extraction").await;
    page.open.set(Some("spin"));
    leptos::task::tick().await;
    assert_eq!(page.rows(), FOLDED);
}

#[wasm_bindgen_test]
async fn a_folded_procedure_names_the_people_in_it() {
    let page = mount(run(), 800);
    leptos::task::tick().await;
    let label = |name| page.row(name).get_attribute("aria-label").unwrap();
    assert_eq!(label("extraction"), "extraction, 0 of 4 done, 3 waiting, Ada here");
    page.tap("extraction").await;
    assert_eq!(label("extraction"), "extraction, 0 of 4 done, 3 waiting");
    assert_eq!(label("collect"), "collect, Ada here");
}

#[wasm_bindgen_test]
async fn progress_changes_the_row_in_place_and_steps_come_and_go() {
    let page = mount(run(), 800);
    leptos::task::tick().await;
    let cut = page.row("cut");
    page.steps.update(|steps| {
        steps[0].progress = Progress { untouched: 0, waiting: 0, done: 2, failed: 0 };
        steps.insert(4, step("dry", None, &["extraction"]));
        steps.pop();
    });
    leptos::task::tick().await;
    assert_eq!(page.rows(), ["cut", "extraction", "dry"]);
    assert!(cut.is_same_node(Some(&page.row("cut"))));
    assert_eq!(cut.get_attribute("aria-label").as_deref(), Some("cut, 2 of 2 done"));
}

#[wasm_bindgen_test]
async fn the_open_step_comes_into_view_and_one_in_view_stays() {
    const NAMES: [&str; 12] = ["cut", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"];
    let steps = NAMES.iter().map(|name| step(name, None, &[])).collect();
    let page = mount(steps, 200);
    JsFuture::from(frames()).await.unwrap();
    let screen: HtmlElement =
        page.container.query_selector(".overflow-y-auto").unwrap().unwrap().unchecked_into();
    assert_eq!(screen.scroll_top(), 0);
    page.open.set(Some("b"));
    JsFuture::from(frames()).await.unwrap();
    assert_eq!(screen.scroll_top(), 0);
    page.open.set(Some("h"));
    JsFuture::from(frames()).await.unwrap();
    let middle = page.row("h").offset_top() + 24 - screen.scroll_top();
    assert!((95..=105).contains(&middle), "{middle}");
}
