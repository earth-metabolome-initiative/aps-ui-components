//! The published templates a run can follow, each offered to plan or start.

use aps::{ProcedureTemplate, aps_resources::ProcedureTemplateKey, procedure_templates};
use diesel_builders::GetColumnExt;
use leptos::prelude::*;

/// How a launched run begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Launch {
    /// Every procedure `planned`, as [`crate::run::plan`] creates them.
    Plan,
    /// The root `in_progress`, as [`crate::run::start`] creates it.
    Start,
}

/// The `published` templates among `templates`, by name, each with its
/// version and description and the choice to plan or start a run of it,
/// which calls `on_launch` with the template and the [`Launch`].
#[component]
pub fn RunLauncher(
    templates: Signal<Vec<ProcedureTemplate>>,
    on_launch: Callback<(ProcedureTemplateKey, Launch)>,
) -> impl IntoView {
    let rows = move || {
        templates.with(|templates| {
            let mut published: Vec<&ProcedureTemplate> = templates
                .iter()
                .filter(|template| {
                    template.get_column_ref::<procedure_templates::state_id>() == "published"
                })
                .collect();
            if published.is_empty() {
                return view! { <p class="text-muted">"No published template"</p> }.into_any();
            }
            published.sort_by(|left, right| {
                left.get_column_ref::<procedure_templates::name>()
                    .cmp(right.get_column_ref::<procedure_templates::name>())
            });
            let items =
                published.into_iter().map(|template| item(template, on_launch)).collect_view();
            view! { <ul class="flex flex-col gap-2">{items}</ul> }.into_any()
        })
    };
    view! { <section class="flex flex-col gap-2 text-text">{rows}</section> }
}

/// The entry of `template`, with its plan and start buttons.
fn item(
    template: &ProcedureTemplate,
    on_launch: Callback<(ProcedureTemplateKey, Launch)>,
) -> impl IntoView + use<> {
    let key = template.key();
    let name = template.get_column::<procedure_templates::name>();
    let version = format!("version {}", template.get_column::<procedure_templates::version>());
    let description = template.get_column::<procedure_templates::description>();
    view! {
        <li class="flex items-start justify-between gap-4 rounded border border-border bg-surface p-2" data-template=key.id.to_string()>
            <div>
                <p class="font-semibold">{name}</p>
                <p class="text-sm text-muted">{version}</p>
                {description.map(|description| view! { <p class="text-sm">{description}</p> })}
            </div>
            <div class="flex gap-2">
                <button type="button" class="rounded border border-border px-2" data-launch="plan" on:click=move |_| on_launch.run((key, Launch::Plan))>"Plan"</button>
                <button type="button" class="rounded bg-accent px-2 text-surface" data-launch="start" on:click=move |_| on_launch.run((key, Launch::Start))>"Start"</button>
            </div>
        </li>
    }
}
