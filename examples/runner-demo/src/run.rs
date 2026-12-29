//! The phases of an example run, opened by tabs, swipes and arrow keys.

use std::time::Duration;

use aps_ui_components::{
    components::{Editor, PhasePager, PhaseTab, Progress, SampleTime, SampleTimeKind, SampleTimer},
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

/// The example run, on the lane and place of its open phase.
#[component]
pub fn Run() -> impl IntoView {
    let open = RwSignal::new((0_usize, 1_usize));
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
    let tabs = LANES
        .iter()
        .enumerate()
        .map(|(lane, phases)| {
            let tabs = phases
                .iter()
                .enumerate()
                .map(|(place, phase)| {
                    let people: Vec<_> = phase
                        .people
                        .iter()
                        .map(|&(person, name)| (editor(person), name.to_owned()))
                        .collect();
                    view! {
                        <PhaseTab
                            name=phase.name
                            progress=phase.progress
                            open=Signal::derive(move || open.get() == (lane, place))
                            people
                            on_open=move |()| open.set((lane, place))
                        >
                            <span class="icon size-5 [&_svg]:size-full" inner_html=phase.icon></span>
                        </PhaseTab>
                    }
                })
                .collect_view();
            view! { <div class="flex gap-4">{tabs}</div> }
        })
        .collect_view();
    let page = move || {
        let (lane, place) = open.get();
        let phase = &LANES[lane][place];
        let samples = phase
            .times
            .iter()
            .enumerate()
            .map(|(index, &time)| view! { <li><SampleTimer number=index + 1 time /></li> })
            .collect_view();
        view! {
            <h2 class="text-lg font-semibold">{phase.name}</h2>
            <ul class="flex flex-col gap-3">{samples}</ul>
        }
    };
    view! {
        <nav aria-label="Phases" class="flex flex-col gap-4 p-1">{tabs}</nav>
        <PhasePager phase=Signal::derive(move || open.get()) neighbours on_open=follow>
            <div class="flex min-h-96 flex-col gap-4 rounded border border-border p-4">{page}</div>
        </PhasePager>
    }
}

/// The editor `person` is.
fn editor(person: Person) -> Editor {
    let uuid = |low: u128| Uuid::from(low.to_be_bytes());
    match person {
        Person::User(low) => Editor::User(uuid(low)),
        Person::App(low) => Editor::App(uuid(low)),
    }
}
