//! The overview of a run, its steps in rows with the lines between them.

use std::{
    collections::{BTreeMap, BTreeSet},
    hash::Hash,
};

use leptos::{html::Div, prelude::*, wasm_bindgen::JsCast, web_sys::HtmlElement};

use super::phase_tab::{PhaseDial, Progress, describe};
use crate::overview::{Lane, Line, Overview, OverviewStep, Spot, lay_out};

/// The width of a line in pixels.
const STROKE: f64 = 2.5;
/// Where the middle of the side lane lies, in percent of the width.
const SIDE: f64 = 62.0;

/// A distance from the left, as percent of the width and pixels.
type Across = (f64, f64);

/// Where the middle of `spot` lies.
fn across(spot: Spot) -> Across {
    let indent = f64::from(spot.depth) * 36.0;
    match spot.lane {
        Lane::Main => (0.0, 26.0 + indent),
        Lane::Side => (SIDE, indent),
    }
}

/// The style of a box from `left` to `right` and from `top` to `bottom`, both
/// in rows of `rows`, drawn by its borders.
fn stretch(left: Across, right: Across, top: f64, bottom: f64, rows: f64) -> String {
    let half = STROKE / 2.0;
    format!(
        "left:calc({:.3}% + {:.2}px);right:calc({:.3}% - {:.2}px);top:calc({:.3}% - {half}px);bottom:calc({:.3}% - {half}px)",
        left.0,
        left.1,
        100.0 - right.0,
        right.1,
        top / rows * 100.0,
        100.0 - bottom / rows * 100.0,
    )
}

/// The boxes whose borders draw `line` among `rows` rows, each with its
/// borders and its style.
fn draw(line: &Line, rows: f64) -> Vec<(&'static str, String)> {
    let half = STROKE / 2.0;
    let beside = |(percent, pixels): Across, by: f64| (percent, pixels + by);
    let (from, to) = (across(line.from), across(line.to));
    if from == to {
        let style = stretch(beside(from, -half), beside(from, half), line.from.y, line.to.y, rows);
        return vec![("border-l-[2.5px]", style)];
    }
    let merges = line.to.y <= line.turn;
    // A line that merges ends where the curve of the other one has levelled.
    let middle = if merges {
        beside(to, -12.0)
    } else {
        (f64::midpoint(from.0, to.0), f64::midpoint(from.1, to.1))
    };
    let right = from < to;
    let mut boxes = vec![if right {
        (
            "rounded-bl-xl border-b-[2.5px] border-l-[2.5px]",
            stretch(beside(from, -half), middle, line.from.y, line.turn, rows),
        )
    } else {
        (
            "rounded-br-xl border-b-[2.5px] border-r-[2.5px]",
            stretch(middle, beside(from, half), line.from.y, line.turn, rows),
        )
    }];
    if !merges {
        boxes.push(if right {
            (
                "rounded-tr-xl border-t-[2.5px] border-r-[2.5px]",
                stretch(middle, beside(to, half), line.turn, line.to.y, rows),
            )
        } else {
            (
                "rounded-tl-xl border-t-[2.5px] border-l-[2.5px]",
                stretch(beside(to, -half), middle, line.turn, line.to.y, rows),
            )
        });
    }
    boxes
}

/// The procedures among `steps` that `key` lies in.
fn around<Key: Clone + Ord>(steps: &[OverviewStep<Key>], key: &Key) -> BTreeSet<Key> {
    let parent =
        |key: &Key| steps.iter().find(|step| step.key == *key).and_then(|step| step.parent.clone());
    let mut around = BTreeSet::new();
    let mut inside = parent(key);
    while let Some(key) = inside.filter(|key| !around.contains(key)) {
        inside = parent(&key);
        around.insert(key);
    }
    around
}

/// A step as its row shows it.
#[derive(Clone, PartialEq)]
struct Shown<Key> {
    /// The step, with the people inside when it is a folded procedure.
    step: OverviewStep<Key>,
    /// Whether it is a procedure, and then whether it is unfolded.
    unfolded: Option<bool>,
}

