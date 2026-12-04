//! One level of a run: the steps of the template a procedure runs, each
//! dispatched to the registered UI whose pattern takes it or drawn as a card
//! of its situation, under a breadcrumb from the root to that procedure.

use std::{cmp::Ordering, collections::BTreeMap, ops::Range, sync::Arc};

use aps::{
    aps_assets::AssetKey,
    aps_procedures::ProcedureKey,
    aps_resources::{ProcedureTemplateKey, ProcedureTemplateStepKey},
    procedure_template_steps, procedure_templates, procedures,
};
use diesel_builders::GetColumnExt;
use leptos::prelude::*;
use procedure_template_visitor::{ProcedureTemplateGraph, StepNode, TemplateNode};

use super::{
    situation::{situation_label, situation_style},
    template_graph::{layers, step_details},
};
use crate::{
    dispatch::{KindHierarchy, Registry, Unit, dispatch},
    run::{Run, Situation, StepRun, keys},
};

/// What a registered UI receives for the steps it matched.
#[derive(Clone)]
pub struct Matched {
    /// The run, live.
    pub run: Signal<Run>,
    /// The procedure whose steps the UI matched.
    pub parent: ProcedureKey,
    /// The steps the UI matched, in the template's step order. Their runs
    /// under `parent` are [`Run::runs`].
    pub steps: Vec<ProcedureTemplateStepKey>,
    /// What selecting one of their procedures calls.
    pub on_select: Callback<ProcedureKey>,
}

/// A UI standing for the steps of a pattern, built once per level drawn.
pub type MatchedUi = Arc<dyn Fn(Matched) -> AnyView + Send + Sync>;

/// One unit of a level, a matched UI or a lone step's cards, with the
/// layers of `position` its steps span.
pub struct Placed {
    /// The layers the unit's steps span, as [`layers`] numbers them.
    pub layers: Range<usize>,
    /// The unit.
    pub view: AnyView,
}

/// How [`RunView`] arranges the units of one level.
pub type Layout = Arc<dyn Fn(Vec<Placed>) -> AnyView + Send + Sync>;

/// The default [`Layout`], one grid row per layer, each unit spanning the
/// rows of its layers and units of one layer side by side.
#[must_use]
pub fn layer_rows(units: Vec<Placed>) -> AnyView {
    let units = units
        .into_iter()
        .map(|Placed { layers, view }| {
            let style = format!("grid-row: {} / {}", layers.start + 1, layers.end + 1);
            view! { <div style=style>{view}</div> }
        })
        .collect_view();
    view! { <div class="grid auto-cols-fr gap-2">{units}</div> }.into_any()
}

