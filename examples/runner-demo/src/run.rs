//! The phases of an example run, opened by tabs, swipes, arrow keys and its
//! overview, with the sheet of the samples of each.

use std::time::Duration;

use aps_ui_components::{
    components::{
        ContainerIcon, ContainerModel, Editor, PhasePager, PhaseTab, Progress, RunOverview,
        SampleCard, SampleState, SampleTime, SampleTimeKind, SampleTimer, SamplesSheet,
        container_icon,
    },
    overview::{Lane, OverviewStep, Row},
    swipe::{Neighbours, Way},
};
use leptos::prelude::*;
use rosetta_uuid::Uuid;

/// A phase of the example.
struct Phase {
    /// Its name.
    name: &'static str,
    /// Its icon.
    icon: &'static str,
    /// Its samples.
    progress: Progress,
    /// Who works there.
    people: &'static [(Person, &'static str)],
    /// The time of each sample.
    times: &'static [Option<SampleTime>],
}

/// Someone working on the example, by the low bits of their uuid.
#[derive(Clone, Copy)]
enum Person {
    /// A user.
    User(u128),
    /// An app.
    App(u128),
}

/// A `kind` of time with `elapsed` of `length` minutes gone.
const fn time(kind: SampleTimeKind, elapsed: u64, length: u64) -> SampleTime {
    SampleTime { kind, elapsed: Duration::from_mins(elapsed), length: Duration::from_mins(length) }
}

/// The lanes of the example, each its phases in order.
const LANES: [&[Phase]; 2] = [
    &[
        Phase {
            name: "Harvesting",
            icon: include_str!("../../../icons/kinds/harvesting_procedure_templates.svg"),
            progress: Progress { untouched: 0, waiting: 0, done: 8, failed: 0 },
            people: &[],
            times: &[None, None, None],
        },
        Phase {
            name: "Freezing",
            icon: include_str!("../../../icons/kinds/freezing_procedure_templates.svg"),
            progress: Progress { untouched: 1, waiting: 2, done: 4, failed: 1 },
            people: &[(Person::User(3), "Ada")],
            times: &[
                Some(time(SampleTimeKind::Limit, 8, 30)),
                Some(time(SampleTimeKind::Limit, 24, 30)),
                Some(time(SampleTimeKind::Limit, 33, 30)),
            ],
        },
        Phase {
            name: "Centrifuging",
            icon: include_str!("../../../icons/kinds/centrifuge_procedure_templates.svg"),
            progress: Progress { untouched: 6, waiting: 2, done: 0, failed: 0 },
            people: &[(Person::App(5), "Centrifuge bot")],
            times: &[
                Some(time(SampleTimeKind::Wait, 4, 15)),
                Some(time(SampleTimeKind::Wait, 15, 15)),
            ],
        },
    ],
    &[
        Phase {
            name: "Photographing",
            icon: include_str!("../../../icons/kinds/photograph_procedure_templates.svg"),
            progress: Progress { untouched: 3, waiting: 1, done: 4, failed: 0 },
            people: &[(Person::User(40), "Bob"), (Person::User(17), "Cleo")],
            times: &[None],
        },
        Phase {
            name: "Packaging",
            icon: include_str!("../../../icons/kinds/packaging_procedure_templates.svg"),
            progress: Progress { untouched: 8, waiting: 0, done: 0, failed: 0 },
            people: &[],
            times: &[None, None],
        },
    ],
];

/// The procedure of the example, freezing and centrifuging.
const PRESERVING: (usize, usize) = (LANES.len(), 0);

/// What the samples of the example are.
const PLANTS: [&str; 4] = ["L. vulgare", "S. pratensis", "P. lanceolata", "A. millefolium"];

/// The container models of the example with their drawings. The last one has
/// none, as a model a laboratory adds may.
const CONTAINERS: [(&str, Option<&str>); 4] = [
    ("Falcon tubes", Some(container_icon::TUBE)),
    ("Grinding vials", Some(container_icon::VIAL)),
    ("Coffee filters", Some(container_icon::FILTER)),
    ("Cuvettes", None),
];

/// The place in `CONTAINERS` of the container of the sample `key`.
fn container(key: usize) -> usize {
    [0, 0, 1, 1, 1, 1, 2, 3][key]
}

/// The steps of the overview, the phase on `lane` and `place` by that pair.
fn steps() -> Vec<OverviewStep<(usize, usize)>> {
    let step = |key: (usize, usize), after: &[(usize, usize)]| {
        let phase = &LANES[key.0][key.1];
        OverviewStep {
            key,
            name: phase.name.to_owned(),
            parent: None,
            after: after.to_vec(),
            lane: Lane::Main,
            row: Row::Own,
            choice: false,
            optional: false,
            progress: phase.progress,
            people: people(phase),
        }
    };
    let inside = |step| OverviewStep { parent: Some(PRESERVING), ..step };
    vec![
        step((0, 0), &[]),
        OverviewStep {
            key: PRESERVING,
            name: "Preserving".to_owned(),
            progress: Progress { untouched: 3, waiting: 4, done: 0, failed: 1 },
            people: vec![],
            ..step((0, 1), &[(0, 0)])
        },
        inside(step((0, 1), &[])),
        inside(step((0, 2), &[(0, 1)])),
        OverviewStep { lane: Lane::Side, row: Row::Together, ..step((1, 0), &[(0, 0)]) },
        OverviewStep { optional: true, ..step((1, 1), &[PRESERVING, (1, 0)]) },
    ]
}

