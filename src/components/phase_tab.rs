//! The tab of a phase, its icon in a ring of its samples.

use std::fmt::Write;

use leptos::prelude::*;

use super::marker::{Editor, EditorMarker};

/// How many samples of a phase are in each state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Progress {
    /// Those nothing was done for.
    pub untouched: u32,
    /// Those waiting to be handled.
    pub waiting: u32,
    /// Those done.
    pub done: u32,
    /// Those that failed.
    pub failed: u32,
}

impl Progress {
    /// How many samples the phase has.
    fn total(self) -> u32 {
        self.untouched + self.waiting + self.done + self.failed
    }
}

/// The samples of a phase as arcs of a ring filling its container, over a
/// track that stays bare for the untouched ones.
#[component]
pub fn ProgressRing(
    /// The samples.
    #[prop(into)]
    progress: Signal<Progress>,
    /// Whether the track is dashed, as for a phase that can be skipped.
    #[prop(into, optional)]
    dashed: Signal<bool>,
) -> impl IntoView {
    let arcs = move || {
        let progress = progress.get();
        let total = f64::from(progress.total());
        let mut from = 0.0;
        [
            (progress.done, "stroke-situation-completed"),
            (progress.failed, "stroke-situation-aborted"),
            (progress.waiting, "stroke-situation-in-progress"),
        ]
        .into_iter()
        .filter(|&(count, _)| count > 0)
        .map(|(count, colour)| {
            let part = f64::from(count) / total;
            let offset = 0.0 - from;
            from += part;
            view! {
                <circle
                    cx="20"
                    cy="20"
                    r="18"
                    class=colour
                    stroke-width="3.4"
                    pathLength="1"
                    stroke-dasharray=format!("{part:.4} 1")
                    stroke-dashoffset=format!("{offset:.4}")
                />
            }
        })
        .collect_view()
    };
    view! {
        <svg class="absolute inset-0 size-full -rotate-90 fill-none" viewBox="0 0 40 40" aria-hidden="true">
            <circle
                cx="20"
                cy="20"
                r="18"
                class="stroke-border"
                stroke-width="3.4"
                stroke-dasharray=move || dashed.get().then_some("4.71 4.71")
            />
            {arcs}
        </svg>
    }
}

/// The tab of the phase `name`, whose icon is the child, with the people
/// and apps working there.
#[component]
pub fn PhaseTab(
    /// The name of the phase.
    #[prop(into)]
    name: Signal<String>,
    /// Its samples.
    #[prop(into)]
    progress: Signal<Progress>,
    /// Whether it is the open phase.
    #[prop(into)]
    open: Signal<bool>,
    /// Who works there, each with their name.
    #[prop(into)]
    people: Signal<Vec<(Editor, String)>>,
    /// Whether the phase can be skipped.
    #[prop(into, optional)]
    optional: Signal<bool>,
    /// Whether it is a folded procedure.
    #[prop(into, optional)]
    folded: Signal<bool>,
    /// Called when the tab is tapped.
    #[prop(into)]
    on_open: Callback<()>,
    /// The icon.
    children: Children,
) -> impl IntoView {
    let label =
        move || name.with(|name| people.with(|people| describe(name, progress.get(), people)));
    view! {
        <button
            type="button"
            class="inline-flex size-12 shrink-0"
            aria-label=label
            aria-current=move || open.get().then_some("step")
            on:click=move |_| on_open.run(())
        >
            <PhaseDial progress open people optional folded>
                {children()}
            </PhaseDial>
        </button>
    }
}

/// The icon of a phase, its child, in the ring of its samples, with the
/// people and apps working there on its corners.
#[component]
pub(super) fn PhaseDial(
    /// The samples.
    progress: Signal<Progress>,
    /// Whether it is the open phase.
    open: Signal<bool>,
    /// Who works there, each with their name.
    people: Signal<Vec<(Editor, String)>>,
    /// Whether the phase can be skipped.
    #[prop(optional)]
    optional: Signal<bool>,
    /// Whether it is a folded procedure.
    #[prop(optional)]
    folded: Signal<bool>,
    /// The icon.
    children: Children,
) -> impl IntoView {
    let corners = move || {
        people.with(|people| {
            [(true, "-left-1 rounded-md"), (false, "-right-1 rounded-full")].map(|(apps, side)| {
                corner(
                    people.iter().filter(|(editor, _)| matches!(editor, Editor::App(_)) == apps),
                    side,
                )
            })
        })
    };
    // A second edge behind the first tells a folded procedure from a step.
    let edge = move || {
        folded.get().then(|| {
            view! {
                <span class="absolute inset-1 translate-1 rounded-full border-[3.4px] border-border bg-surface"></span>
            }
        })
    };
    view! {
        <span class="relative inline-flex size-12 shrink-0 items-center justify-center">
            {edge}
            <span
                class="relative inline-flex size-10 items-center justify-center rounded-full bg-surface transition-transform motion-reduce:transition-none"
                class=("scale-[1.18]", open)
            >
                <ProgressRing progress dashed=optional />
                <span
                    class="inline-flex size-7 items-center justify-center rounded-full [--ink:var(--color-surface)] [--paper:var(--color-text)]"
                    class=("bg-text", open)
                >
                    // The icon draws in the theme's text and surface colours,
                    // which swap on the inked disc.
                    <span
                        class="contents"
                        class=("[--color-text:var(--ink)]", open)
                        class=("[--color-surface:var(--paper)]", open)
                    >
                        {children()}
                    </span>
                </span>
            </span>
            {corners}
        </span>
    }
}

/// The marker of the first of `people` on the `side` of a tab, with how many
/// more there are.
fn corner<'a>(
    mut people: impl Iterator<Item = &'a (Editor, String)>,
    side: &str,
) -> Option<AnyView> {
    let (editor, name) = people.next()?;
    let (editor, name) = (*editor, name.clone());
    let more = people.count();
    let marker = view! {
        <span class=format!(
            "absolute -top-1 {side} inline-flex items-center bg-surface text-xs [&>*>svg]:size-4.5",
        )>
            <EditorMarker editor name />
            {(more > 0).then(|| view! { <span class="px-0.5">{format!("+{more}")}</span> })}
        </span>
    };
    Some(marker.into_any())
}

/// The tab of the phase `name` in words.
pub(super) fn describe(name: &str, progress: Progress, people: &[(Editor, String)]) -> String {
    let mut label = name.to_owned();
    let total = progress.total();
    if total > 0 {
        write!(label, ", {} of {total} done", progress.done).expect("a String takes any text");
    }
    for (count, state) in [(progress.failed, "failed"), (progress.waiting, "waiting")] {
        if count > 0 {
            write!(label, ", {count} {state}").expect("a String takes any text");
        }
    }
    for (_, person) in people {
        write!(label, ", {person}").expect("a String takes any text");
    }
    if !people.is_empty() {
        label.push_str(" here");
    }
    label
}