/// The steps of the template the procedure `procedure` of `run` runs, one
/// level at a time. Each step a pattern of `registry` takes is drawn by that
/// pattern's UI, and every other step as one card per run, named by the
/// asset of `asset_names` its run repeats over, in the order of those names
/// with their numbers compared by value. A card shows its
/// procedure's situation, the steps or parent a blocked one waits on, a
/// required step skipped as a deviation with its reason, and the attempt a
/// retried one is at. Selecting a card calls `on_select`, and draws the
/// level of that procedure when its template has steps of its own, with a
/// breadcrumb back to the root. `layout` arranges the units, [`layer_rows`]
/// unless given.
#[component]
pub fn RunView(
    graph: Arc<ProcedureTemplateGraph>,
    run: Signal<Run>,
    procedure: ProcedureKey,
    registry: Arc<Registry<MatchedUi>>,
    kinds: Arc<KindHierarchy>,
    asset_names: Signal<BTreeMap<AssetKey, String>>,
    #[prop(optional)] layout: Option<Layout>,
    on_select: Callback<ProcedureKey>,
) -> impl IntoView {
    let level = RwSignal::new(procedure);
    let layout = layout.unwrap_or_else(|| Arc::new(layer_rows));
    let breadcrumb = {
        let graph = Arc::clone(&graph);
        move || run.with(|run| breadcrumb(&graph, run, level))
    };
    let level_view = move || {
        let parent = level.get();
        let template = run.with_untracked(|run| run.procedures()[&parent].procedure_template_key());
        let node = graph.template(template);
        let layer_of: BTreeMap<ProcedureTemplateStepKey, usize> = layers(node.task_graph())
            .enumerate()
            .flat_map(|(index, layer)| layer.iter().map(move |step| (step.step().key(), index)))
            .collect();
        let context = Cards {
            graph: Arc::clone(&graph),
            template,
            parent,
            run,
            asset_names,
            level,
            on_select,
        };
        let placed = dispatch(&registry, &kinds, &graph, node)
            .into_iter()
            .map(|unit| {
                match unit {
                    Unit::Matched { ui, steps } => {
                        let spanned = steps.iter().map(|step| layer_of[&step.step().key()]);
                        let first = spanned.clone().min().unwrap_or_default();
                        let last = spanned.max().unwrap_or_default();
                        let steps = steps.iter().map(|step| step.step().key()).collect();
                        let matched = Matched { run, parent, steps, on_select };
                        Placed { layers: first..last + 1, view: ui(matched) }
                    }
                    Unit::Step(step) => {
                        let layer = layer_of[&step.step().key()];
                        Placed { layers: layer..layer + 1, view: context.clone().view(step) }
                    }
                }
            })
            .collect();
        layout(placed)
    };
    view! {
        <section class="flex flex-col gap-4">
            <ol class="flex gap-2 text-sm text-muted">{breadcrumb}</ol>
            {level_view}
        </section>
    }
}

/// The procedures from the root of `run` to the one `level` draws, each a
/// button naming its template that draws its level.
fn breadcrumb(
    graph: &ProcedureTemplateGraph,
    run: &Run,
    level: RwSignal<ProcedureKey>,
) -> impl IntoView + use<> {
    let mut chain = Vec::new();
    let mut current = Some(level.get());
    while let Some(id) = current {
        chain.push(id);
        current = keys::parent(&run.procedures()[&id]);
    }
    chain
        .into_iter()
        .rev()
        .map(|id| {
            let template = graph.template(run.procedures()[&id].procedure_template_key());
            let name = template.template().get_column::<procedure_templates::name>();
            view! {
                <li>
                    <button type="button" class="inline-flex min-h-12 items-center px-2 hover:text-text" on:click=move |_| level.set(id)>
                        {name}
                    </button>
                </li>
            }
        })
        .collect_view()
}

/// What the cards of the lone steps of one level share.
#[derive(Clone)]
struct Cards {
    /// The templates the run follows.
    graph: Arc<ProcedureTemplateGraph>,
    /// The template the level's procedure runs.
    template: ProcedureTemplateKey,
    /// The level's procedure.
    parent: ProcedureKey,
    /// The run, live.
    run: Signal<Run>,
    /// The names of the assets runs repeat over, live.
    asset_names: Signal<BTreeMap<AssetKey, String>>,
    /// The procedure whose level is drawn.
    level: RwSignal<ProcedureKey>,
    /// What selecting a card calls.
    on_select: Callback<ProcedureKey>,
}

impl Cards {
    /// One card per run of `step`, following the run as it changes.
    fn view(self, step: &StepNode) -> AnyView {
        let key = step.step().key();
        let cards = move || {
            let template = self.graph.template(self.template);
            let step = template
                .task_graph()
                .steps()
                .iter()
                .find(|node| node.step().key() == key)
                .expect("the step belongs to the level's template");
            self.run.with(|run| {
                let mut runs: Vec<(Option<String>, StepRun)> = run
                    .runs(self.parent, key)
                    .into_iter()
                    .map(|step_run| (self.repeated_asset_name(run, step_run), step_run))
                    .collect();
                runs.sort_by(|(left, _), (right, _)| {
                    match (left, right) {
                        (Some(left), Some(right)) => {
                            natural_order(left, right).then_with(|| left.cmp(right))
                        }
                        (Some(_), None) => Ordering::Less,
                        (None, Some(_)) => Ordering::Greater,
                        (None, None) => Ordering::Equal,
                    }
                });
                runs.into_iter()
                    .map(|(asset, step_run)| self.card(run, template, step, step_run, asset))
                    .collect_view()
            })
        };
        view! { <ul class="flex flex-col gap-2">{cards}</ul> }.into_any()
    }

