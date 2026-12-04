//! A template drawn as its frame of slots holding its steps, laid out by ELK.
//! A tap expands a step in place into its child template, a tap on the
//! expanded frame's header opens the child full screen, and its fold button
//! draws the step as its card again (D1 and D17 of `plans/template-graph.md`).

mod elk;
mod engine;
mod path;

use std::{
    collections::{BTreeMap, BTreeSet},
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
use elk::{expands, header_offset};
use leptos::prelude::*;
pub use path::StepPath;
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

/// What a tap on a [`TemplateGraphView`] asks for, naming its step by the
/// path from the drawn template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tap {
    /// Draw the step's child template in a frame in place of its card.
    Expand(StepPath),
    /// Draw the expanded step as its card again, folding every step expanded
    /// inside it too.
    Fold(StepPath),
    /// Show the expanded step's child template full screen.
    Open(StepPath),
}

/// A layout ELK answered, with what it was asked for.
#[derive(Clone)]
struct Drawing {
    /// The path from the root template to the drawn template.
    shown: StepPath,
    /// The drawn template.
    template: ProcedureTemplateKey,
    /// The expanded steps, by their paths from the drawn template.
    expanded: Arc<BTreeSet<StepPath>>,
    /// Where ELK placed everything.
    layout: Arc<GraphLayout>,
}

/// The template `template` of `graph` as its frame of slots holding its steps,
/// laid out by ELK in the page, left to right on tablets and desktops and top
/// to bottom on phones. A tap on a step's card expands it in place, a tap on
/// the expanded frame's header opens its child template full screen under the
/// path leading to it, and the frame's fold button draws the card again. The
/// last drawing stays on screen while ELK lays out the next one, and an error
/// of ELK shows above it. Asset models are named through `model_names`, by
/// identifier when missing there. Until ELK first answers, and during server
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
    let expanded = RwSignal::new(BTreeSet::<StepPath>::new());
    let shown = RwSignal::new(StepPath::default());
    let drawing = RwSignal::new(None::<Drawing>);
    let failure = RwSignal::new(None::<LayoutError>);
    let latest = StoredValue::new(String::new());
    let requested = Arc::clone(&graph);
    Effect::new(move |_| {
        let Some(direction) = direction.get() else { return };
        let at = shown.get();
        let Some(drawn) = drawn_template(&requested, template, &at) else { return };
        let below = expanded.with(|paths| {
            paths
                .iter()
                .filter_map(|path| path.below(&at))
                .filter(|path| !path.is_empty())
                .collect::<BTreeSet<_>>()
        });
        let id = format!("template-graph-{}", REQUESTS.fetch_add(1, Ordering::Relaxed));
        let request = GraphRequest::new(&requested, drawn, direction, id.clone(), &below);
        latest.set_value(id.clone());
        leptos::task::spawn_local(async move {
            let answer = engine::layout(request).await;
            if latest.try_with_value(|current| *current == id) != Some(true) {
                return;
            }
            match answer {
                Ok(layout) => {
                    failure.try_set(None);
                    drawing.try_set(Some(Drawing {
                        shown: at,
                        template: drawn,
                        expanded: Arc::new(below),
                        layout: Arc::new(layout),
                    }));
                }
                Err(error) => {
                    failure.try_set(Some(error));
                }
            }
        });
    });
    let on_tap = Callback::new(move |tap: Tap| {
        let Some(base) =
            drawing.with_untracked(|drawn| drawn.as_ref().map(|drawn| drawn.shown.clone()))
        else {
            return;
        };
        match tap {
            Tap::Expand(path) => {
                expanded.update(|paths| {
                    paths.insert(base.join(&path));
                });
            }
            Tap::Fold(path) => {
                let folded = base.join(&path);
                expanded.update(|paths| paths.retain(|path| !path.starts_with(&folded)));
            }
            Tap::Open(path) => shown.set(base.join(&path)),
        }
    });
    move || {
        let alert = failure.get().map(|error| {
            view! { <p role="alert" class="text-sm text-situation-aborted">{error.to_string()}</p> }
        });
        let Some(Drawing { shown: at, template: drawn, expanded, layout }) = drawing.get() else {
            return match alert {
                Some(alert) => alert.into_any(),
                None => {
                    view! { <p role="status" class="text-sm text-muted">"Laying out the steps"</p> }
                        .into_any()
                }
            };
        };
        let canvas_graph = Arc::clone(&graph);
        let model_names = Arc::clone(&model_names);
        let canvas = view! {
            <TemplateGraphView graph=canvas_graph template=drawn model_names layout expanded on_tap />
        };
        if at.is_empty() {
            view! { <div class="flex flex-col gap-2">{alert}{canvas}</div> }.into_any()
        } else {
            let trail = trail(&graph, template, &at, shown);
            view! {
                <div class="fixed inset-0 z-50 flex flex-col gap-2 overflow-auto bg-surface p-4">
                    {trail}
                    {alert}
                    {canvas}
                </div>
            }
            .into_any()
        }
    }
}

