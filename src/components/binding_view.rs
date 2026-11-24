//! The slot bindings through which a step hands its parent's assets down.

use std::sync::Arc;

use aps_asset_model_ancestors::procedure_template_slot_bindings;
use aps_procedure_templates::{procedure_template_slots, procedure_template_steps};
use diesel_builders::GetColumnExt;
use leptos::prelude::*;
use procedure_template_visitor::ProcedureTemplateGraph;
use rosetta_uuid::Uuid;

/// The bindings of the step `step` of the template `template` of `graph`,
/// each naming the slot of the template the step runs and the parent slot
/// whose assets fill it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Leptos builds its props struct from owned parameters"
)]
#[component]
pub fn BindingView(
    graph: Arc<ProcedureTemplateGraph>,
    template: Uuid,
    step: Uuid,
) -> impl IntoView {
    let parent = graph.template(template);
    let step = parent
        .task_graph()
        .steps()
        .iter()
        .find(|node| node.step().get_column::<procedure_template_steps::id>() == step)
        .unwrap_or_else(|| panic!("step {step} is not a step of template {template}"));
    let child = graph.child_of(step);
    let rows = step
        .bindings()
        .iter()
        .map(|binding| {
            let slot_name = |node: &procedure_template_visitor::TemplateNode, id: Uuid| {
                node.slot(id)
                    .expect("a binding names slots of the step's templates")
                    .get_column::<procedure_template_slots::name>()
            };
            let child_slot = slot_name(
                child,
                binding.get_column::<procedure_template_slot_bindings::child_slot_id>(),
            );
            let parent_slot = slot_name(
                parent,
                binding.get_column::<procedure_template_slot_bindings::parent_slot_id>(),
            );
            view! {
                <tr>
                    <td>{child_slot}</td>
                    <td>{parent_slot}</td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <table>
            <thead>
                <tr>
                    <th>"Slot"</th>
                    <th>"Filled from"</th>
                </tr>
            </thead>
            <tbody>{rows}</tbody>
        </table>
    }
}
