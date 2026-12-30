//! The sheet of the samples of a phase, by the model of their container.

use std::{fmt::Write, hash::Hash};

use leptos::{ev, html::Dialog, prelude::*};
use rosetta_uuid::Uuid;

use super::{
    marker::{Editor, EditorMarker},
    sample_timer::SampleTime,
};

/// What the open phase still asks of a sample.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SampleState {
    /// Nothing was done for it.
    #[default]
    Untouched,
    /// It waits to be handled.
    Waiting,
    /// It is done.
    Done,
    /// It failed.
    Failed,
}

impl SampleState {
    /// The border class of its card.
    fn border(self) -> &'static str {
        match self {
            Self::Untouched => "border-border",
            Self::Waiting => "border-situation-in-progress",
            Self::Done => "border-situation-completed",
            Self::Failed => "border-situation-aborted",
        }
    }

    /// It in words, unless nothing was done.
    fn words(self) -> Option<&'static str> {
        match self {
            Self::Untouched => None,
            Self::Waiting => Some("waiting"),
            Self::Done => Some("done"),
            Self::Failed => Some("failed"),
        }
    }
}

/// The model of the container a sample is in.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ContainerModel {
    /// The namespace and the id of the model, since two may share a name.
    pub key: (Uuid, Uuid),
    /// Its name, such as "Grinding vials".
    pub name: String,
}

/// A sample as its card shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SampleCard<Key> {
    /// What tells it from the others.
    pub key: Key,
    /// The number the sample shows.
    pub number: usize,
    /// What it is, in short.
    pub name: String,
    /// The model of the container it is in.
    pub container: ContainerModel,
    /// Its state in the open phase.
    pub state: SampleState,
    /// Its time, if one runs.
    pub time: Option<SampleTime>,
    /// Who works on it, each with their name.
    pub people: Vec<(Editor, String)>,
}

impl<Key> SampleCard<Key> {
    /// The card in words.
    fn describe(&self) -> String {
        let mut label = format!("Sample {}, {}", self.number, self.name);
        let time = self.time.and_then(SampleTime::label);
        for part in [self.state.words(), time.as_deref()].into_iter().flatten() {
            write!(label, ", {part}").expect("a String takes any text");
        }
        for (_, person) in &self.people {
            write!(label, ", {person} here").expect("a String takes any text");
        }
        label
    }
}

/// What the shelves of a sheet read.
struct Shelves<Key: Send + Sync + 'static> {
    /// The samples.
    samples: Signal<Vec<SampleCard<Key>>>,
    /// The sample at hand.
    current: Signal<Option<Key>>,
    /// The picture of a sample in its container.
    picture: Callback<Key, AnyView>,
    /// Called with the sample to open.
    on_open: Callback<Key>,
    /// Called when the sheet closes.
    on_close: Callback<()>,
}

impl<Key: Send + Sync + 'static> Clone for Shelves<Key> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Key: Send + Sync + 'static> Copy for Shelves<Key> {}

impl<Key: Clone + Eq + Hash + Send + Sync + 'static> Shelves<Key> {
    /// The samples in containers of `model`, under its name.
    fn shelf(self, model: ContainerModel) -> impl IntoView {
        let ContainerModel { key: model, name } = model;
        let inside = Memo::new(move |_| {
            self.samples.with(|samples| {
                samples
                    .iter()
                    .filter(|sample| sample.container.key == model)
                    .map(|sample| sample.key.clone())
                    .collect::<Vec<_>>()
            })
        });
        view! {
            <section class="flex flex-col gap-2">
                <h3 class="flex gap-2 px-1 text-sm font-semibold">
                    {name}
                    <span class="font-normal text-muted tabular-nums">{move || inside.with(Vec::len)}</span>
                </h3>
                <ul class="grid grid-cols-[repeat(auto-fill,minmax(5rem,1fr))] gap-2">
                    <For each=move || inside.get() key=Clone::clone children=move |key| self.card(key) />
                </ul>
            </section>
        }
    }

    /// The card of the sample `key`.
    fn card(self, key: Key) -> impl IntoView {
        let own = key.clone();
        let sample = Memo::new(move |before: Option<&Option<SampleCard<Key>>>| {
            self.samples
                .with(|samples| samples.iter().find(|sample| sample.key == own).cloned())
                // The card of a sample that left shows it until it goes too.
                .or_else(|| before.cloned().flatten())
        });
        let own = key.clone();
        let here = move || self.current.with(|current| current.as_ref() == Some(&own));
        let border = {
            let here = here.clone();
            move || {
                if here() {
                    "border-text"
                } else {
                    sample.with(|sample| {
                        sample.as_ref().map_or_default(|sample| sample.state).border()
                    })
                }
            }
        };
        let content = move || {
            sample.with(|sample| {
                let sample = sample.as_ref()?;
                let time = sample.time.and_then(|time| {
                    let colour = if time.late() { "text-situation-aborted" } else { "text-muted" };
                    Some(view! { <span class=format!("text-xs tabular-nums {colour}")>{time.label()?}</span> })
                });
                let person = sample.people.first().map(|(editor, name)| {
                    view! {
                        <span class="absolute -top-1.5 -right-1.5 rounded-full bg-surface [&>*>svg]:size-4.5">
                            <EditorMarker editor=*editor name=name.clone() />
                        </span>
                    }
                });
                Some(view! {
                    <b class="absolute top-1 left-2 text-sm tabular-nums">{sample.number}</b>
                    <span class="w-full truncate text-center text-xs text-muted">{sample.name.clone()}</span>
                    {time}
                    {person}
                })
            })
        };
        let label = move || sample.with(|sample| sample.as_ref().map(SampleCard::describe));
        let image = self.picture.run(key.clone());
        view! {
            <li>
                <button
                    type="button"
                    class=move || {
                        format!(
                            "relative flex h-full min-h-22 w-full flex-col items-center gap-0.5 rounded-2xl border-2 px-1 pt-3 pb-1.5 {}",
                            border(),
                        )
                    }
                    aria-label=label
                    aria-current=move || here().then_some("true")
                    on:click=move |_| {
                        self.on_open.run(key.clone());
                        self.on_close.run(());
                    }
                >
                    <span class="inline-flex size-11 [&_svg]:size-full">{image}</span>
                    {content}
                </button>
            </li>
        }
    }
}