/// The key of the template the step at `path` from the template `root` of
/// `graph` runs, `root` itself at the empty path, none when `path` does not
/// lead through `graph`.
fn drawn_template(
    graph: &ProcedureTemplateGraph,
    root: ProcedureTemplateKey,
    path: &StepPath,
) -> Option<ProcedureTemplateKey> {
    let steps = path.resolve(graph, graph.template(root))?;
    Some(steps.last().map_or(root, |step| graph.child_of(step).template().key()))
}

/// The path at the top left of a template opened full screen, from the root
/// template `root` of `graph` through each step of `at`, each entry but the
/// last setting `shown` back to its level when tapped.
fn trail(
    graph: &ProcedureTemplateGraph,
    root: ProcedureTemplateKey,
    at: &StepPath,
    shown: RwSignal<StepPath>,
) -> impl IntoView + use<> {
    let root_node = graph.template(root);
    let steps = at.resolve(graph, root_node).unwrap_or_default();
    let mut entries = Vec::with_capacity(steps.len() + 1);
    entries.push((
        StepPath::default(),
        root_node.template().get_column::<procedure_templates::name>(),
    ));
    let mut level = StepPath::default();
    for step in steps {
        level = level.child(step.step().key());
        entries.push((level.clone(), step.step().get_column::<procedure_template_steps::name>()));
    }
    let last = entries.len() - 1;
    let items = entries
        .into_iter()
        .enumerate()
        .map(|(index, (level, name))| {
            if index == last {
                view! { <span aria-current="page" class="flex min-h-12 items-center px-2 font-semibold">{name}</span> }.into_any()
            } else {
                view! {
                    <button type="button" class="min-h-12 rounded-md px-2 text-accent hover:bg-border/40" on:click=move |_| shown.set(level.clone())>{name}</button>
                    <span aria-hidden="true" class="text-muted">"/"</span>
                }
                .into_any()
            }
        })
        .collect_view();
    view! { <nav aria-label="Template path" class="flex flex-wrap items-center gap-1 text-sm text-text">{items}</nav> }
}

