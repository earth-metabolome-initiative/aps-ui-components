//! The slots of a template grouped by the role they give their assets.

use std::{collections::BTreeMap, sync::Arc};

use aps_procedure_templates::procedure_template_slots;
use diesel_builders::GetColumnExt;
use leptos::prelude::*;
use procedure_template_visitor::ProcedureTemplateGraph;
use rosetta_uuid::Uuid;

/// Slot roles in the order the list shows them, each with its heading.
const ROLES: [(&str, &str); 5] = [
    ("input", "Inputs"),
    ("consumed", "Consumed"),
    ("produced", "Produced"),
    ("intermediate", "Intermediate"),
    ("instrument", "Instruments"),
];

/// How many assets a slot takes, as `minimum_count` and `maximum_count`
/// read: "exactly 1", "1 or more", "0 to 3".
#[must_use]
pub fn count_label(minimum: i32, maximum: Option<i32>) -> String {
    match maximum {
        Some(maximum) if maximum == minimum => format!("exactly {minimum}"),
        Some(maximum) => format!("{minimum} to {maximum}"),
        None => format!("{minimum} or more"),
    }
}

/// The slots of the template `template` of `graph`, one group per role that
/// has slots. Each slot shows its name, the asset model it admits, named
/// through `model_names` and by identifier when missing there, and how many
/// assets it takes.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Leptos builds its props struct from owned parameters"
)]
#[component]
pub fn SlotList(
    graph: Arc<ProcedureTemplateGraph>,
    template: Uuid,
    model_names: Arc<BTreeMap<Uuid, String>>,
) -> impl IntoView {
    let slots = graph.template(template).slots();
    ROLES
        .into_iter()
        .filter_map(|(role, heading)| {
            let items = slots
                .iter()
                .filter(|slot| slot.get_column_ref::<procedure_template_slots::role_id>() == role)
                .map(|slot| {
                    let model = slot.get_column::<procedure_template_slots::asset_model_id>();
                    let model =
                        model_names.get(&model).cloned().unwrap_or_else(|| model.to_string());
                    let count = count_label(
                        slot.get_column::<procedure_template_slots::minimum_count>(),
                        slot.get_column::<procedure_template_slots::maximum_count>(),
                    );
                    let id = slot.get_column::<procedure_template_slots::id>().to_string();
                    view! {
                        <li data-slot=id>
                            <span class="font-semibold">
                                {slot.get_column::<procedure_template_slots::name>()}
                            </span>
                            " " <span>{model}</span> " " <span class="text-sm">{count}</span>
                        </li>
                    }
                })
                .collect::<Vec<_>>();
            (!items.is_empty()).then(|| {
                view! {
                    <section data-role=role>
                        <h3 class="font-semibold">{heading}</h3>
                        <ul>{items}</ul>
                    </section>
                }
            })
        })
        .collect_view()
}