/// The lines of `overview`, over a band behind the steps done at the same
/// time.
fn trace<Key>(overview: &Overview<Key>) -> impl IntoView + use<Key> {
    let rows = f64::from(overview.rows);
    let bands = overview
        .together
        .iter()
        .map(|&row| {
            let row = f64::from(row);
            let style = format!(
                "top:calc({:.3}% + 2px);bottom:calc({:.3}% + 2px)",
                row / rows * 100.0,
                100.0 - (row + 1.0) / rows * 100.0,
            );
            view! { <span class="absolute inset-x-0 rounded-3xl bg-border/45" data-together style=style></span> }
        })
        .collect_view();
    let lines = overview
        .lines
        .iter()
        .flat_map(|line| {
            let look = if line.choice { "border-dotted border-muted" } else { "border-border" };
            draw(line, rows).into_iter().map(move |(borders, style)| {
                view! { <span class=format!("absolute {borders} {look}") style=style></span> }
            })
        })
        .collect_view();
    view! { <div aria-hidden="true">{bands}{lines}</div> }
}

/// What the rows of an overview read.
struct Rows<Key: Send + Sync + 'static> {
    /// The steps.
    steps: Signal<Vec<OverviewStep<Key>>>,
    /// The open step.
    open: Signal<Option<Key>>,
    /// The icon of a step.
    icon: Callback<Key, AnyView>,
    /// Called with the step to open.
    on_open: Callback<Key>,
    /// Whether a procedure is unfolded, for those a tap decided.
    folds: RwSignal<BTreeMap<Key, bool>>,
    /// The procedures the open step lies in.
    entered: Memo<BTreeSet<Key>>,
    /// Where the steps lie.
    overview: Memo<Overview<Key>>,
    /// Whether a step lies on the side lane.
    wide: Memo<bool>,
}

impl<Key: Send + Sync + 'static> Clone for Rows<Key> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Key: Send + Sync + 'static> Copy for Rows<Key> {}

impl<Key: Clone + Ord + Send + Sync + 'static> Rows<Key> {
    /// Whether the procedure `key` is unfolded.
    fn unfolded(self, key: &Key) -> bool {
        unfolded(self.folds, self.entered, key)
    }

    /// The step `own` as its row shows it.
    fn shown(self, own: Key) -> Memo<Option<Shown<Key>>> {
        Memo::new(move |before: Option<&Option<Shown<Key>>>| {
            self.steps
                .with(|steps| {
                    let step = steps.iter().find(|step| step.key == own)?;
                    let procedure = steps.iter().any(|step| step.parent.as_ref() == Some(&own));
                    let unfolded = procedure.then(|| self.unfolded(&own));
                    let mut step = step.clone();
                    if unfolded == Some(false) {
                        for inside in
                            steps.iter().filter(|step| around(steps, &step.key).contains(&own))
                        {
                            for person in &inside.people {
                                if !step.people.contains(person) {
                                    step.people.push(person.clone());
                                }
                            }
                        }
                    }
                    Some(Shown { step, unfolded })
                })
                // The row of a step that left shows it until it goes too.
                .or_else(|| before.cloned().flatten())
        })
    }

    /// The place of the step `key`.
    fn style(self, key: &Key) -> Option<String> {
        self.overview.with(|overview| {
            let step = overview.steps.iter().find(|step| step.key == *key)?;
            let (percent, pixels) = across(step.spot);
            let (most, gap) = if step.spot.lane == Lane::Main && self.wide.get() {
                (SIDE, 24.0)
            } else {
                (100.0, 0.0)
            };
            Some(format!(
                "top:calc({:.3}% - 24px);left:calc({percent}% + {:.0}px);max-width:calc({:.3}% - {:.0}px)",
                step.spot.y / f64::from(overview.rows) * 100.0,
                pixels - 24.0,
                most - percent,
                pixels - 24.0 + gap,
            ))
        })
    }

    /// The row of the step `key`.
    fn row(self, key: Key) -> impl IntoView {
        let shown = self.shown(key.clone());
        let read = move |part: fn(&Shown<Key>) -> bool| {
            Signal::derive(move || shown.with(|shown| shown.as_ref().is_some_and(part)))
        };
        let progress = Signal::derive(move || {
            shown.with(|shown| {
                shown.as_ref().map_or_else(Progress::default, |shown| shown.step.progress)
            })
        });
        let people = Signal::derive(move || {
            shown.with(|shown| shown.as_ref().map_or_default(|shown| shown.step.people.clone()))
        });
        let name = move || {
            shown.with(|shown| shown.as_ref().map_or_default(|shown| shown.step.name.clone()))
        };
        let label = move || people.with(|people| describe(&name(), progress.get(), people));
        let procedure = read(|shown| shown.unfolded.is_some());
        let own = key.clone();
        let current = Signal::derive(move || self.open.with(|open| open.as_ref() == Some(&own)));
        let own = key.clone();
        let style = move || self.style(&own);
        let waiting = move || {
            Some(progress.get().waiting).filter(|&waiting| waiting > 0).map(|waiting| {
                view! { <b class="ml-1 font-semibold text-muted tabular-nums">{waiting}</b> }
            })
        };
        let picture = self.icon.run(key.clone());
        let tap = move |_| {
            if procedure.get_untracked() {
                let unfolded = untrack(|| self.unfolded(&key));
                self.folds.update(|folds| {
                    folds.insert(key.clone(), !unfolded);
                });
            } else {
                self.on_open.run(key.clone());
            }
        };
        view! {
            <button
                type="button"
                class="absolute flex h-12 min-w-12 items-center gap-1.5 text-left text-sm leading-tight"
                style=style
                aria-label=label
                aria-current=move || current.get().then_some("step")
                aria-expanded=move || {
                    shown.with(|shown| shown.as_ref()?.unfolded.map(|unfolded| unfolded.to_string()))
                }
                on:click=tap
            >
                <PhaseDial
                    progress
                    open=current
                    people
                    optional=read(|shown| shown.step.optional)
                    folded=read(|shown| shown.unfolded == Some(false))
                >
                    {picture}
                </PhaseDial>
                <span class="min-w-0 wrap-break-word hyphens-auto" class=("font-semibold", procedure)>{name} {waiting}</span>
            </button>
        }
    }
}