/// The cards of the samples of `phase`.
fn cards(phase: &Phase) -> Vec<SampleCard<usize>> {
    let Progress { waiting, done, failed, .. } = phase.progress;
    let states =
        [(waiting, SampleState::Waiting), (done, SampleState::Done), (failed, SampleState::Failed)];
    let mut states = states
        .into_iter()
        .flat_map(|(count, state)| std::iter::repeat_n(state, count as usize))
        .chain(std::iter::repeat(SampleState::Untouched));
    (0..8)
        .zip(&mut states)
        .map(|(key, state)| {
            SampleCard {
                key,
                number: key + 1,
                name: PLANTS[key % PLANTS.len()].to_owned(),
                container: ContainerModel {
                    key: (Uuid::from([0; 16]), Uuid::from((container(key) as u128).to_be_bytes())),
                    name: CONTAINERS[container(key)].0.to_owned(),
                },
                state,
                time: phase.times.get(key).copied().flatten(),
                people: if key == 1 { people(phase) } else { vec![] },
            }
        })
        .collect()
}

/// The icon of the kind of phase drawn by `svg`.
fn icon(svg: &'static str) -> AnyView {
    view! { <span class="icon size-5 [&_svg]:size-full" inner_html=svg></span> }.into_any()
}

/// The tabs of the phases, lane by lane, opening the one tapped.
#[component]
fn Tabs(
    /// The lane and place of the open phase.
    open: RwSignal<(usize, usize)>,
) -> impl IntoView {
    LANES
        .iter()
        .enumerate()
        .map(|(lane, phases)| {
            let tabs = phases
                .iter()
                .enumerate()
                .map(|(place, phase)| {
                    view! {
                        <PhaseTab
                            name=phase.name
                            progress=phase.progress
                            open=Signal::derive(move || open.get() == (lane, place))
                            people=people(phase)
                            on_open=move |()| open.set((lane, place))
                        >
                            {icon(phase.icon)}
                        </PhaseTab>
                    }
                })
                .collect_view();
            view! { <div class="flex gap-4">{tabs}</div> }
        })
        .collect_view()
}

/// The example run, on the lane and place of its open phase.
#[component]
pub fn Run() -> impl IntoView {
    let open = RwSignal::new((0_usize, 1_usize));
    let whole = RwSignal::new(false);
    let listing = RwSignal::new(false);
    let sample = RwSignal::new(Some(0_usize));
    let phase = move || {
        let (lane, place) = open.get();
        &LANES[lane][place]
    };
    let exists = |lane: usize, place: usize| LANES.get(lane).is_some_and(|lane| place < lane.len());
    let neighbours = Signal::derive(move || {
        let (lane, place) = open.get();
        Neighbours {
            previous: place > 0,
            next: exists(lane, place + 1),
            above: lane > 0 && exists(lane - 1, place),
            below: exists(lane + 1, place),
        }
    });
    let follow = move |way| {
        open.update(|(lane, place)| {
            match way {
                Way::Previous => *place -= 1,
                Way::Next => *place += 1,
                Way::Above => *lane -= 1,
                Way::Below => *lane += 1,
            }
        });
    };
    let page = move || {
        let phase = phase();
        let samples = phase
            .times
            .iter()
            .enumerate()
            .map(|(index, &time)| view! { <li><SampleTimer number=index + 1 time /></li> })
            .collect_view();
        view! {
            <h2 class="text-lg font-semibold">{phase.name}</h2>
            <button type="button" class="button self-start" on:click=move |_| listing.set(true)>
                {move || sample.get().map(|sample| format!("Sample {} of 8", sample + 1))}
            </button>
            <ul class="flex flex-col gap-3">{samples}</ul>
        }
    };
    let overview = move || {
        view! {
            <div class="h-[calc(100dvh-6rem)]">
                <RunOverview
                    steps=steps()
                    open=Signal::derive(move || Some(open.get()))
                    icon=|(lane, place)| {
                        icon(if (lane, place) == PRESERVING { LANES[0][2].icon } else { LANES[lane][place].icon })
                    }
                    on_open=move |key| {
                        open.set(key);
                        whole.set(false);
                    }
                />
            </div>
        }
    };
    let pager = move || {
        view! {
            <PhasePager phase=Signal::derive(move || open.get()) neighbours on_open=follow>
                <div class="flex min-h-96 flex-col gap-4 rounded border border-border p-4">{page}</div>
            </PhasePager>
        }
    };
    view! {
        <Show when=move || !whole.get() fallback=overview>
            <nav aria-label="Phases" class="flex items-start gap-2 p-1">
                <button
                    type="button"
                    class="inline-flex size-12 shrink-0 items-center justify-center"
                    aria-label="Overview"
                    on:click=move |_| whole.set(true)
                >
                    <svg
                        class="size-6 fill-none stroke-muted stroke-2"
                        viewBox="0 0 24 24"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        aria-hidden="true"
                    >
                        <path d="M14.5 5l-7 7 7 7" />
                    </svg>
                </button>
                <div class="flex flex-col gap-4"><Tabs open /></div>
            </nav>
            {pager()}
        </Show>
        <SamplesSheet
            samples=Signal::derive(move || cards(phase()))
            open=listing
            current=sample
            picture=|key: usize| view! { <ContainerIcon icon=CONTAINERS[container(key)].1 /> }.into_any()
            on_open=move |key| sample.set(Some(key))
            on_close=move |()| listing.set(false)
        />
    }
}

/// Who works on `phase`, each with their name.
fn people(phase: &Phase) -> Vec<(Editor, String)> {
    phase.people.iter().map(|&(person, name)| (editor(person), name.to_owned())).collect()
}

/// The editor `person` is.
fn editor(person: Person) -> Editor {
    let uuid = |low: u128| Uuid::from(low.to_be_bytes());
    match person {
        Person::User(low) => Editor::User(uuid(low)),
        Person::App(low) => Editor::App(uuid(low)),
    }
}
