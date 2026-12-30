//! The slots of a template grouped by the role they give their assets.

use std::{collections::BTreeMap, sync::Arc};

use aps::{
    aps_procedure_templates::ProcedureTemplateKey, aps_resources::AssetModelKey,
    procedure_template_slots,
};
use diesel_builders::GetColumnExt;
use leptos::prelude::*;
use procedure_template_visitor::ProcedureTemplateGraph;

use crate::keys;

/// Slot roles in the order the list shows them, each with its heading and
/// the class colouring that heading.
const ROLES: [(&str, &str, &str); 5] = [
    ("input", "Inputs", "font-semibold text-role-input"),
    ("consumed", "Consumed", "font-semibold text-role-consumed"),
    ("produced", "Produced", "font-semibold text-role-produced"),
    ("intermediate", "Intermediate", "font-semibold text-role-intermediate"),
    ("instrument", "Instruments", "font-semibold text-role-instrument"),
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
    template: ProcedureTemplateKey,
    model_names: Arc<BTreeMap<AssetModelKey, String>>,
) -> impl IntoView {
    let slots = graph.template(template).slots();
    ROLES
        .into_iter()
        .filter_map(|(role, heading, heading_class)| {
            let items = slots
                .iter()
                .filter(|slot| slot.get_column_ref::<procedure_template_slots::role_id>() == role)
                .map(|slot| {
                    let model = keys::asset_model(slot);
                    let model =
                        model_names.get(&model).cloned().unwrap_or_else(|| model.id.to_string());
                    let count = count_label(
                        slot.get_column::<procedure_template_slots::minimum_count>(),
                        slot.get_column::<procedure_template_slots::maximum_count>(),
                    );
                    let id = slot.key().id.to_string();
                    view! {
                        <li data-slot=id>
                            <span class="font-semibold">
                                {slot.get_column::<procedure_template_slots::name>()}
                            </span>
                            " " <span>{model}</span> " " <span class="text-sm text-muted">{count}</span>
                        </li>
                    }
                })
                .collect::<Vec<_>>();
            (!items.is_empty()).then(|| {
                view! {
                    <section class="text-text" data-role=role>
                        <h3 class=heading_class>{heading}</h3>
                        <ul>{items}</ul>
                    </section>
                }
            })
        })
        .collect_view()
}