    /// The name of the asset `step_run` repeats over, none for a step that
    /// does not repeat or an asset `asset_names` does not name.
    fn repeated_asset_name(&self, run: &Run, step_run: StepRun) -> Option<String> {
        step_run
            .repeat
            .and_then(|repeat| run.bindings().get(&repeat))
            .and_then(keys::bound_asset)
            .and_then(|asset| self.asset_names.with(|names| names.get(&asset).cloned()))
    }

    /// The card of `step_run`, a run of `step` of `template` over the asset
    /// named `asset`.
    fn card(
        &self,
        run: &Run,
        template: &TemplateNode,
        step: &StepNode,
        step_run: StepRun,
        asset: Option<String>,
    ) -> impl IntoView + use<> {
        let id = step_run.procedure;
        let situation = run.situation(id);
        let (slug, border) = situation_style(&situation);
        let state = situation_label(&situation, Some(template));
        let deviation = (situation == Situation::Skipped
            && !step.step().get_column::<procedure_template_steps::optional>())
        .then(|| {
            let reason = run.procedures()[&id].get_column::<procedures::note>().unwrap_or_default();
            format!("deviation: {reason}")
        });
        let attempt = (step_run.aborted > 0).then(|| format!("attempt {}", step_run.aborted + 1));
        let drills = !self.graph.child_of(step).task_graph().is_empty();
        let (level, on_select) = (self.level, self.on_select);
        let select = move |_| {
            on_select.run(id);
            if drills {
                level.set(id);
            }
        };
        let class = format!("rounded border-2 {border} bg-surface text-text");
        view! {
            <li data-procedure=id.id.to_string() data-step=step.step().key().id.to_string() data-situation=slug class=class>
                <button type="button" class="flex w-full flex-col p-2 text-left" on:click=select>
                    {asset.map(|name| view! { <p class="font-medium text-accent">{name}</p> })}
                    {step_details(&self.graph, template, step)}
                    <p class="text-sm">{state}</p>
                    {deviation.map(|deviation| view! { <p class="text-sm text-situation-skipped">{deviation}</p> })}
                    {attempt.map(|attempt| view! { <p class="text-sm text-muted">{attempt}</p> })}
                </button>
            </li>
        }
    }
}

/// `left` against `right` character by character, each run of ASCII digits
/// compared as the number it spells, so "tube 2" comes before "tube 10".
fn natural_order(left: &str, right: &str) -> Ordering {
    let (mut left, mut right) = (left, right);
    loop {
        let (Some(left_char), Some(right_char)) = (left.chars().next(), right.chars().next())
        else {
            return left.is_empty().cmp(&right.is_empty()).reverse();
        };
        if left_char.is_ascii_digit() && right_char.is_ascii_digit() {
            let left_end =
                left.find(|character: char| !character.is_ascii_digit()).unwrap_or(left.len());
            let right_end =
                right.find(|character: char| !character.is_ascii_digit()).unwrap_or(right.len());
            let left_number = left[..left_end].trim_start_matches('0');
            let right_number = right[..right_end].trim_start_matches('0');
            let order = left_number
                .len()
                .cmp(&right_number.len())
                .then_with(|| left_number.cmp(right_number));
            if order != Ordering::Equal {
                return order;
            }
            (left, right) = (&left[left_end..], &right[right_end..]);
        } else if left_char == right_char {
            (left, right) = (&left[left_char.len_utf8()..], &right[right_char.len_utf8()..]);
        } else {
            return left_char.cmp(&right_char);
        }
    }
}