/// The template `template` of `graph` drawn at `layout`, the answer to a
/// [`GraphRequest`] of the same template and the same `expanded` steps, as a
/// frame whose ports are the template's slots, a card per step and an edge
/// per binding and per order, and in place of the card of each expanded step
/// its child template drawn the same way. Asset models are named through
/// `model_names`, by identifier when missing there. Without `on_tap` nothing
/// in the drawing answers a tap.
///
/// # Panics
///
/// When `layout` lacks an element of the template, so it answers a request
/// of another template or of other expanded steps.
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
    /// The steps drawn expanded, by their paths from `template`.
    #[prop(optional)]
    expanded: Arc<BTreeSet<StepPath>>,
    /// Receives what a tap on a card, an expanded frame's header or its fold
    /// button asks for.
    #[prop(optional, into)]
    on_tap: Option<Callback<Tap>>,
) -> impl IntoView {
    let node = graph.template(template);
    let mut canvas = Canvas {
        graph: &graph,
        layout: &layout,
        model_names: &model_names,
        expanded: &expanded,
        on_tap,
        frames: String::new(),
        edges: String::new(),
        ports: String::new(),
        views: Vec::new(),
    };
    canvas.frame(layout.frame().expect(MISMATCH));
    canvas.draw(node, &StepPath::default());
    let Canvas { frames, edges, ports, views, .. } = canvas;
    let name = node.template().get_column::<procedure_templates::name>();
    let size = format!("width:{}px;height:{}px", layout.width, layout.height);
    let svg_size = (layout.width.to_string(), layout.height.to_string());
    view! {
        <section class="flex flex-col gap-2 text-text">
            <h3 class="truncate font-semibold">{name}</h3>
            <div class="overflow-auto">
                <div class="relative" style=size>
                    <svg class="absolute left-0 top-0" width=svg_size.0.clone() height=svg_size.1.clone() aria-hidden="true">
                        <g inner_html=frames/>
                        <g inner_html=edges/>
                    </svg>
                    {views}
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

/// The pieces of a drawing, gathered one template level at a time.
struct Canvas<'draw> {
    /// The graph of the drawn template.
    graph: &'draw ProcedureTemplateGraph,
    /// Where ELK placed everything.
    layout: &'draw GraphLayout,
    /// The names of the asset models.
    model_names: &'draw BTreeMap<AssetModelKey, String>,
    /// The expanded steps, by their paths from the drawn template.
    expanded: &'draw BTreeSet<StepPath>,
    /// Receives the taps.
    on_tap: Option<Callback<Tap>>,
    /// The SVG of the frames, under everything else.
    frames: String,
    /// The SVG of the edges.
    edges: String,
    /// The SVG of the ports, over the cards.
    ports: String,
    /// The port labels, the cards and the expanded frames' headers.
    views: Vec<AnyView>,
}

impl Canvas<'_> {
    /// Draws the border of a frame at `rect`.
    fn frame(&mut self, rect: Rect) {
        let _ = write!(
            self.frames,
            r#"<rect class="stroke-border" fill="none" stroke-width="1.5" rx="12" x="{}" y="{}" width="{}" height="{}"/>"#,
            rect.corner.x, rect.corner.y, rect.width, rect.height
        );
    }

    /// Draws the slots of `template`, the template at `level`, its steps and
    /// their edges, and inside each expanded step its child template.
    fn draw(&mut self, template: &TemplateNode, level: &StepPath) {
        for slot in template.slots() {
            let at = self.layout.port(level, slot.key()).expect(MISMATCH);
            port_circle(&mut self.ports, at, role(slot));
            let label = self.layout.slot_label(level, slot.key()).expect(MISMATCH);
            let name = slot.get_column::<procedure_template_slots::name>();
            let title = name.clone();
            self.views.push(
                view! {
                    <span class="absolute truncate text-xs text-muted" style=placed(label) title=title data-slot=slot.key().id.to_string()>{name}</span>
                }
                .into_any(),
            );
        }
        for step in template.task_graph().steps() {
            let path = level.child(step.step().key());
            let child = self.graph.child_of(step);
            let open = expands(self.expanded, &path, child);
            for binding in step.bindings() {
                let child_slot = keys::child_slot(binding);
                let parent_role = template.slot(keys::parent_slot(binding)).map_or("input", role);
                let points = self.layout.binding(&path, child_slot).expect(MISMATCH);
                let _ = write!(
                    self.edges,
                    r#"<path class="{}" fill="none" stroke-width="2" d="{}"/>"#,
                    stroke(parent_role),
                    svg_path(points)
                );
                if !open {
                    let at = self.layout.port(&path, child_slot).expect(MISMATCH);
                    port_circle(&mut self.ports, at, child.slot(child_slot).map_or("input", role));
                }
            }
            for successor in template.task_graph().successors(step) {
                let points = self.layout.order(&path, successor).expect(MISMATCH);
                let _ = write!(
                    self.edges,
                    r#"<path class="stroke-muted" fill="none" stroke-width="1.5" d="{}"/><path class="fill-muted" d="{}"/>"#,
                    svg_path(points),
                    arrowhead(points)
                );
            }
            let rect = self.layout.step(&path).expect(MISMATCH);
            if open {
                self.frame(rect);
                let header = expanded_header(
                    self.graph,
                    template,
                    step,
                    &path,
                    rect,
                    self.layout.direction,
                    self.on_tap,
                );
                self.views.push(header.into_any());
                self.draw(child, &path);
            } else {
                let tap = self.on_tap.filter(|_| !child.task_graph().steps().is_empty());
                let card =
                    step_card(self.graph, template, step, &path, rect, self.model_names, tap);
                self.views.push(card.into_any());
            }
        }
    }
}

