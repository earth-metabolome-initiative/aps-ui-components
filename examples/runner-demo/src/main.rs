//! The demo of `aps-ui-components` Luca drives in the browser. Its first
//! screen lists the templates of a read-only SQLite snapshot, which
//! `cargo xtask demo-snapshot` writes, and shows the picked one in
//! `TemplateGraph` (D18 of `plans/template-graph.md`). Its second screen is
//! the example run of [`run`], its third the scene of [`animation`] and its
//! fourth that of [`laboratory`]. `trunk
//! serve` in this directory builds it and serves it on every address of the
//! machine.

mod animation;
mod laboratory;
mod run;

use std::{collections::BTreeMap, sync::Arc};

use aps::{asset_models, procedure_templates};
use aps_ui_components::{
    components::TemplateGraph,
    keys::{AssetModelKey, ProcedureTemplateKey},
    lab::Browser,
    scenes::{Scenes, Studio},
    worker::is_worker,
};
use diesel::{Connection, ExpressionMethods, QueryDsl, QueryResult, RunQueryDsl, SqliteConnection};
use diesel_builders::LoadFirst;
use leptos::prelude::*;
use procedure_template_visitor::ProcedureTemplateGraph;
use rosetta_uuid::Uuid;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

/// Where the page fetches the snapshot from, beside itself.
const SNAPSHOT: &str = "snapshot.sqlite";

/// How long the page waits for the snapshot.
const FETCH_WITHIN_MILLISECONDS: u32 = 10_000;

fn main() {
    console_error_panic_hook::set_once();
    if is_worker() {
        return;
    }
    leptos::mount::mount_to_body(Demo);
}

/// A template of the snapshot.
struct Template {
    /// Its name.
    name: String,
    /// Its key.
    key: ProcedureTemplateKey,
    /// It and every template its steps run.
    graph: Arc<ProcedureTemplateGraph>,
}

/// What the snapshot holds.
struct Catalogue {
    /// Every template but the drafts, by name.
    templates: Vec<Template>,
    /// The name of every asset model.
    model_names: Arc<BTreeMap<AssetModelKey, String>>,
    /// The snapshot itself.
    snapshot: Arc<[u8]>,
}

/// The scenes the screens share.
type Shared = Scenes<Browser, Studio>;

/// A screen of the demo.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    /// The templates.
    Templates,
    /// The example run.
    Run,
    /// The animation.
    Animation,
    /// The animation that needs a computation first.
    Laboratory,
}

impl Screen {
    /// Every screen, in the order of their buttons.
    const ALL: [Self; 4] = [Self::Templates, Self::Run, Self::Animation, Self::Laboratory];

    /// What its button says.
    const fn name(self) -> &'static str {
        match self {
            Self::Templates => "Procedure templates",
            Self::Run => "Example run",
            Self::Animation => "Animation",
            Self::Laboratory => "Lab animation",
        }
    }
}

/// The demo's page, listing the templates once the snapshot is loaded.
#[component]
fn Demo() -> impl IntoView {
    let catalogue = LocalResource::new(|| {
        async {
            let bytes = fetch_snapshot().await?;
            load(&bytes).map(Arc::new).map_err(|error| format!("reading {SNAPSHOT}: {error}"))
        }
    });
    let screen = RwSignal::new(Screen::Templates);
    let scenes = Scenes::new(&laboratory::module());
    let stored = move || {
        match catalogue.get() {
            None => {
                view! { <p role="status" class="text-sm text-muted">"Loading the database"</p> }
                    .into_any()
            }
            Some(Err(error)) => {
                view! { <p role="alert" class="text-sm text-situation-aborted">{error}</p> }
                    .into_any()
            }
            Some(Ok(catalogue)) if screen.get() == Screen::Animation => {
                view! { <animation::Animation catalogue scenes=scenes.clone() /> }.into_any()
            }
            Some(Ok(catalogue)) if screen.get() == Screen::Laboratory => {
                view! { <laboratory::Laboratory catalogue scenes=scenes.clone() /> }.into_any()
            }
            Some(Ok(catalogue)) => view! { <Explorer catalogue /> }.into_any(),
        }
    };
    view! {
        <main class="flex min-h-screen flex-col gap-4 bg-surface p-4 text-text">
            <nav aria-label="Screens" class="flex flex-wrap gap-2">
                {Screen::ALL
                    .map(|shown| {
                        view! {
                            <button
                                type="button"
                                class="button"
                                class:border-accent=move || screen.get() == shown
                                aria-pressed=move || (screen.get() == shown).to_string()
                                on:click=move |_| screen.set(shown)
                            >
                                {shown.name()}
                            </button>
                        }
                    })
                    .collect_view()}
            </nav>
            {move || if screen.get() == Screen::Run { view! { <run::Run /> }.into_any() } else { stored().into_any() }}
        </main>
    }
}

