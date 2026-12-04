//! A template drawn as its frame of slots holding its steps, laid out by ELK.

mod elk;
mod engine;

use std::{
    collections::BTreeMap,
    fmt::Write as _,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use aps::{
    aps_resources::{AssetModelKey, ProcedureTemplateKey},
    procedure_template_parameters, procedure_template_slots, procedure_template_step_parameters,
    procedure_template_steps, procedure_templates,
};
use diesel_builders::GetColumnExt;
pub use elk::{
    CARD_ROW, CARD_WIDTH, Direction, GraphLayout, GraphRequest, LayoutError, Point, Rect,
    card_height, header_height,
};
use leptos::prelude::*;
use procedure_template_visitor::{ProcedureTemplateGraph, StepNode, TaskGraph, TemplateNode};

use super::slot_list::count_label;
use crate::run::keys;

/// `elk.bundled.js` of `elkjs` 0.12.2, under the Eclipse Public License 2.0
/// of `vendor/elkjs/LICENSE.md`. A host writes it beside its wasm and loads
/// it with a script tag before [`TemplateGraph`] mounts.
pub const ELK_SCRIPT: &str = include_str!("../../../vendor/elkjs/elk.bundled.js");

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

/// Counts the layout requests of this page, so each answer quotes its own.
static REQUESTS: AtomicU64 = AtomicU64::new(0);

/// The template `template` of `graph` as its frame of slots holding its steps,
/// laid out by ELK in the page, left to right on tablets and desktops and top
/// to bottom on phones. Asset models are named through `model_names`, by
/// identifier when missing there. Until ELK answers, and during server
/// rendering, the graph shows that it is being laid out.
#[component]
pub fn TemplateGraph(
    graph: Arc<ProcedureTemplateGraph>,
    template: ProcedureTemplateKey,
    model_names: Arc<BTreeMap<AssetModelKey, String>>,
) -> impl IntoView {
    let width = RwSignal::new(engine::viewport_width());
    engine::watch_viewport(width);
    let direction = Memo::new(move |_| width.get().map(Direction::for_width));
    let requested = Arc::clone(&graph);
    let layout = LocalResource::new(move || {
        let request = direction.get().map(|direction| {
            let id = format!("template-graph-{}", REQUESTS.fetch_add(1, Ordering::Relaxed));
            GraphRequest::new(&requested, template, direction, id)
        });
        async move {
            match request {
                Some(request) => engine::layout(request).await.map(Arc::new),
                None => std::future::pending().await,
            }
        }
    });
    move || {
        match layout.get() {
        None => view! { <p role="status" class="text-sm text-muted">"Laying out the steps"</p> }.into_any(),
        Some(Err(error)) => view! { <p role="alert" class="text-sm text-situation-aborted">{error.to_string()}</p> }.into_any(),
        Some(Ok(layout)) => {
            let graph = Arc::clone(&graph);
            let model_names = Arc::clone(&model_names);
            view! { <TemplateGraphView graph template model_names layout /> }.into_any()
        }
    }
    }
}

/// The template `template` of `graph` drawn at `layout`, the answer to a
/// [`GraphRequest`] of the same template: a frame whose ports are the
/// template's slots, a card per step and an edge per binding and per
/// order. Asset models are named through `model_names`, by identifier when
/// missing there.
///
/// # Panics
///
/// When `layout` lacks an element of the template, so it answers a request
/// of another template.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Leptos builds its props struct from owned parameters"
)]
#[component]
pub fn TemplateGraphView(
    graph: Arc<ProcedureTemplateGraph>,
    template: ProcedureTemplateKey,
    model_names: Arc<BTreeMap<AssetModelKey, String>>,
    layout: Arc<GraphLayout>,
) -> impl IntoView {
    let node = graph.template(template);
    let frame = layout.frame().expect(MISMATCH);
    let steps = node.task_graph().steps();
    let mut edges = String::new();
    let mut ports = String::new();
    for slot in node.slots() {
        let at = layout.slot(slot.key()).expect(MISMATCH);
        port_circle(&mut ports, at, slot.get_column_ref::<procedure_template_slots::role_id>());
    }
    for step in steps {
        let child = graph.child_of(step);
        for binding in step.bindings() {
            let child_slot = keys::child_slot(binding);
            let role = node
                .slot(keys::parent_slot(binding))
                .map_or("input", |slot| slot.get_column_ref::<procedure_template_slots::role_id>());
            let points = layout.binding(step, child_slot).expect(MISMATCH);
            let _ = write!(
                edges,
                r#"<path class="{}" fill="none" stroke-width="2" d="{}"/>"#,
                stroke(role),
                path(points)
            );
            let child_role = child
                .slot(child_slot)
                .map_or("input", |slot| slot.get_column_ref::<procedure_template_slots::role_id>());
            port_circle(&mut ports, layout.port(step, child_slot).expect(MISMATCH), child_role);
        }
        for successor in node.task_graph().successors(step) {
            let points = layout.order(step, successor).expect(MISMATCH);
            let _ = write!(
                edges,
                r#"<path class="stroke-muted" fill="none" stroke-width="1.5" d="{}"/><path class="fill-muted" d="{}"/>"#,
                path(points),
                arrowhead(points)
            );
        }
    }
    let labels = node
        .slots()
        .iter()
        .map(|slot| {
            let label = layout.slot_label(slot.key()).expect(MISMATCH);
            let name = slot.get_column::<procedure_template_slots::name>();
            view! {
                <span class="absolute truncate text-xs text-muted" style=placed(label) title=name.clone() data-slot=slot.key().id.to_string()>{name.clone()}</span>
            }
        })
        .collect_view();
    let cards = steps
        .iter()
        .map(|step| {
            let card = layout.step(step).expect(MISMATCH);
            step_card(&graph, node, step, card, &model_names)
        })
        .collect_view();
    let name = node.template().get_column::<procedure_templates::name>();
    let size = format!("width:{}px;height:{}px", layout.width, layout.height);
    let svg_size = (layout.width.to_string(), layout.height.to_string());
    view! {
        <section class="flex flex-col gap-2 text-text">
            <h3 class="truncate font-semibold">{name}</h3>
            <div class="overflow-auto">
                <div class="relative" style=size>
                    <svg class="absolute left-0 top-0" width=svg_size.0.clone() height=svg_size.1.clone() aria-hidden="true">
                        <rect class="stroke-border" fill="none" stroke-width="1.5" rx="12" x=frame.corner.x.to_string() y=frame.corner.y.to_string() width=frame.width.to_string() height=frame.height.to_string()/>
                        <g inner_html=edges/>
                    </svg>
                    {labels}
                    {cards}
                    <svg class="pointer-events-none absolute left-0 top-0" width=svg_size.0 height=svg_size.1 aria-hidden="true">
                        <g inner_html=ports/>
                    </svg>
                </div>
            </div>
        </section>
    }
}

