//! The slot bindings through which a step hands its parent's assets down.

use std::sync::Arc;

use aps::{
    aps_resources::{ProcedureTemplateKey, ProcedureTemplateSlotKey, ProcedureTemplateStepKey},
    procedure_template_slots,
};
use diesel_builders::GetColumnExt;
use leptos::prelude::*;
use procedure_template_visitor::ProcedureTemplateGraph;

use crate::run::keys;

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
    template: ProcedureTemplateKey,
    step: ProcedureTemplateStepKey,
) -> impl IntoView {
    let parent = graph.template(template);
    let step = parent
        .task_graph()
        .steps()
        .iter()
        .find(|node| node.step().key() == step)
        .unwrap_or_else(|| panic!("step {} is not a step of template {}", step.id, template.id));
    let child = graph.child_of(step);
    let rows = step
        .bindings()
        .iter()
        .map(|binding| {
            let slot_name = |node: &procedure_template_visitor::TemplateNode,
                             slot: ProcedureTemplateSlotKey| {
                node.slot(slot)
                    .expect("a binding names slots of the step's templates")
                    .get_column::<procedure_template_slots::name>()
            };
            let child_slot = slot_name(child, keys::child_slot(binding));
            let parent_slot = slot_name(parent, keys::parent_slot(binding));
            view! {
                <tr>
                    <td>{child_slot}</td>
                    <td>{parent_slot}</td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <table class="text-text">
            <thead>
                <tr>
                    <th class="text-left text-muted">"Slot"</th>
                    <th class="text-left text-muted">"Filled from"</th>
                </tr>
            </thead>
            <tbody>{rows}</tbody>
        </table>
    }
}
