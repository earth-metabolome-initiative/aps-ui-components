//! The cut of a leaf, drawn from the asset models of the snapshot.

use std::sync::Arc;

use aps_animations::scenes;
use aps_ui_components::{
    components::ScenePlayer,
    drawings::{SceneError, compose},
    keys::AssetModelKey,
};
use diesel::{Connection, SqliteConnection};
use leptos::prelude::*;
use svgoat::StandardScene;

use crate::Catalogue;

/// The plants a leaf can be cut from, the last one without a drawing.
const PLANTS: [&str; 2] = ["Oxeye daisy", "Plant without a drawing"];

/// The models the leaf is cut with, by the key of the scene each fills.
const TOOLS: [(&str, &str); 2] = [("wrap", "Coffee filter"), ("scissors", "Scissors")];

/// The icon of the kind of the step.
const HARVESTING: &str = include_str!("../../../icons/kinds/harvesting_procedure_templates.svg");

/// The scene of a leaf cut off a plant, which a button picks.
#[component]
pub(crate) fn Animation(catalogue: Arc<Catalogue>) -> impl IntoView {
    let plant = RwSignal::new(PLANTS[0]);
    let buttons = PLANTS.map(|name| {
        let pressed = move || plant.get() == name;
        view! {
            <button
                type="button"
                class="button"
                class:border-accent=pressed
                aria-pressed=move || pressed().to_string()
                on:click=move |_| plant.set(name)
            >
                {name}
            </button>
        }
    });
    let scene = Memo::new_with_compare(
        move |_| composed(&catalogue, plant.get()).map(Arc::new),
        |_, _| true,
    );
    let shown = move || {
        match scene.get() {
            Err(error) => {
                view! { <p role="alert" class="text-sm text-situation-aborted">{error.to_string()}</p> }
                    .into_any()
            }
            Ok(composed) => {
                let milliseconds = format!("{:.0} ms", composed.milliseconds);
                let scene = composed.scene.clone();
                view! {
                    <div class="w-full max-w-md">
                        <ScenePlayer
                            scene=Signal::stored(scene)
                            name="a leaf is cut off the plant"
                            icon=|| view! { <span class="icon size-24 [&_svg]:size-full" inner_html=HARVESTING></span> }
                        />
                    </div>
                    <p class="text-sm text-muted">"Read and composed in " {milliseconds}</p>
                }
                .into_any()
            }
        }
    };
    view! {
        <h1 class="text-lg font-semibold">"Cut a leaf"</h1>
        <p class="text-sm text-muted">"Tap the animation to pause it, and again to go on."</p>
        <nav aria-label="Plants" class="flex flex-wrap gap-2">{buttons}</nav>
        {shown}
    }
}

/// A scene and the time it took.
struct Composed {
    /// The scene.
    scene: Result<Arc<StandardScene>, Arc<SceneError>>,
    /// The milliseconds to read its drawings and compose it.
    milliseconds: f64,
}

/// Composes the cut of a leaf off the model named `plant`.
///
/// # Errors
/// When the snapshot cannot be opened or lacks a model.
fn composed(catalogue: &Catalogue, plant: &str) -> Result<Composed, Arc<str>> {
    let mut connection = open(catalogue)?;
    let models = TOOLS
        .into_iter()
        .chain([("source", plant)])
        .map(|(key, name)| Ok((key, model(catalogue, name)?)))
        .collect::<Result<Vec<_>, String>>()?;
    let started = js_sys::Date::now();
    let scene = compose(&mut connection, &models, scenes::leaf_cut_scissors);
    Ok(Composed {
        scene: scene.map(Arc::new).map_err(Arc::new),
        milliseconds: js_sys::Date::now() - started,
    })
}

/// Opens the snapshot.
///
/// # Errors
/// When it is no database.
pub(crate) fn open(catalogue: &Catalogue) -> Result<SqliteConnection, String> {
    let mut connection =
        SqliteConnection::establish(":memory:").map_err(|error| error.to_string())?;
    connection
        .deserialize_readonly_database_from_buffer(&catalogue.snapshot)
        .map_err(|error| error.to_string())?;
    Ok(connection)
}

/// The key of the asset model `name`.
///
/// # Errors
/// When the snapshot lacks it.
pub(crate) fn model(catalogue: &Catalogue, name: &str) -> Result<AssetModelKey, String> {
    catalogue
        .model_names
        .iter()
        .find_map(|(key, known)| (known == name).then_some(*key))
        .ok_or_else(|| format!("the snapshot lacks {name}"))
}