/// The message of a layout lacking an element of the template it draws.
const MISMATCH: &str = "the layout answers the request of the template it draws";

/// The card of `step`, a step of `template` in `graph`, at `card`: its
/// kind, name, child template and setpoints, then a row per child slot with
/// its human readable name, its model and how many assets it takes.
fn step_card(
    graph: &ProcedureTemplateGraph,
    template: &TemplateNode,
    step: &StepNode,
    card: Rect,
    model_names: &BTreeMap<AssetModelKey, String>,
) -> impl IntoView + use<> {
    let child = graph.child_of(step);
    let child_row = child.template();
    let deprecated = child_row.get_column_ref::<procedure_templates::state_id>() == "deprecated";
    let (kind, icon) = kind(child_row.get_column_ref::<procedure_templates::table_name_id>());
    let name = step.step().get_column::<procedure_template_steps::name>();
    let mut runs = format!(
        "{} v{}",
        child_row.get_column_ref::<procedure_templates::name>(),
        child_row.get_column::<procedure_templates::version>()
    );
    if step.step().get_column::<procedure_template_steps::optional>() {
        runs.push_str(", optional");
    }
    if let Some(slot) = step.repeat_slot().and_then(|slot| template.slot(slot)) {
        let _ =
            write!(runs, ", once per {}", slot.get_column_ref::<procedure_template_slots::name>());
    }
    let setpoints = setpoints(child, step).collect::<Vec<_>>().join(", ");
    let header = header_height(!setpoints.is_empty());
    let rows = child
        .slots()
        .iter()
        .map(|slot| {
            let model = slot.asset_model_key();
            let model = model_names.get(&model).cloned().unwrap_or_else(|| model.id.to_string());
            let count = count_label(
                slot.get_column::<procedure_template_slots::minimum_count>(),
                slot.get_column::<procedure_template_slots::maximum_count>(),
            );
            let detail = format!("{model}, {count}");
            let slot_name = slot.get_column::<procedure_template_slots::name>();
            view! {
                <div class="flex flex-col justify-center border-t border-border px-3" style=format!("height:{CARD_ROW}px") data-slot=slot.key().id.to_string()>
                    <p class="truncate text-sm font-semibold" title=slot_name.clone()>{slot_name.clone()}</p>
                    <p class="truncate text-xs text-muted" title=detail.clone()>{detail.clone()}</p>
                </div>
            }
        })
        .collect_view();
    let class = if deprecated {
        "absolute flex flex-col overflow-hidden rounded-lg border border-border bg-surface text-text opacity-60"
    } else {
        "absolute flex flex-col overflow-hidden rounded-lg border border-border bg-surface text-text"
    };
    view! {
        <article class=class style=placed(card) data-step=step.step().key().id.to_string()>
            <header class="flex flex-col px-3 py-2" style=format!("height:{header}px")>
                <div class="flex items-center gap-2">
                    <span class="grid size-[30px] shrink-0 place-items-center rounded-md bg-border/40" inner_html=icon></span>
                    <div class="flex min-w-0 grow flex-col">
                        <div class="flex items-center gap-2">
                            <p class="grow truncate text-xs text-muted">{kind}</p>
                            {deprecated.then(|| view! { <span class="rounded-full border border-situation-aborted px-2 text-xs leading-[14px] font-semibold text-situation-aborted">"deprecated"</span> })}
                        </div>
                        <p class="truncate font-semibold" title=name.clone()>{name.clone()}</p>
                    </div>
                </div>
                <p class="truncate text-sm text-muted" title=runs.clone()>{runs.clone()}</p>
                {(!setpoints.is_empty()).then(|| view! { <p class="truncate text-sm text-muted" title=setpoints.clone()>{setpoints.clone()}</p> })}
            </header>
            {rows}
        </article>
    }
}

