//! The steps of a template drawn as the layers their positions form.

use std::sync::Arc;

use aps_procedure_templates::{
    procedure_template_slots, procedure_template_steps, procedure_templates,
};
use diesel_builders::GetColumnExt;
use leptos::prelude::*;
use procedure_template_visitor::{ProcedureTemplateGraph, StepNode, TaskGraph};
use rosetta_uuid::Uuid;

/// The steps of `task_graph` grouped by `position`, lowest first. A step's
/// predecessors sit at strictly lower positions, so each layer only waits on
/// the layers before it.
pub fn layers(task_graph: &TaskGraph) -> impl Iterator<Item = &[StepNode]> {
    task_graph.steps().chunk_by(|left, right| position(left) == position(right))
}

/// The `position` of `step`.
fn position(step: &StepNode) -> i32 {
    step.step().get_column::<procedure_template_steps::position>()
}

/// The steps of the template `template` of `graph`, one column per layer of
/// [`layers`]. Each step shows its name, the template it runs, the steps it
/// waits on, whether it is optional and the slot it repeats over.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Leptos builds its props struct from owned parameters"
)]
#[component]
pub fn TemplateGraph(graph: Arc<ProcedureTemplateGraph>, template: Uuid) -> impl IntoView {
    let node = graph.template(template);
    let task_graph = node.task_graph();
    let columns = layers(task_graph)
        .enumerate()
        .map(|(index, layer)| {
            let steps = layer
                .iter()
                .map(|step| {
                    let name = step.step().get_column::<procedure_template_steps::name>();
                    let runs = graph.child_of(step).template().get_column::<procedure_templates::name>();
                    let after = task_graph
                        .predecessors(step)
                        .map(|predecessor| {
                            predecessor.step().get_column::<procedure_template_steps::name>()
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    let optional = step.step().get_column::<procedure_template_steps::optional>();
                    let repeat = step
                        .step()
                        .get_column::<procedure_template_steps::repeat_slot_id>()
                        .and_then(|slot| node.slot(slot))
                        .map(GetColumnExt::get_column::<procedure_template_slots::name>);
                    let id = step.step().get_column::<procedure_template_steps::id>().to_string();
                    view! {
                        <li class="rounded border border-gray-300 p-2" data-step=id>
                            <p class="font-semibold">{name}</p>
                            <p class="text-sm">{runs}</p>
                            {(!after.is_empty()).then(|| view! { <p class="text-sm">{format!("after {after}")}</p> })}
                            {optional.then(|| view! { <p class="text-sm italic">"optional"</p> })}
                            {repeat.map(|slot| view! { <p class="text-sm">{format!("once per {slot}")}</p> })}
                        </li>
                    }
                })
                .collect_view();
            view! {
                <li data-layer=index.to_string()>
                    <ul class="flex flex-col gap-2">{steps}</ul>
                </li>
            }
        })
        .collect_view();
    view! { <ol class="flex gap-4">{columns}</ol> }
}
