//! The detail photo and the cut of a leaf, drawn from the asset models of the
//! snapshot.

use std::sync::Arc;

use aps_animations::scenes::StageScene;
use aps_ui_components::{
    components::ScenePlayer,
    drawings::{DrawingsError, Rows, SceneError},
    keys::AssetModelKey,
    worker::JobError,
};
use diesel::{Connection, SqliteConnection};
use leptos::prelude::*;

use crate::{Catalogue, Shared};

/// The plants a leaf can be cut from, the last one without a drawing.
const PLANTS: [&str; 2] = ["Oxeye daisy", "Plant without a drawing"];

/// The models the leaf is cut with, by the key of the scene each fills.
const TOOLS: [(&str, &str); 2] = [("wrap", "Coffee filter"), ("scissors", "Scissors")];

/// The scenes, each with its title, what it shows and the icon of the kind of
/// its step.
const SCENES: [(StageScene, &str, &str, &str); 2] = [
    (
        StageScene::DetailPhotoLeaf,
        "Photograph a leaf",
        "a leaf of the plant is photographed from close by",
        include_str!("../../../icons/kinds/photograph_procedure_templates.svg"),
    ),
    (
        StageScene::LeafCutScissors,
        "Cut a leaf",
        "a leaf is cut off the plant",
        include_str!("../../../icons/kinds/harvesting_procedure_templates.svg"),
    ),
];

/// The scenes of a leaf photographed on a plant and cut off it, which a button
/// picks.
#[component]
#[expect(clippy::needless_pass_by_value, reason = "a component owns what it is given")]
pub(crate) fn Animation(catalogue: Arc<Catalogue>, scenes: Shared) -> impl IntoView {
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
    let rows = Memo::new_with_compare(
        move |_| read(&catalogue, plant.get()).map(Arc::new).map_err(Arc::new),
        |_, _| true,
    );
    let players = SCENES.map(|(played, title, name, icon)| {
        let scene = scenes.stage(rows.into(), Signal::stored(played));
        let failure = move || {
            scene.get().err().filter(|error| !error.is_pending()).map(|error| {
                view! { <p role="status" class="text-sm text-muted">{error.to_string()}</p> }
            })
        };
        view! {
            <h2 class="font-semibold">{title}</h2>
            <div class="w-full max-w-md">
                <ScenePlayer
                    scene
                    name
                    icon=move || view! { <span class="icon size-24 [&_svg]:size-full" inner_html=icon></span> }
                />
            </div>
            {failure}
        }
    });
    view! {
        <h1 class="text-lg font-semibold">"Collect a leaf"</h1>
        <p class="text-sm text-muted">"Tap an animation to pause it, and again to go on."</p>
        <nav aria-label="Plants" class="flex flex-wrap gap-2">{buttons}</nav>
        {players}
    }
}

/// Reads what the scenes of a leaf of the model named `plant` show.
///
/// # Errors
/// When the snapshot cannot be opened or lacks a model.
fn read(catalogue: &Catalogue, plant: &str) -> Result<Rows, SceneError> {
    let missing = |why| SceneError::Scene(JobError::Refused(why));
    let mut connection = open(catalogue).map_err(missing)?;
    let models = TOOLS
        .into_iter()
        .chain([("source", plant)])
        .map(|(key, name)| Ok((key, model(catalogue, name)?)))
        .collect::<Result<Vec<_>, String>>()
        .map_err(missing)?;
    Ok(Rows::read(&mut connection, &models).map_err(DrawingsError::from)?)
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