/// The parameters `step` fixes on its child template `child`, each as "name
/// value".
fn setpoints<'graph>(
    child: &'graph TemplateNode,
    step: &'graph StepNode,
) -> impl Iterator<Item = String> + 'graph {
    step.parameters().iter().filter_map(|fixed| {
        let key = keys::fixed_parameter(fixed);
        let parameter = child.parameters().iter().find(|parameter| parameter.key() == key)?;
        let value = fixed
            .get_column::<procedure_template_step_parameters::number_value>()
            .map(|number| number.to_string())
            .or_else(|| fixed.get_column::<procedure_template_step_parameters::text_value>())
            .or_else(|| {
                fixed
                    .get_column::<procedure_template_step_parameters::boolean_value>()
                    .map(|boolean| if boolean { "yes" } else { "no" }.to_owned())
            })?;
        Some(format!(
            "{} {value}",
            parameter.get_column_ref::<procedure_template_parameters::name>()
        ))
    })
}

/// The kinds `$table => $label`, each with the icon `icons/kinds/$table.svg`.
macro_rules! kinds {
    ($($table:literal => $label:literal),* $(,)?) => {
        [$(($table, $label, include_str!(concat!("../../../icons/kinds/", $table, ".svg")))),*]
    };
}

/// The kinds of step, each its typed template table, the name a card shows
/// for it and its icon. The first is the generic kind.
const KINDS: [(&str, &str, &str); 18] = kinds![
    "procedure_templates" => "Procedure",
    "aliquoting_procedure_templates" => "Aliquoting",
    "ball_mill_procedure_templates" => "Ball milling",
    "centrifuge_procedure_templates" => "Centrifuging",
    "container_sealing_procedure_templates" => "Container sealing",
    "disposal_procedure_templates" => "Disposal",
    "fractioning_procedure_templates" => "Fractioning",
    "freeze_drying_procedure_templates" => "Freeze-drying",
    "freezing_procedure_templates" => "Freezing",
    "geopositioning_procedure_templates" => "Geopositioning",
    "harvesting_procedure_templates" => "Harvesting",
    "packaging_procedure_templates" => "Packaging",
    "photograph_procedure_templates" => "Photographing",
    "pouring_procedure_templates" => "Pouring",
    "retrieval_procedure_templates" => "Retrieval",
    "storage_procedure_templates" => "Storage",
    "supernatant_procedure_templates" => "Supernatant collection",
    "weighing_procedure_templates" => "Weighing",
];

