//! The device of a phase, with how its values reach the run.

use leptos::prelude::*;
use rosetta_uuid::Uuid;

use super::marker::{Editor, EditorMarker};

/// What links a device to the run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceLink {
    /// The phone reads it over Bluetooth.
    Bluetooth,
    /// An app runs it.
    App {
        /// The app.
        app: Uuid,
        /// The name of the app.
        name: String,
    },
}

/// The button of a device, its picture as child, marked by its link and ringed
/// while it runs.
#[component]
pub fn DeviceButton(
    /// The name of the device.
    #[prop(into)]
    name: Signal<String>,
    /// Its link, none while it is not connected.
    #[prop(into)]
    link: Signal<Option<DeviceLink>>,
    /// Whether it runs or is being read.
    #[prop(into, optional)]
    live: Signal<bool>,
    /// Called when the button is tapped.
    #[prop(into)]
    on_open: Callback<()>,
    /// The picture.
    children: Children,
) -> impl IntoView {
    let label = move || {
        let link = link.with(|link| {
            match link {
                None => "not connected".to_owned(),
                Some(DeviceLink::Bluetooth) => "connected".to_owned(),
                Some(DeviceLink::App { name, .. }) => format!("run by {name}"),
            }
        });
        let live = if live.get() { ", running" } else { "" };
        name.with(|name| format!("{name}, {link}{live}"))
    };
    let ring = move || {
        live.get().then(|| {
            view! {
                <span class="absolute -inset-1 rounded-3xl border-2 border-accent motion-safe:animate-pulse"></span>
            }
        })
    };
    view! {
        <button
            type="button"
            class="relative inline-flex size-16 shrink-0 items-center justify-center rounded-[20px] bg-border/60"
            class=("opacity-50", move || link.with(Option::is_none))
            aria-label=label
            on:click=move |_| on_open.run(())
        >
            {ring}
            {children()}
            {move || link.get().map(mark)}
        </button>
    }
}

/// The mark of `link` on the corner of a device.
fn mark(link: DeviceLink) -> AnyView {
    let corner = "absolute -top-1.5 -right-1.5 inline-flex ring-3 ring-surface";
    match link {
        DeviceLink::Bluetooth => {
            view! {
                <span class=format!("{corner} size-6.5 items-center justify-center rounded-full bg-accent")>
                    <svg
                        class="size-4.5 fill-none stroke-surface stroke-2"
                        viewBox="0 0 24 24"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        aria-hidden="true"
                        data-link="bluetooth"
                    >
                        <path d="M7 7.5l10 9-5 4.5V3l5 4.5-10 9" />
                    </svg>
                </span>
            }
            .into_any()
        }
        DeviceLink::App { app, name } => {
            view! {
                <span class=format!("{corner} rounded-lg [&>*>svg]:size-6.5")>
                    <EditorMarker editor=Editor::App(app) name />
                </span>
            }
            .into_any()
        }
    }
}
