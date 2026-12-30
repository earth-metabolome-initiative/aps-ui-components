//! The tabs of a run in lanes, with the lines between them.

use std::{collections::BTreeSet, hash::Hash};

use leptos::{ev, html::Nav, prelude::*};

use super::phase_tab::{PhaseTab, Progress};
use crate::{
    lanes::{Lanes, Link, Outline, entrance, lay_out},
    overview::{Lane, OverviewStep, Shown, around, shown},
};

/// The least width of a column in pixels, that of a tab.
const COLUMN: u16 = 48;
/// The height of the tabs in pixels, without a side lane and with one.
const HEIGHTS: (u16, u16) = (56, 112);

/// How many pixels lie above the middle of `lane`.
fn middle(lane: Lane) -> f64 {
    match lane {
        Lane::Main => 28.0,
        Lane::Side => 86.0,
    }
}

/// The path from `from` to `to`, a column wide per unit. One that changes the
/// lane bends in the column beside the main lane, so it runs along the side
/// lane.
fn path(from: (f64, Lane), to: (f64, Lane)) -> String {
    let ((x0, y0), (x1, y1)) = ((from.0, middle(from.1)), (to.0, middle(to.1)));
    let bend = |x: f64| format!("{x} {y0}C{} {y0} {} {y1} {} {y1}", x + 0.6, x + 0.4, x + 1.0);
    match (from.1, to.1) {
        (Lane::Main, Lane::Side) => format!("M{}H{x1}", bend(x0)),
        (Lane::Side, Lane::Main) => format!("M{x0} {y0}L{}", bend(x1 - 1.0)),
        _ => format!("M{x0} {y0}H{x1}"),
    }
}

/// The outlines and lines of `lanes`.
fn trace<Key: PartialEq>(lanes: &Lanes<Key>) -> impl IntoView + use<Key> {
    let columns = f64::from(lanes.columns);
    let centre = |column: u16| f64::from(column) + 0.5;
    // The innermost outline still clears the rings.
    let levels = lanes.outlines.iter().map(|outline| outline.depth).max().unwrap_or(0).max(1);
    let outlines = lanes
        .outlines
        .iter()
        .map(|&Outline { first, last, top, bottom, depth }| {
            let inset = 3.0 * f64::from(depth) / f64::from(levels);
            let (beside, above) = (23.0 - inset, 25.0 - inset);
            let style = format!(
                "left:calc({:.3}% - {beside:.1}px);right:calc({:.3}% - {beside:.1}px);top:{:.1}px;height:{:.1}px",
                centre(first) / columns * 100.0,
                100.0 - centre(last) / columns * 100.0,
                middle(top) - above,
                middle(bottom) - middle(top) + 2.0 * above,
            );
            view! { <span class="absolute rounded-3xl border border-muted" data-outline style=style></span> }
        })
        .collect_view();
    let place = |key: &Key| {
        lanes.tabs.iter().find(|tab| tab.key == *key).map(|tab| (centre(tab.column), tab.lane))
    };
    let links = lanes
        .links
        .iter()
        .filter_map(|Link { from, to, choice }| {
            let (look, dash) =
                if *choice { ("stroke-muted", Some("1 6")) } else { ("stroke-border", None) };
            Some(view! {
                <path
                    class=look
                    d=path(place(from)?, place(to)?)
                    stroke-dasharray=dash
                    vector-effect="non-scaling-stroke"
                />
            })
        })
        .collect_view();
    view! {
        <div aria-hidden="true">
            {outlines}
            <svg
                class="absolute inset-x-0 top-0 w-full fill-none"
                height=HEIGHTS.1
                viewBox=format!("0 0 {columns} {}", HEIGHTS.1)
                preserveAspectRatio="none"
                stroke-width="2.5"
                stroke-linecap="round"
            >
                {links}
            </svg>
        </div>
    }
}

/// What the tabs read.
struct Tabs<Key: Send + Sync + 'static> {
    /// The steps.
    steps: Signal<Vec<OverviewStep<Key>>>,
    /// The open step.
    open: Signal<Option<Key>>,
    /// The icon of a step.
    icon: Callback<Key, AnyView>,
    /// Called with the step to open.
    on_open: Callback<Key>,
    /// The procedures around the open step.
    entered: Memo<BTreeSet<Key>>,
    /// Where the tabs lie.
    lanes: Memo<Lanes<Key>>,
}

impl<Key: Send + Sync + 'static> Clone for Tabs<Key> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Key: Send + Sync + 'static> Copy for Tabs<Key> {}