/// The templates of `catalogue` as buttons, and the picked one's graph.
#[component]
fn Explorer(catalogue: Arc<Catalogue>) -> impl IntoView {
    let picked = RwSignal::new(None::<usize>);
    let buttons = catalogue
        .templates
        .iter()
        .enumerate()
        .map(|(index, template)| {
            let pressed = move || picked.get() == Some(index);
            view! {
                <button
                    type="button"
                    class="min-h-12 rounded-md border px-3 text-sm"
                    class:border-accent=pressed
                    class:border-border=move || !pressed()
                    aria-pressed=move || pressed().to_string()
                    on:click=move |_| picked.set(Some(index))
                >
                    {template.name.clone()}
                </button>
            }
        })
        .collect_view();
    let shown = move || {
        match picked.get() {
            None => {
                view! { <p class="text-sm text-muted">"Pick a template to see its steps."</p> }
                    .into_any()
            }
            Some(index) => {
                let template = &catalogue.templates[index];
                view! {
                    <TemplateGraph
                        graph=Arc::clone(&template.graph)
                        template=template.key
                        model_names=Arc::clone(&catalogue.model_names)
                    />
                }
                .into_any()
            }
        }
    };
    view! {
        <nav aria-label="Templates" class="flex flex-wrap gap-2">{buttons}</nav>
        {shown}
    }
}

/// The snapshot's bytes, fetched within [`FETCH_WITHIN_MILLISECONDS`].
async fn fetch_snapshot() -> Result<Vec<u8>, String> {
    let window = web_sys::window().ok_or("the page has no window")?;
    let init = web_sys::RequestInit::new();
    init.set_signal(Some(&web_sys::AbortSignal::timeout_with_u32(FETCH_WITHIN_MILLISECONDS)));
    let response = JsFuture::from(window.fetch_with_str_and_init(SNAPSHOT, &init))
        .await
        .map_err(|error| format!("fetching {SNAPSHOT}: {}", describe(&error)))?;
    let response: web_sys::Response = response
        .dyn_into()
        .map_err(|error| format!("fetching {SNAPSHOT}: {}", describe(&error)))?;
    if !response.ok() {
        return Err(format!("fetching {SNAPSHOT} answered {}", response.status()));
    }
    let body = response.array_buffer().map_err(|error| describe(&error))?;
    let body = JsFuture::from(body)
        .await
        .map_err(|error| format!("reading {SNAPSHOT}: {}", describe(&error)))?;
    Ok(js_sys::Uint8Array::new(&body).to_vec())
}

/// The message of a JavaScript error or value.
fn describe(error: &JsValue) -> String {
    js_sys::Reflect::get(error, &JsValue::from_str("message"))
        .ok()
        .and_then(|message| message.as_string())
        .or_else(|| error.as_string())
        .unwrap_or_else(|| format!("{error:?}"))
}

/// The templates and asset models of the SQLite database `bytes`.
///
/// # Errors
///
/// When `bytes` is not a SQLite database holding the relations
/// `cargo xtask demo-snapshot` copies.
fn load(bytes: &[u8]) -> Result<Catalogue, String> {
    let mut conn = SqliteConnection::establish(":memory:").map_err(|error| error.to_string())?;
    read(bytes, &mut conn).map_err(|error| error.to_string())
}

/// The templates and asset models of `bytes`, read through `conn`.
fn read(bytes: &[u8], conn: &mut SqliteConnection) -> QueryResult<Catalogue> {
    conn.deserialize_readonly_database_from_buffer(bytes)?;
    let rows: Vec<(Uuid, Uuid, String)> = procedure_templates::table
        .filter(procedure_templates::state_id.ne("draft"))
        .order((procedure_templates::name, procedure_templates::id))
        .select((
            procedure_templates::namespace_id,
            procedure_templates::id,
            procedure_templates::name,
        ))
        .load(conn)?;
    let templates = rows
        .into_iter()
        .map(|(namespace_id, id, name)| {
            let template =
                <(procedure_templates::namespace_id, (procedure_templates::id,))>::load_first(
                    (namespace_id, (id,)),
                    conn,
                )?;
            let graph = ProcedureTemplateGraph::new(&(template,), conn)?;
            Ok(Template {
                name,
                key: ProcedureTemplateKey { namespace_id, id },
                graph: Arc::new(graph),
            })
        })
        .collect::<QueryResult<Vec<_>>>()?;
    let models: Vec<(Uuid, Uuid, String)> = asset_models::table
        .select((asset_models::namespace_id, asset_models::id, asset_models::name))
        .load(conn)?;
    let model_names = models
        .into_iter()
        .map(|(namespace_id, id, name)| (AssetModelKey { namespace_id, id }, name))
        .collect();
    Ok(Catalogue { templates, model_names: Arc::new(model_names), snapshot: bytes.into() })
}
