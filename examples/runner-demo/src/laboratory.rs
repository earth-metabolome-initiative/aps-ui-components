//! The balls dropped into a vial with a sample, whose resting places the page
//! computes in a worker.

use std::{sync::Arc, time::Duration};

use aps::drawings;
use aps_animations::scenes;
use aps_ui_components::{
    components::ScenePlayer,
    drawings::SceneError,
    keys::{AssetModelKey, OrganizationKey},
    lab::{Browser, LabDrawings, LabModels, LabPoses},
};
use diesel::{QueryDsl, RunQueryDsl};
use leptos::prelude::*;
use rosetta_uuid::Uuid;
use wasm_bindgen::JsCast;

use crate::{
    Catalogue,
    animation::{model, open},
};

/// The samples a vial can hold.
const SAMPLES: [&str; 2] = ["Leaf", "Insect"];

/// The icon of the kind of the step.
const MILLING: &str = include_str!("../../../icons/kinds/ball_mill_procedure_templates.svg");

/// Returns the URL of the JavaScript module of the page, which Trunk names
/// after its contents.
pub(crate) fn module() -> String {
    document()
        .query_selector("link[rel=modulepreload]")
        .ok()
        .flatten()
        .and_then(|link| link.dyn_into::<web_sys::HtmlLinkElement>().ok())
        .map_or_else(String::new, |link| link.href())
}

/// The scene of the balls that drop onto a sample, which a button picks, and
/// how long it took to show.
#[component]
pub(crate) fn Laboratory(catalogue: Arc<Catalogue>, poses: LabPoses<Browser>) -> impl IntoView {
    let sample = RwSignal::new(SAMPLES[0]);
    let buttons = SAMPLES.map(|name| {
        let pressed = move || sample.get() == name;
        view! {
            <button
                type="button"
                class="button"
                class:border-accent=pressed
                aria-pressed=move || pressed().to_string()
                on:click=move |_| sample.set(name)
            >
                {name}
            </button>
        }
    });
    let lab = Memo::new_with_compare(
        move |_| read(&catalogue, sample.get()).map(Arc::new).map_err(Arc::new),
        |_, _| true,
    );
    // Nobody answers a request here, since the page has no server.
    let scene =
        poses.scene(lab.into(), Signal::stored(false), Callback::new(|_| ()), scenes::balls_drop);

    let waits = Memo::new(
        move |_| matches!(scene.get(), Err(error) if matches!(*error, SceneError::Computing)),
    );
    let started = RwSignal::new(js_sys::Date::now());
    let now = RwSignal::new(js_sys::Date::now());
    Effect::new(move || {
        sample.track();
        started.set(js_sys::Date::now());
        now.set(js_sys::Date::now());
    });
    let ticks = set_interval_with_handle(
        move || {
            if waits.get_untracked() {
                now.set(js_sys::Date::now());
            }
        },
        Duration::from_secs(1),
    );
    on_cleanup(move || {
        if let Ok(ticks) = ticks {
            ticks.clear();
        }
    });
    let seconds = move || format!("{:.0} s", (now.get() - started.get()).max(0.0) / 1000.0);
    let state = move || {
        match scene.get() {
            Ok(_) => format!("Shown after {}", seconds()),
            Err(error) if matches!(*error, SceneError::Computing) => {
                format!("Computing where the balls come to rest, {}", seconds())
            }
            Err(error) => error.to_string(),
        }
    };
    let forget = move |_| {
        poses.forget();
        // The page that opens again computes anew.
        let _ = window().location().reload();
    };
    view! {
        <h1 class="text-lg font-semibold">"Drop the balls into the vial"</h1>
        <p class="text-sm text-muted">
            "The first time, the page computes where the balls come to rest, which takes about a minute. It keeps the result, also after a reload."
        </p>
        <nav aria-label="Samples" class="flex flex-wrap gap-2">{buttons}</nav>
        <div class="w-full max-w-md">
            <ScenePlayer
                scene
                name="balls drop into a vial"
                icon=|| view! { <span class="icon size-24 [&_svg]:size-full" inner_html=MILLING></span> }
            />
        </div>
        <p role="status" class="text-sm text-muted">{state}</p>
        <button type="button" class="button self-start" on:click=forget>"Delete the results and start again"</button>
    }
}

/// Reads what the scene shows with the sample named `sample`.
///
/// # Errors
/// As [`LabDrawings::read`] says, or when the snapshot lacks a model.
fn read(catalogue: &Catalogue, sample: &str) -> Result<LabDrawings, SceneError> {
    let missing = SceneError::Poses;
    let mut connection = open(catalogue).map_err(missing)?;
    let (namespace_id, id): (Uuid, Uuid) = drawings::table
        .select((drawings::organization_namespace_id, drawings::organization_id))
        .first(&mut connection)
        .map_err(|error| missing(error.to_string()))?;
    let named = |name: &str| -> Result<AssetModelKey, SceneError> {
        model(catalogue, name).map_err(missing)
    };
    let models = LabModels {
        balls: named("Steel balls")?,
        centrifuge: named("Centrifuge")?,
        dispenser: named("Ethanol dispenser")?,
        mill: named("Ball mill")?,
        rack: named("Pan rack")?,
        sample: named(sample)?,
        solvent: named("Ethanol")?,
        vial: named("Grinding vial")?,
    };
    let balance = ("balance", named("Balance")?);
    LabDrawings::read(&mut connection, OrganizationKey { namespace_id, id }, models, &[balance])
}
