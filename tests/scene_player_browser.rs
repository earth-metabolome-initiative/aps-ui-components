//! `ScenePlayer` in a browser, over the demo's snapshot.
//! `wasm-bindgen-test` runs it in a browser.
#![cfg(target_arch = "wasm32")]

use std::sync::Arc;

use aps::asset_models;
use aps_animations::scenes::StageScene;
use aps_ui_components::{
    components::ScenePlayer,
    drawings::{Rows, SceneError},
    keys::AssetModelKey,
    scenes::{Job, Shown},
};
use diesel::{Connection, ExpressionMethods, QueryDsl, RunQueryDsl, SqliteConnection};
use leptos::{mount::mount_to, prelude::*, task::tick, web_sys::HtmlElement};
use rosetta_uuid::Uuid;
use wasm_bindgen::{JsCast, prelude::wasm_bindgen};
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

/// The database `cargo xtask demo-snapshot` writes.
const SNAPSHOT: &[u8] = include_bytes!("../examples/runner-demo/snapshot.sqlite");

/// The style of a paused scene, which the application takes from
/// `style/theme.css`.
const STYLE: &str = "<style>.scene-paused * { animation-play-state: paused !important }</style>";

#[wasm_bindgen(inline_js = r"
export function running(element) {
    return element.getAnimations({ subtree: true }).filter(animation => animation.playState === 'running').length;
}
export function lines_paused(element) {
    return element.querySelector('svg').animationsPaused();
}
")]
extern "C" {
    /// How many CSS animations run in `element`.
    fn running(element: &HtmlElement) -> u32;
    /// Whether the SMIL animations of the scene in `element` are paused.
    fn lines_paused(element: &HtmlElement) -> bool;
}

/// The cut of a leaf off the model `plant` of the snapshot.
fn cut(plant: &str) -> Shown {
    let mut connection = SqliteConnection::establish(":memory:").unwrap();
    connection.deserialize_readonly_database_from_buffer(SNAPSHOT).unwrap();
    let models = [("source", plant), ("wrap", "Coffee filter"), ("scissors", "Scissors")];
    let models = models.map(|(key, name)| {
        let (namespace_id, id): (Uuid, Uuid) = asset_models::table
            .filter(asset_models::name.eq(name))
            .select((asset_models::namespace_id, asset_models::id))
            .first(&mut connection)
            .unwrap();
        (key, AssetModelKey { namespace_id, id })
    });
    let rows = Arc::new(Rows::read(&mut connection, &models).unwrap());
    let job = Job::Stage { scene: StageScene::LeafCutScissors, rows };
    job.compose().map_err(|why| Arc::new(SceneError::Scene(why)))
}

#[wasm_bindgen_test]
async fn a_tap_pauses_a_scene_and_another_resumes_it() {
    let container: HtmlElement = document().create_element("div").unwrap().unchecked_into();
    document().body().unwrap().append_child(&container).unwrap();
    let scene = RwSignal::new(cut("Plant without a drawing"));
    let mounted = mount_to(container.clone(), move || {
        view! {
            <div inner_html=STYLE></div>
            <ScenePlayer scene name="a cut" icon=|| view! { <i>"icon"</i> } />
        }
    });
    tick().await;
    assert!(container.query_selector("button").unwrap().is_none());

    // The player follows its scene, here to a plant that has a drawing.
    scene.set(cut("Oxeye daisy"));
    tick().await;
    let button: HtmlElement = container.query_selector("button").unwrap().unwrap().unchecked_into();
    assert_eq!(button.get_attribute("aria-label").as_deref(), Some("Pause the animation, a cut"));
    assert!(running(&container) > 0);
    assert!(!lines_paused(&container));

    button.click();
    tick().await;
    assert_eq!(button.get_attribute("aria-label").as_deref(), Some("Resume the animation, a cut"));
    assert_eq!(running(&container), 0);
    assert!(lines_paused(&container));

    button.click();
    tick().await;
    assert!(running(&container) > 0);
    assert!(!lines_paused(&container));

    // And back to the one that lacks it.
    scene.set(cut("Plant without a drawing"));
    tick().await;
    assert!(container.query_selector("button").unwrap().is_none());
    let icon = container.query_selector("[role=img]").unwrap().unwrap();
    assert_eq!(icon.get_attribute("aria-label").as_deref(), Some("a cut"));
    assert_eq!(icon.text_content().as_deref(), Some("icon"));
    drop(mounted);
    container.remove();
}