/// The role of `slot`.
fn role(slot: &aps::aps_resources::ProcedureTemplateSlot) -> &str {
    slot.get_column_ref::<procedure_template_slots::role_id>()
}

/// What the header of a step's card or expanded frame shows.
struct Heading {
    /// The kind of the child template.
    kind: String,
    /// The kind's icon.
    icon: &'static str,
    /// The step's name.
    name: String,
    /// The child template and version the step runs, whether it is optional
    /// and the slot it repeats over.
    runs: String,
    /// The parameters the step fixes, empty when it fixes none.
    setpoints: String,
    /// Whether the child template is deprecated.
    deprecated: bool,
}

impl Heading {
    /// The heading of `step`, a step of `template` in `graph`.
    fn of(graph: &ProcedureTemplateGraph, template: &TemplateNode, step: &StepNode) -> Self {
        let child = graph.child_of(step);
        let child_row = child.template();
        let (kind, icon) = kind(child_row.get_column_ref::<procedure_templates::table_name_id>());
        let mut runs = format!(
            "{} v{}",
            child_row.get_column_ref::<procedure_templates::name>(),
            child_row.get_column::<procedure_templates::version>()
        );
        if step.step().get_column::<procedure_template_steps::optional>() {
            runs.push_str(", optional");
        }
        if let Some(slot) = step.repeat_slot().and_then(|slot| template.slot(slot)) {
            let _ = write!(
                runs,
                ", once per {}",
                slot.get_column_ref::<procedure_template_slots::name>()
            );
        }
        Self {
            kind,
            icon,
            name: step.step().get_column::<procedure_template_steps::name>(),
            runs,
            setpoints: setpoints(child, step).collect::<Vec<_>>().join(", "),
            deprecated: child_row.get_column_ref::<procedure_templates::state_id>() == "deprecated",
        }
    }

    /// The height of the header.
    fn height(&self) -> f64 {
        header_height(!self.setpoints.is_empty())
    }

    /// The header's content, as phrasing elements so a button may hold it.
    fn into_view(self) -> impl IntoView {
        let Self { kind, icon, name, runs, setpoints, deprecated } = self;
        view! {
            <span class="flex items-center gap-2">
                <span class="grid size-[30px] shrink-0 place-items-center rounded-md bg-border/40" inner_html=icon></span>
                <span class="flex min-w-0 grow flex-col">
                    <span class="flex items-center gap-2">
                        <span class="grow truncate text-xs text-muted">{kind}</span>
                        {deprecated.then(|| view! { <span class="rounded-full border border-situation-aborted px-2 text-xs leading-[14px] font-semibold text-situation-aborted">"deprecated"</span> })}
                    </span>
                    <span class="truncate font-semibold" title=name.clone()>{name.clone()}</span>
                </span>
            </span>
            <span class="block truncate text-sm text-muted" title=runs.clone()>{runs.clone()}</span>
            {(!setpoints.is_empty()).then(|| view! { <span class="block truncate text-sm text-muted" title=setpoints.clone()>{setpoints.clone()}</span> })}
        }
    }
}