/// The samples of the open phase over the whole screen, by the model of their
/// container. A tap
/// opens a sample and closes the sheet.
#[component]
pub fn SamplesSheet<Key>(
    /// The samples, in the order they show in their container.
    #[prop(into)]
    samples: Signal<Vec<SampleCard<Key>>>,
    /// Whether the sheet shows.
    #[prop(into)]
    open: Signal<bool>,
    /// The sample at hand.
    #[prop(into)]
    current: Signal<Option<Key>>,
    /// The picture of a sample in its container.
    #[prop(into)]
    picture: Callback<Key, AnyView>,
    /// Called with the sample to open.
    #[prop(into)]
    on_open: Callback<Key>,
    /// Called when the sheet closes, by a tap, by Escape or by its button.
    #[prop(into)]
    on_close: Callback<()>,
) -> impl IntoView
where
    Key: Clone + Eq + Hash + Send + Sync + 'static,
{
    let sheet = NodeRef::<Dialog>::new();
    Effect::new(move |_| {
        let Some(sheet) = sheet.get() else { return };
        if !open.get() {
            sheet.close();
        } else if !sheet.open() {
            // It is on the page and closed, so it opens.
            let _ = sheet.show_modal();
        }
    });
    let models = Memo::new(move |_| {
        let mut models = Vec::<ContainerModel>::new();
        samples.with(|samples| {
            for sample in samples {
                if models.iter().all(|model| model.key != sample.container.key) {
                    models.push(sample.container.clone());
                }
            }
        });
        models
    });
    let shelves = Shelves { samples, current, picture, on_open, on_close };
    let content = move || {
        open.get().then(|| {
            view! {
                <div class="flex h-full flex-col">
                    <div class="flex min-h-0 grow flex-col gap-4 overflow-y-auto p-5">
                        <For each=move || models.get() key=Clone::clone children=move |model| shelves.shelf(model) />
                    </div>
                    <div class="p-5">
                        <button
                            type="button"
                            class="inline-flex size-16 items-center justify-center rounded-full bg-border/45"
                            aria-label="Close"
                            on:click=move |_| on_close.run(())
                        >
                            <svg
                                class="size-7 fill-none stroke-text stroke-2"
                                viewBox="0 0 24 24"
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                aria-hidden="true"
                            >
                                <path d="M14.5 5l-7 7 7 7" />
                            </svg>
                        </button>
                    </div>
                </div>
            }
        })
    };
    // The browser closes the sheet on Escape, and the host may not know yet.
    let closed = move |_| {
        if open.get_untracked() {
            on_close.run(());
        }
    };
    // Everything in the sheet covers it, so a tap on the sheet itself is
    // outside of it.
    let outside = move |event: ev::MouseEvent| {
        if event.target() == event.current_target() {
            on_close.run(());
        }
    };
    view! {
        <dialog
            node_ref=sheet
            class="m-auto h-dvh max-h-none w-full max-w-lg bg-surface text-text backdrop:bg-text/25 sm:h-[90dvh] sm:rounded-3xl"
            aria-label="Samples"
            on:close=closed
            on:click=outside
        >
            {content}
        </dialog>
    }
}