impl<Key: Clone + Ord + Send + Sync + 'static> Tabs<Key> {
    /// The tab of the step `key`.
    fn tab(self, key: Key) -> impl IntoView {
        let own = key.clone();
        let step = Memo::new(move |before: Option<&Option<Shown<Key>>>| {
            self.steps
                .with(|steps| {
                    shown(steps, &own, |key| self.entered.with(|entered| entered.contains(key)))
                })
                // The tab of a step that left shows it until it goes too.
                .or_else(|| before.cloned().flatten())
        });
        let read = move |part: fn(&Shown<Key>) -> bool| {
            Signal::derive(move || step.with(|step| step.as_ref().is_some_and(part)))
        };
        let own = key.clone();
        let style = move || {
            self.lanes.with(|lanes| {
                let tab = lanes.tabs.iter().find(|tab| tab.key == own)?;
                Some(format!(
                    "left:calc({:.3}% - 24px);top:{}px",
                    (f64::from(tab.column) + 0.5) / f64::from(lanes.columns) * 100.0,
                    middle(tab.lane) - 24.0,
                ))
            })
        };
        let own = key.clone();
        let picture = self.icon.run(key.clone());
        view! {
            <span
                class="absolute inline-flex transition-[left,top] duration-300 motion-reduce:transition-none"
                style=style
            >
                <PhaseTab
                    name=Signal::derive(move || {
                        step.with(|step| step.as_ref().map_or_default(|step| step.step.name.clone()))
                    })
                    progress=Signal::derive(move || {
                        step.with(|step| step.as_ref().map_or_else(Progress::default, |step| step.step.progress))
                    })
                    open=Signal::derive(move || self.open.with(|open| open.as_ref() == Some(&own)))
                    people=Signal::derive(move || {
                        step.with(|step| step.as_ref().map_or_default(|step| step.step.people.clone()))
                    })
                    optional=read(|step| step.step.optional)
                    folded=read(|step| step.unfolded == Some(false))
                    on_open=move |()| {
                        self.on_open.run(self.steps.with_untracked(|steps| entrance(steps, &key)));
                    }
                >
                    {picture}
                </PhaseTab>
            </span>
        }
    }
}

/// The tabs of a run. A tap opens a step, or the first one in a procedure
/// where a sample waits. The procedures around the open step show their steps
/// in an outline, and every other procedure is one tab.
#[component]
pub fn PhaseMap<Key>(
    /// The steps in reading order, each procedure before its steps, without
    /// those of the branches the sample at hand did not take.
    #[prop(into)]
    steps: Signal<Vec<OverviewStep<Key>>>,
    /// The open step.
    #[prop(into)]
    open: Signal<Option<Key>>,
    /// The icon of a step.
    #[prop(into)]
    icon: Callback<Key, AnyView>,
    /// Called with the step to open.
    #[prop(into)]
    on_open: Callback<Key>,
) -> impl IntoView
where
    Key: Clone + Ord + Hash + Send + Sync + 'static,
{
    // An open step that left with a choice leaves the tabs as they are.
    let entered = Memo::new(move |before: Option<&BTreeSet<Key>>| {
        open.with(|open| {
            steps.with(|steps| {
                open.as_ref()
                    .filter(|open| steps.iter().any(|step| step.key == **open))
                    .map(|open| around(steps, open))
                    .or_else(|| before.cloned())
                    .unwrap_or_default()
            })
        })
    });
    let lanes = Memo::new(move |_| {
        entered.with(|entered| steps.with(|steps| lay_out(steps, |key| entered.contains(key))))
    });
    // The page below stays in place when a choice removes the side lane.
    let height = Memo::new(move |before: Option<&u16>| {
        let side = lanes.with(|lanes| lanes.tabs.iter().any(|tab| tab.lane == Lane::Side));
        let height = if side { HEIGHTS.1 } else { HEIGHTS.0 };
        before.map_or(height, |&before| before.max(height))
    });

    let page = NodeRef::<Nav>::new();
    let centre = move || {
        let Some(page) = page.get_untracked() else { return };
        let column = lanes.with_untracked(|lanes| {
            open.with_untracked(|open| {
                let tab = lanes.tabs.iter().find(|tab| Some(&tab.key) == open.as_ref())?;
                Some((f64::from(tab.column) + 0.5) / f64::from(lanes.columns))
            })
        });
        if let Some(column) = column {
            let left =
                column * f64::from(page.scroll_width()) - f64::from(page.client_width()) / 2.0;
            #[expect(clippy::cast_possible_truncation, reason = "a width in pixels fits")]
            page.set_scroll_left(left.round() as i32);
        }
    };
    Effect::new(move |_| {
        open.track();
        lanes.track();
        request_animation_frame(centre);
    });
    Effect::new(move |_| {
        let listener = window_event_listener(ev::resize, move |_| centre());
        on_cleanup(move || listener.remove());
    });

    let tabs = Tabs { steps, open, icon, on_open, entered, lanes };
    view! {
        <nav
            node_ref=page
            aria-label="Phases"
            class="overflow-x-auto overflow-y-hidden [scrollbar-width:none] motion-safe:scroll-smooth"
        >
            <div
                class="relative"
                style=move || {
                    let columns = lanes.with(|lanes| lanes.columns);
                    format!("min-width:{}px;height:{}px", columns * COLUMN, height.get())
                }
            >
                {move || lanes.with(trace)}
                <For
                    each=move || lanes.with(|lanes| lanes.tabs.clone())
                    key=|tab| tab.key.clone()
                    children=move |tab| tabs.tab(tab.key)
                />
            </div>
        </nav>
    }
}