/// The name and icon of the kind whose typed template table is `table`, the
/// table itself with the generic icon for a kind this crate does not know yet.
fn kind(table: &str) -> (String, &'static str) {
    KINDS.iter().find(|(known, _, _)| *known == table).map_or_else(
        || (table.to_owned(), KINDS[0].2),
        |(_, label, icon)| ((*label).to_owned(), *icon),
    )
}

/// The inline style placing an element at `rect`.
fn placed(rect: Rect) -> String {
    format!(
        "left:{}px;top:{}px;width:{}px;height:{}px",
        rect.corner.x, rect.corner.y, rect.width, rect.height
    )
}

/// The class colouring an edge of a slot of `role`.
fn stroke(role: &str) -> &'static str {
    match role {
        "consumed" => "stroke-role-consumed",
        "produced" => "stroke-role-produced",
        "intermediate" => "stroke-role-intermediate",
        "instrument" => "stroke-role-instrument",
        _ => "stroke-role-input",
    }
}

/// Appends to `ports` the circle of a port of `role` at `at`.
fn port_circle(ports: &mut String, at: Point, role: &str) {
    let fill = match role {
        "consumed" => "fill-role-consumed",
        "produced" => "fill-role-produced",
        "intermediate" => "fill-role-intermediate",
        "instrument" => "fill-role-instrument",
        _ => "fill-role-input",
    };
    let _ = write!(
        ports,
        r#"<circle class="{fill} stroke-surface" stroke-width="2" r="6" cx="{}" cy="{}"/>"#,
        at.x, at.y
    );
}

/// The SVG path through `points`.
fn path(points: &[Point]) -> String {
    let mut path = String::new();
    for (index, point) in points.iter().enumerate() {
        let command = if index == 0 { 'M' } else { 'L' };
        let _ = write!(path, "{command}{} {}", point.x, point.y);
    }
    path
}

/// The SVG path of an arrowhead at the end of the edge through `points`,
/// pointing along its last segment. A route of [`GraphLayout`] holds at least
/// its start and end point.
fn arrowhead(points: &[Point]) -> String {
    let (from, to) = (points[points.len() - 2], points[points.len() - 1]);
    let length = (to.x - from.x).hypot(to.y - from.y);
    let (along_x, along_y) = ((to.x - from.x) / length, (to.y - from.y) / length);
    let base = Point { x: to.x - along_x * 8.0, y: to.y - along_y * 8.0 };
    let (side_x, side_y) = (-along_y * 4.0, along_x * 4.0);
    format!(
        "M{} {}L{} {}L{} {}Z",
        to.x,
        to.y,
        base.x + side_x,
        base.y + side_y,
        base.x - side_x,
        base.y - side_y
    )
}

/// What a step card of `step`, a step of `template` in `graph`, shows: its
/// name, the template it runs, the steps it waits on, whether it is optional
/// and the slot it repeats over.
pub(super) fn step_details(
    graph: &ProcedureTemplateGraph,
    template: &TemplateNode,
    step: &StepNode,
) -> impl IntoView + use<> {
    let name = step.step().get_column::<procedure_template_steps::name>();
    let runs = graph.child_of(step).template().get_column::<procedure_templates::name>();
    let after = template
        .task_graph()
        .predecessors(step)
        .map(|predecessor| predecessor.step().get_column::<procedure_template_steps::name>())
        .collect::<Vec<_>>()
        .join(", ");
    let optional = step.step().get_column::<procedure_template_steps::optional>();
    let repeat = step
        .repeat_slot()
        .and_then(|slot| template.slot(slot))
        .map(GetColumnExt::get_column::<procedure_template_slots::name>);
    view! {
        <p class="font-semibold">{name}</p>
        <p class="text-sm text-muted">{runs}</p>
        {(!after.is_empty()).then(|| view! { <p class="text-sm text-muted">{format!("after {after}")}</p> })}
        {optional.then(|| view! { <p class="text-sm italic text-muted">"optional"</p> })}
        {repeat.map(|slot| view! { <p class="text-sm text-accent">{format!("once per {slot}")}</p> })}
    }
}