/// Whether the procedure `key` is unfolded, by a tap or else because the open
/// step lies in it.
fn unfolded<Key: Clone + Ord + Send + Sync + 'static>(
    folds: RwSignal<BTreeMap<Key, bool>>,
    entered: Memo<BTreeSet<Key>>,
    key: &Key,
) -> bool {
    folds
        .with(|folds| folds.get(key).copied())
        .unwrap_or_else(|| entered.with(|entered| entered.contains(key)))
}

/// The overview of a run. A tap opens a step, and folds or unfolds a
/// procedure. Those around the open step are unfolded until tapped.
#[component]
pub fn RunOverview<Key>(
    /// The steps in reading order, each procedure before its steps.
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
    let folds = RwSignal::new(BTreeMap::<Key, bool>::new());
    let entered = Memo::new(move |_| {
        open.with(|open| {
            open.as_ref().map_or_default(|open| steps.with(|steps| around(steps, open)))
        })
    });
    let overview =
        Memo::new(move |_| steps.with(|steps| lay_out(steps, |key| unfolded(folds, entered, key))));
    let wide = Memo::new(move |_| {
        overview.with(|overview| overview.steps.iter().any(|step| step.spot.lane == Lane::Side))
    });

    let rows = Rows { steps, open, icon, on_open, folds, entered, overview, wide };
    let page = NodeRef::<Div>::new();
    Effect::new(move |_| {
        open.track();
        request_animation_frame(move || {
            if let Some(page) = page.get_untracked() {
                bring_into_view(&page);
            }
        });
    });

    let height = move || {
        let rows = overview.with(|overview| overview.rows);
        format!("height:100%;min-height:{}px;max-height:{}px", rows * 50, rows * 68)
    };
    view! {
        <div node_ref=page class="h-full overflow-y-auto motion-safe:scroll-smooth">
            <div class="relative" style=height>
                {move || overview.with(trace)}
                <For
                    each=move || overview.with(|overview| overview.steps.clone())
                    key=|step| step.key.clone()
                    children=move |step| rows.row(step.key)
                />
            </div>
        </div>
    }
}

/// Scrolls `page` until its open step lies in the middle, unless it shows.
fn bring_into_view(page: &HtmlElement) {
    let Some(step) = page
        .query_selector("[aria-current]")
        .ok()
        .flatten()
        .and_then(|step| step.dyn_into::<HtmlElement>().ok())
    else {
        return;
    };
    let (top, height) = (step.offset_top(), step.offset_height());
    let (from, room) = (page.scroll_top(), page.client_height());
    if top < from || top + height > from + room {
        page.set_scroll_top(top + height / 2 - room / 2);
    }
}
