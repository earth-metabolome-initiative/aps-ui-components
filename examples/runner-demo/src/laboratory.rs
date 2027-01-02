//! The lab with a sample, whose resting places and scenes the page makes in
//! workers.

use std::{sync::Arc, time::Duration};

use aps::drawings;
use aps_animations::scenes::LabScene;
use aps_ui_components::{
    components::ScenePlayer,
    drawings::SceneError,
    keys::{AssetModelKey, OrganizationKey},
    lab::{LabDrawings, LabModels},
    worker::JobError,
};
use diesel::{QueryDsl, RunQueryDsl};
use leptos::prelude::*;
use rosetta_uuid::Uuid;
use wasm_bindgen::JsCast;

use crate::{
    Catalogue, Shared,
    animation::{model, open},
};

/// The samples a vial can hold.
const SAMPLES: [&str; 2] = ["Leaf", "Insect"];

/// The scenes to pick from, with what a button calls each.
const STEPS: [(&str, LabScene); 6] = [
    ("Drop the balls", LabScene::BallsDrop),
    ("Clamp", LabScene::VialClamp),
    ("Grind", LabScene::VialGrind),
    ("Pour the ethanol", LabScene::EthanolDose),
    ("Grind wet", LabScene::WetGrind),
    ("Centrifuge", LabScene::CentrifugeSpin),
];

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

/// A scene of the lab with a sample, each picked by a button, and how long it
/// took to show.
#[component]
pub(crate) fn Laboratory(catalogue: Arc<Catalogue>, scenes: Shared) -> impl IntoView {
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
    let step = RwSignal::new(0);
    let steps = (0..STEPS.len())
        .map(|index| {
            view! {
                <button
                    type="button"
                    class="button"
                    class:border-accent=move || step.get() == index
                    aria-pressed=move || (step.get() == index).to_string()
                    on:click=move |_| step.set(index)
                >
                    {STEPS[index].0}
                </button>
            }
        })
        .collect_view();
    let lab = Memo::new_with_compare(
        move |_| read(&catalogue, sample.get()).map(Arc::new).map_err(Arc::new),
        |_, _| true,
    );
    // Nobody answers a request here, since the page has no server.
    let scene = scenes.lab(
        lab.into(),
        Signal::stored(false),
        Callback::new(|_| ()),
        Signal::derive(move || STEPS[step.get()].1),
    );

    let waits = Memo::new(move |_| matches!(scene.get(), Err(error) if error.is_pending()));
    let started = RwSignal::new(js_sys::Date::now());
    let now = RwSignal::new(js_sys::Date::now());
    Effect::new(move || {
        sample.track();
        step.track();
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
            Err(error) if error.is_pending() => format!("{error}, {}", seconds()),
            Err(error) => error.to_string(),
        }
    };
    let forget = move |_| {
        scenes.forget();
        // The database empties before the page that computes anew opens.
        set_timeout(|| drop(window().location().reload()), Duration::from_secs(1));
    };
    view! {
        <h1 class="text-lg font-semibold">"The lab"</h1>
        <p class="text-sm text-muted">
            "The first time, the page computes where the balls come to rest, one step after the other. The animation of a step shows as soon as the steps before it are computed. The page keeps both, also after a reload."
        </p>
        <nav aria-label="Samples" class="flex flex-wrap gap-2">{buttons}</nav>
        <nav aria-label="Steps" class="flex flex-wrap gap-2">{steps}</nav>
        <div class="w-full max-w-md">
            <ScenePlayer
                scene
                name=Signal::derive(move || STEPS[step.get()].0.to_owned())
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
    let missing = |why| SceneError::Poses(JobError::Refused(why));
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