/// The card of `step`, a step of `template` in `graph` at `path`, placed at
/// `card`, showing its kind, name, child template and setpoints, then a row
/// per child slot with its human readable name, its model and how many
/// assets it takes.
/// With `tap` the card is a button asking to expand the step.
fn step_card(
    graph: &ProcedureTemplateGraph,
    template: &TemplateNode,
    step: &StepNode,
    path: &StepPath,
    card: Rect,
    model_names: &BTreeMap<AssetModelKey, String>,
    tap: Option<Callback<Tap>>,
) -> impl IntoView + use<> {
    let child = graph.child_of(step);
    let heading = Heading::of(graph, template, step);
    let header = heading.height();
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
    let mut class = String::from(
        "absolute flex flex-col overflow-hidden rounded-lg border border-border bg-surface text-text",
    );
    if heading.deprecated {
        class.push_str(" opacity-60");
    }
    if tap.is_some() {
        class.push_str(" cursor-pointer hover:border-accent focus-visible:outline-2 focus-visible:outline-accent");
    }
    let expand = {
        let path = path.clone();
        move || {
            if let Some(tap) = tap {
                tap.run(Tap::Expand(path.clone()));
            }
        }
    };
    let expand_by_key = expand.clone();
    view! {
        <article
            class=class
            style=placed(card)
            data-step=path.to_string()
            role=tap.map(|_| "button")
            tabindex=tap.map(|_| "0")
            aria-expanded=tap.map(|_| "false")
            on:click=move |_| expand()
            on:keydown=move |event| {
                if matches!(event.key().as_str(), "Enter" | " ") {
                    event.prevent_default();
                    expand_by_key();
                }
            }
        >
            <header class="flex flex-col px-3 py-2" style=format!("height:{header}px")>{heading.into_view()}</header>
            {rows}
        </article>
    }
}

/// The header of the expanded `step`, a step of `template` in `graph` at
/// `path`, whose frame ELK placed at `frame` in `direction`. A tap on the
/// header asks to open the child template full screen, and a tap on its fold
/// button to draw the card again.
fn expanded_header(
    graph: &ProcedureTemplateGraph,
    template: &TemplateNode,
    step: &StepNode,
    path: &StepPath,
    frame: Rect,
    direction: Direction,
    tap: Option<Callback<Tap>>,
) -> impl IntoView + use<> {
    let heading = Heading::of(graph, template, step);
    let place = Rect {
        corner: Point { x: frame.corner.x, y: frame.corner.y + header_offset(direction) },
        width: frame.width,
        height: heading.height(),
    };
    let open_label = format!("Open {} full screen", heading.name);
    let fold_label = format!("Fold {}", heading.name);
    let (open, fold) = (path.clone(), path.clone());
    view! {
        <div class="absolute flex items-start text-text" style=placed(place) data-expanded=path.to_string()>
            <button
                type="button"
                class="flex min-w-0 grow flex-col px-3 py-2 text-left"
                aria-label=open_label
                on:click=move |_| {
                    if let Some(tap) = tap {
                        tap.run(Tap::Open(open.clone()));
                    }
                }
            >
                {heading.into_view()}
            </button>
            <button
                type="button"
                class="grid size-12 shrink-0 place-items-center rounded-md text-muted hover:bg-border/40"
                aria-label=fold_label
                aria-expanded="true"
                on:click=move |_| {
                    if let Some(tap) = tap {
                        tap.run(Tap::Fold(fold.clone()));
                    }
                }
            >
                <svg class="size-5" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M5 12.5 10 7.5 15 12.5"/>
                </svg>
            </button>
        </div>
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
fn svg_path(points: &[Point]) -> String {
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
