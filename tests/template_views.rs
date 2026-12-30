//! The read-only template views over the pizza template of `aps-test-utils`.

use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Read, Write},
    process::{Command, Stdio},
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use aps::{
    ProcedureTemplateStep, aps_procedure_templates::ProcedureTemplateKey,
    aps_value_declarations::ProcedureTemplateStepKey, procedure_template_slots,
    procedure_template_steps, procedure_templates,
};
use aps_test_utils::Tenant;
use aps_traits::{ProcedureTemplateNode, ProcedureTemplateStepNode, SlotRole};
use aps_ui_components::{
    components::{
        BindingView, Direction, GraphLayout, GraphRequest, LayoutError, Point, SlotList, StepPath,
        Tap, TemplateGraph, TemplateGraphView, Unfolding, card_height, count_label, header_height,
        layers,
    },
    keys,
};
use diesel::{
    ExpressionMethods, QueryDsl, QueryResult, RunQueryDsl, SqliteConnection,
    connection::SimpleConnection,
};
use diesel_builders::{GetColumnExt, GetModel};
use leptos::{prelude::*, view};
use procedure_template_visitor::ProcedureTemplateGraph;
use rosetta_uuid::Uuid;
use serde_json::{Value, json};

#[expect(dead_code, reason = "other test targets use the rest of the bench")]
mod bench;
use bench::{Bench, LabelTubes, label_tubes, night_template, pair, pizza_night};

/// How long node may take to run ELK over one graph.
const ELK_WITHIN: Duration = Duration::from_secs(60);

/// The graph of a pizza with `toppings`, loaded from a fresh replica.
fn pizza(toppings: &[&str]) -> Arc<ProcedureTemplateGraph> {
    Bench::new(toppings).graph
}

/// The key of the root template of `graph`.
fn root(graph: &ProcedureTemplateGraph) -> ProcedureTemplateKey {
    graph.root().template().key()
}

/// The key of the root step of `graph` named `name`.
fn step(graph: &ProcedureTemplateGraph, name: &str) -> ProcedureTemplateStepKey {
    graph
        .root()
        .task_graph()
        .steps()
        .iter()
        .find(|step| step.step().get_column_ref::<procedure_template_steps::name>() == name)
        .unwrap_or_else(|| panic!("the pizza has a step named {name}"))
        .step()
        .key()
}

/// The HTML `view` renders.
fn render(view: impl FnOnce() -> AnyView) -> String {
    Owner::new().with(|| view().to_html())
}

/// The byte offset of `needle` in `html`.
fn at(html: &str, needle: &str) -> usize {
    html.find(needle).unwrap_or_else(|| panic!("{needle} is not in {html}"))
}

#[test]
fn steps_sharing_a_position_share_a_layer() {
    let graph = pizza(&["Add olives", "Add basil"]);
    let layers: Vec<BTreeSet<String>> = layers(graph.root().task_graph())
        .map(|layer| {
            layer
                .iter()
                .map(|step| step.step().get_column::<procedure_template_steps::name>())
                .collect()
        })
        .collect();
    assert_eq!(
        layers,
        [
            BTreeSet::from(["prepare the dough".to_owned()]),
            BTreeSet::from(["Add basil".to_owned(), "Add olives".to_owned()]),
            BTreeSet::from(["bake".to_owned()]),
        ]
    );
}

#[test]
fn a_template_without_steps_has_no_layer() {
    let graph = pizza(&[]);
    let prepare =
        graph.templates().find(|node| node.is_leaf()).expect("the pizza runs leaf templates");
    assert_eq!(layers(prepare.task_graph()).count(), 0);
}

/// The JSON text ELK answers for `request`, run by node over the vendored
/// `elk.bundled.js` the hosts serve.
fn elk(request: &GraphRequest) -> String {
    let script = format!(
        "const ELK = require({:?}); let input = ''; process.stdin.on('data', chunk => input += chunk).on('end', () => new ELK().layout(JSON.parse(input)).then(answer => process.stdout.write(JSON.stringify(answer)), error => {{ console.error(error); process.exit(1); }}));",
        concat!(env!("CARGO_MANIFEST_DIR"), "/vendor/elkjs/elk.bundled.js")
    );
    let mut node = Command::new("node")
        .args(["-e", &script])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("node runs ELK");
    node.stdin.take().unwrap().write_all(request.json().as_bytes()).unwrap();
    let mut stdout = node.stdout.take().unwrap();
    let reader = thread::spawn(move || {
        let mut answer = String::new();
        stdout.read_to_string(&mut answer).map(|_| answer)
    });
    let deadline = Instant::now() + ELK_WITHIN;
    let status = loop {
        if let Some(status) = node.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= deadline {
            node.kill().unwrap();
            panic!("node did not lay out the request within {ELK_WITHIN:?}");
        }
        thread::sleep(Duration::from_millis(20));
    };
    assert!(status.success(), "ELK refused the request");
    reader.join().unwrap().unwrap()
}

/// The layout ELK answers for the root template of `graph` in `direction`,
/// unfolded as `unfolding` asks.
fn laid_out(
    graph: &ProcedureTemplateGraph,
    direction: Direction,
    unfolding: &Unfolding,
) -> GraphLayout {
    let request =
        unfolding.request(graph, root(graph), direction, format!("{direction:?}")).unwrap();
    request.layout(&elk(&request)).unwrap()
}

/// The unfolding `taps` leave, applied in order.
fn unfolded(taps: impl IntoIterator<Item = Tap>) -> Unfolding {
    let mut unfolding = Unfolding::default();
    for tap in taps {
        unfolding.apply(tap);
    }
    unfolding
}

#[test]
fn each_step_lies_beyond_the_steps_it_waits_on() {
    let graph = pizza(&["Add olives", "Add basil"]);
    let task_graph = graph.root().task_graph();
    for direction in [Direction::Right, Direction::Down] {
        let layout = laid_out(&graph, direction, &Unfolding::default());
        for step in task_graph.steps() {
            let after = layout.step(&step.into()).unwrap();
            for predecessor in task_graph.predecessors(step) {
                let before = layout.step(&predecessor.into()).unwrap();
                match direction {
                    Direction::Right => assert!(before.corner.x + before.width <= after.corner.x),
                    Direction::Down => assert!(before.corner.y + before.height <= after.corner.y),
                }
                assert!(
                    layout.order(&predecessor.into(), step).is_some_and(|points| points.len() >= 2)
                );
            }
        }
    }
}

#[test]
fn every_card_sits_apart_inside_the_frame() {
    let graph = pizza(&["Add olives", "Add basil"]);
    let steps = graph.root().task_graph().steps();
    for direction in [Direction::Right, Direction::Down] {
        let layout = laid_out(&graph, direction, &Unfolding::default());
        let frame = layout.frame().unwrap();
        for (index, step) in steps.iter().enumerate() {
            let card = layout.step(&step.into()).unwrap();
            assert!(frame.contains(&card), "{direction:?}");
            for other in &steps[index + 1..] {
                assert!(!card.overlaps(&layout.step(&other.into()).unwrap()), "{direction:?}");
            }
        }
    }
}

#[test]
fn every_binding_runs_between_the_template_slot_and_the_step_port() {
    let graph = pizza(&["Add olives"]);
    for direction in [Direction::Right, Direction::Down] {
        let layout = laid_out(&graph, direction, &Unfolding::default());
        let mut bindings = 0;
        for step in graph.root().task_graph().steps() {
            let child = graph.child_of(step);
            for binding in keys::bindings(step) {
                let child_slot = keys::child_slot(binding);
                let points = layout.binding(&step.into(), child_slot).unwrap();
                let slot = layout.port(&StepPath::default(), keys::parent_slot(binding)).unwrap();
                let port = layout.port(&step.into(), child_slot).unwrap();
                let produced = child
                    .slot(child_slot)
                    .unwrap()
                    .get_column_ref::<procedure_template_slots::role_id>()
                    == "produced";
                let (source, target) = if produced { (port, slot) } else { (slot, port) };
                let touches =
                    |end: Point, port: Point| (end.x - port.x).hypot(end.y - port.y) <= 6.0;
                assert!(
                    touches(points[0], source),
                    "{direction:?} {points:?} starts away from {source:?}"
                );
                assert!(
                    touches(points[points.len() - 1], target),
                    "{direction:?} {points:?} ends away from {target:?}"
                );
                bindings += 1;
            }
        }
        assert!(bindings > 0);
    }
}

#[test]
fn the_phone_layout_fits_a_414_px_column() {
    let graph = pizza(&["Add olives", "Add basil"]);
    let width = laid_out(&graph, Direction::Down, &Unfolding::default()).width;
    assert!(width <= 414.0, "the phone layout is {width} px wide");
    assert_eq!(Direction::for_width(414.0), Direction::Down);
    assert_eq!(Direction::for_width(1024.0), Direction::Right);
}

#[test]
fn an_answer_to_another_request_is_refused() {
    let graph = pizza(&[]);
    let expanded = BTreeSet::new();
    let asked =
        GraphRequest::new(&graph, root(&graph), Direction::Right, "asked".to_owned(), &expanded);
    let other =
        GraphRequest::new(&graph, root(&graph), Direction::Right, "other".to_owned(), &expanded);
    assert!(matches!(asked.layout(&elk(&other)), Err(LayoutError::Answer(_))));
}

#[test]
fn an_answer_lacking_a_step_a_coordinate_or_a_route_is_refused() {
    let graph = pizza(&[]);
    let request = GraphRequest::new(
        &graph,
        root(&graph),
        Direction::Right,
        "asked".to_owned(),
        &BTreeSet::new(),
    );
    let answer: Value = serde_json::from_str(&elk(&request)).unwrap();
    assert!(request.layout(&answer.to_string()).is_ok());
    let breakages: [fn(&mut Value); 3] = [
        |frame| drop(frame["children"].as_array_mut().unwrap().pop()),
        |frame| drop(frame["children"][0].as_object_mut().unwrap().remove("x")),
        |frame| frame["edges"][0]["sections"] = json!([]),
    ];
    for (index, break_frame) in breakages.into_iter().enumerate() {
        let mut broken = answer.clone();
        break_frame(&mut broken["children"][0]);
        assert!(
            matches!(request.layout(&broken.to_string()), Err(LayoutError::Answer(_))),
            "breakage {index} passed"
        );
    }
}

/// The parameters "Label a tube" declares, each as its name, value kind,
/// quantity kind, the column a step fixes it in and the value `label` fixes.
const SETPOINTS: [(&str, &str, &str, &str, &str); 3] = [
    ("temperature", "number", "'temperature'", "number_value", "500.0"),
    ("ink", "text", "NULL", "text_value", "'black'"),
    ("glossy", "boolean", "NULL", "boolean_value", "TRUE"),
];

/// "Label tubes", whose optional step `label` runs "Label a tube" once per
/// tube of its slot `tube` and fixes each of [`SETPOINTS`]. "Label a tube" is
/// deprecated once the parent is published.
fn labels() -> Arc<ProcedureTemplateGraph> {
    Bench::with(|tenant, conn| {
        let namespace = tenant.namespace();
        let organization = tenant.organization();
        let tube = tenant.asset_model("Tube", None, conn);
        let parameters = SETPOINTS.map(|_| Uuid::new_v4());
        let declare = |label: &_, conn: &mut SqliteConnection| {
            let label = GetModel::<procedure_templates::table>::get_model_ref(label).key();
            for (parameter, (name, kind, quantity, _, _)) in parameters.iter().zip(SETPOINTS) {
                conn.batch_execute(&format!(
                    "INSERT INTO procedure_template_parameters
                     (namespace_id, id, organization_namespace_id, organization_id,
                      procedure_template_namespace_id, procedure_template_id, name,
                      value_kind_id, quantity_kind_id)
                     VALUES ({}, {}, {}, '{name}', '{kind}', {quantity});",
                    pair(namespace, *parameter),
                    pair(organization.namespace_id, organization.id),
                    pair(label.namespace_id, label.id),
                ))?;
            }
            Ok(())
        };
        let LabelTubes { label, template, step } = label_tubes(tenant, &tube, declare, conn)?;
        let label = GetModel::<procedure_templates::table>::get_model_ref(&label).key();
        diesel::update(procedure_template_steps::table.find((
            step.parent_template_namespace_id,
            step.parent_template_id,
            step.namespace_id,
            step.id,
        )))
        .set(procedure_template_steps::optional.eq(true))
        .execute(conn)?;
        let parent = GetModel::<procedure_templates::table>::get_model_ref(&template).key();
        for (parameter, (_, kind, _, column, value)) in parameters.iter().zip(SETPOINTS) {
            conn.batch_execute(&format!(
                "INSERT INTO procedure_template_step_parameters
                 (step_namespace_id, step_id, parameter_namespace_id, parameter_id,
                  parent_template_namespace_id, parent_template_id,
                  child_template_namespace_id, child_template_id,
                  child_template_organization_namespace_id,
                  child_template_organization_id, value_kind_id,
                  organization_namespace_id, organization_id, {column})
                 VALUES ({}, {}, {}, {}, {}, '{kind}', {}, {value});",
                pair(step.namespace_id, step.id),
                pair(namespace, *parameter),
                pair(parent.namespace_id, parent.id),
                pair(label.namespace_id, label.id),
                pair(organization.namespace_id, organization.id),
                pair(organization.namespace_id, organization.id),
            ))?;
        }
        template.publish(conn)?;
        diesel::update(procedure_templates::table.find((label.namespace_id, label.id)))
            .set(procedure_templates::state_id.eq("deprecated"))
            .execute(conn)?;
        ProcedureTemplateGraph::new(&template, conn)
    })
    .graph
}

/// The card of the step with id `step` in `html`.
fn card<'html>(html: &'html str, step: &str) -> &'html str {
    let start = at(html, &format!(r#"data-step="{step}""#));
    &html[start..start + html[start..].find("</article>").unwrap()]
}

#[test]
fn a_card_says_its_step_is_optional_repeated_fixed_and_deprecated() {
    let graph = labels();
    let template = root(&graph);
    let layout = Arc::new(laid_out(&graph, Direction::Right, &Unfolding::default()));
    let label = step(&graph, "label").id.to_string();
    let view_graph = Arc::clone(&graph);
    let model_names = Arc::new(BTreeMap::new());
    let html = render(move || {
        view! { <TemplateGraphView graph=view_graph template model_names layout /> }.into_any()
    });
    let card = card(&html, &label);
    for text in [
        ">Label a tube v1, optional, once per tube<",
        "temperature 500",
        "ink black",
        "glossy yes",
        ">deprecated<",
    ] {
        assert!(card.contains(text), "{text} is not on the card {card}");
    }
}

#[test]
fn a_card_names_its_step_its_slots_and_their_models() {
    let graph = pizza(&["Add olives"]);
    let template = root(&graph);
    let layout = Arc::new(laid_out(&graph, Direction::Right, &Unfolding::default()));
    let bake = graph
        .root()
        .task_graph()
        .steps()
        .iter()
        .find(|step| step.step().get_column_ref::<procedure_template_steps::name>() == "bake")
        .unwrap();
    let oven = graph
        .child_of(bake)
        .slots()
        .iter()
        .find(|slot| slot.get_column_ref::<procedure_template_slots::name>() == "oven")
        .unwrap();
    let model_names = Arc::new(BTreeMap::from([(keys::asset_model(oven), "Wood oven".to_owned())]));
    let bake_id = bake.step().key().id.to_string();
    let view_graph = Arc::clone(&graph);
    let html = render(move || {
        view! { <TemplateGraphView graph=view_graph template model_names layout /> }.into_any()
    });
    let card = card(&html, &bake_id);
    for text in [
        ">Procedure<",
        include_str!("../icons/kinds/procedure_templates.svg"),
        ">bake<",
        ">oven<",
        ">Wood oven, 1 or more<",
        ">dough<",
        ">pizza<",
    ] {
        assert!(card.contains(text), "{text} is not on the card {card}");
    }
    for slot in graph.root().slots() {
        let name = slot.get_column::<procedure_template_slots::name>();
        assert!(html.contains(&format!(">{name}</span>")), "the frame lacks the slot {name}");
    }
}

#[test]
fn a_server_render_shows_the_graph_is_being_laid_out() {
    let graph = pizza(&[]);
    let template = root(&graph);
    let model_names = Arc::new(BTreeMap::new());
    let html = render(move || view! { <TemplateGraph graph template model_names /> }.into_any());
    assert!(html.contains(r#"role="status""#) && html.contains("Laying out the steps"), "{html}");
}

/// "Pizza night" of the bench.
fn night() -> Arc<ProcedureTemplateGraph> {
    Bench::with(pizza_night).graph
}

/// The path of the root step of `graph` named `name`.
fn path_of(graph: &ProcedureTemplateGraph, name: &str) -> StepPath {
    StepPath::default().child(step(graph, name))
}

/// "Pizza weekend", whose step `saturday` runs "Pizza night" of the bench
/// with the weekend's brush.
fn pizza_weekend(
    tenant: &Tenant,
    conn: &mut SqliteConnection,
) -> QueryResult<ProcedureTemplateGraph> {
    let namespace = tenant.namespace();
    let brush = tenant.asset_model("Cleaning brush", None, conn);
    let night = night_template(tenant, &brush, conn)?;
    let weekend = tenant.procedure_template("Pizza weekend", conn);
    let weekend_brush = weekend
        .slot(namespace, "brush", &brush, SlotRole::Instrument, 1, Some(1), conn)
        .expect("weekend brush slot");
    let saturday = weekend.step(namespace, &night.template, "saturday", 0, conn).expect("saturday");
    saturday.bind(&night.brush, &weekend_brush, conn).expect("bind the brush");
    weekend.publish(conn)?;
    ProcedureTemplateGraph::new(&weekend, conn)
}

/// The path from "Pizza weekend" to its night's "first pizza".
fn saturday_first(graph: &ProcedureTemplateGraph) -> StepPath {
    let saturday = path_of(graph, "saturday");
    let night = graph.child_of(&graph.root().task_graph().steps()[0]);
    let first = night
        .task_graph()
        .steps()
        .iter()
        .find(|step| {
            step.step().get_column_ref::<procedure_template_steps::name>() == "first pizza"
        })
        .unwrap();
    saturday.child(first.step().key())
}

/// The HTML of the root template of `graph` unfolded as `unfolding` asks,
/// answering taps when `tappable`.
fn drawn(graph: &Arc<ProcedureTemplateGraph>, unfolding: Unfolding, tappable: bool) -> String {
    let layout = Arc::new(laid_out(graph, Direction::Right, &unfolding));
    let template = root(graph);
    let view_graph = Arc::clone(graph);
    render(move || {
        let model_names = Arc::new(BTreeMap::new());
        let unfolding = Arc::new(unfolding);
        if tappable {
            let on_tap = Callback::new(|_: Tap| {});
            view! { <TemplateGraphView graph=view_graph template model_names layout unfolding on_tap /> }
                .into_any()
        } else {
            view! { <TemplateGraphView graph=view_graph template model_names layout unfolding /> }
                .into_any()
        }
    })
}

#[test]
fn two_steps_running_one_template_expand_into_frames_of_their_own() {
    let graph = night();
    let pizzas = [path_of(&graph, "first pizza"), path_of(&graph, "second pizza")];
    let unfolding = unfolded(pizzas.clone().map(Tap::Expand));
    let first = &graph.root().task_graph().steps()[0];
    let pizza = graph.child_of(first);
    for direction in [Direction::Right, Direction::Down] {
        let layout = laid_out(&graph, direction, &unfolding);
        let frames = pizzas.clone().map(|path| layout.step(&path).unwrap());
        assert!(!frames[0].overlaps(&frames[1]), "{direction:?}");
        for (path, frame) in pizzas.iter().zip(frames) {
            for slot in pizza.slots() {
                assert!(layout.slot_label(path, slot.key()).is_some(), "{direction:?}");
            }
            for inner in pizza.task_graph().steps() {
                let inner_path = path.child(inner.step().key());
                let card = layout.step(&inner_path).unwrap();
                assert!(frame.contains(&card), "{direction:?}");
                assert!(card.corner.y >= frame.corner.y + header_height(false), "{direction:?}");
                for binding in keys::bindings(inner) {
                    let points = layout.binding(&inner_path, keys::child_slot(binding)).unwrap();
                    let ends = [points[0], points[points.len() - 1]];
                    let frame_port = layout.port(path, keys::parent_slot(binding)).unwrap();
                    let card_port = layout.port(&inner_path, keys::child_slot(binding)).unwrap();
                    for port in [frame_port, card_port] {
                        assert!(
                            ends.iter().any(|end| (end.x - port.x).hypot(end.y - port.y) <= 6.0),
                            "{direction:?} {points:?} misses {port:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_step_whose_template_has_no_steps_stays_a_card() {
    let graph = night();
    let clean = path_of(&graph, "clean the oven");
    let layout = laid_out(&graph, Direction::Right, &unfolded([Tap::Expand(clean.clone())]));
    let brush = graph.child_of(&graph.root().task_graph().steps()[2]).slots()[0].key();
    assert!(layout.slot_label(&clean, brush).is_none());
    assert_eq!(layout.step(&clean).unwrap().height, card_height(false, 1));
}

#[test]
fn an_expanded_step_shows_its_header_and_child_cards_and_only_expandable_cards_take_a_tap() {
    let graph = night();
    let first = path_of(&graph, "first pizza");
    let prepare = graph
        .child_of(&graph.root().task_graph().steps()[0])
        .task_graph()
        .steps()
        .iter()
        .find(|step| {
            step.step().get_column_ref::<procedure_template_steps::name>() == "prepare the dough"
        })
        .unwrap()
        .step()
        .key();
    let html = drawn(&graph, unfolded([Tap::Expand(first.clone())]), true);
    let header = &html[at(&html, &format!(r#"data-expanded="{first}""#))..];
    assert!(header.contains(r#"aria-label="Open first pizza full screen""#), "{header}");
    assert!(header.contains(r#"aria-label="Fold first pizza""#), "{header}");
    assert!(
        !html.contains(&format!(r#"data-step="{first}""#)),
        "the expanded step still has its card"
    );
    let inner = card(&html, &first.child(prepare).to_string());
    assert!(inner.contains(">prepare the dough<"), "{inner}");
    let second = card(&html, &path_of(&graph, "second pizza").to_string());
    assert!(second.contains(r#"role="button""#) && second.contains(r#"aria-expanded="false""#));
    let clean = card(&html, &path_of(&graph, "clean the oven").to_string());
    assert!(!clean.contains(r#"role="button""#), "{clean}");
}

#[test]
fn folding_a_step_folds_the_steps_expanded_inside_it() {
    let graph = Bench::with(pizza_weekend).graph;
    let saturday = path_of(&graph, "saturday");
    let first = saturday_first(&graph);
    let nested = [Tap::Expand(saturday.clone()), Tap::Expand(first.clone())];
    let html = drawn(&graph, unfolded(nested.clone()), true);
    assert!(html.contains(&format!(r#"data-expanded="{first}""#)), "{html}");
    let refolded = nested.into_iter().chain([Tap::Fold(saturday.clone()), Tap::Expand(saturday)]);
    let html = drawn(&graph, unfolded(refolded), true);
    assert!(!html.contains(&format!(r#"data-expanded="{first}""#)), "{html}");
    let card = card(&html, &first.to_string());
    assert!(card.contains(r#"role="button""#), "{card}");
}

#[test]
fn an_opened_step_shows_its_template_with_its_expanded_steps_under_the_path_back() {
    let graph = Bench::with(pizza_weekend).graph;
    let saturday = path_of(&graph, "saturday");
    let first = saturday_first(&graph);
    let below = first.below(&saturday).unwrap();
    let taps = [Tap::Expand(saturday.clone()), Tap::Expand(first), Tap::Open(saturday)];
    let html = drawn(&graph, unfolded(taps.clone()), true);
    let trail = &html[at(&html, r#"aria-label="Template path""#)..at(&html, "</nav>")];
    assert!(
        trail.contains(r#"<button type="button""#) && trail.contains(">Pizza weekend<"),
        "{trail}"
    );
    assert!(trail.contains(r#"aria-current="page""#) && trail.contains(">saturday<"), "{trail}");
    assert!(html.contains(">Pizza night</h3>"), "{html}");
    assert!(html.contains(&format!(r#"data-expanded="{below}""#)), "{html}");
    let html = drawn(&graph, unfolded(taps), false);
    let trail = &html[at(&html, r#"aria-label="Template path""#)..at(&html, "</nav>")];
    assert!(!trail.contains("<button") && trail.contains(">Pizza weekend<"), "{trail}");
}

#[test]
fn a_path_leaving_the_graph_asks_for_no_layout() {
    let graph = night();
    let elsewhere = path_of(&labels(), "label");
    let unfolding = unfolded([Tap::Open(elsewhere)]);
    assert!(unfolding.request(&graph, root(&graph), Direction::Right, "away".to_owned()).is_none());
}

#[test]
fn the_slot_list_groups_slots_by_role_in_role_order() {
    let graph = pizza(&[]);
    let template = root(&graph);
    let model_names = Arc::new(BTreeMap::new());
    let html = render(move || view! { <SlotList graph template model_names /> }.into_any());
    assert!(!html.contains(r#"data-role="input""#));
    let consumed = at(&html, r#"data-role="consumed""#);
    let produced = at(&html, r#"data-role="produced""#);
    let intermediate = at(&html, r#"data-role="intermediate""#);
    let instrument = at(&html, r#"data-role="instrument""#);
    assert!(consumed < produced && produced < intermediate && intermediate < instrument);
    assert!((consumed..produced).contains(&at(&html, ">flour<")));
    assert!((produced..intermediate).contains(&at(&html, ">pizza<")));
    assert!((intermediate..instrument).contains(&at(&html, ">dough<")));
    assert!(instrument < at(&html, ">oven<"));
}

#[test]
fn a_slot_count_reads_as_its_bounds() {
    assert_eq!(count_label(1, Some(1)), "exactly 1");
    assert_eq!(count_label(0, Some(3)), "0 to 3");
    assert_eq!(count_label(2, None), "2 or more");
}

#[test]
fn the_binding_view_pairs_each_child_slot_with_its_parent_slot() {
    let graph = pizza(&[]);
    let template = root(&graph);
    let step = step(&graph, "bake");
    let html = render(move || view! { <BindingView graph template step /> }.into_any());
    for slot in ["dough", "pizza", "oven"] {
        assert!(html.contains(&format!("<td>{slot}</td><td>{slot}</td>")), "{html}");
    }
    assert_eq!(html.matches("<tr>").count(), 4);
}

#[test]
fn a_step_shows_only_the_bindings_of_the_template_it_runs() {
    let graph = Bench::with(|tenant, conn| {
        let namespace = tenant.namespace();
        let organization = tenant.organization();
        let tube = tenant.asset_model("Tube", None, conn);
        let LabelTubes { template, step, .. } = label_tubes(tenant, &tube, |_, _| Ok(()), conn)?;
        let print = tenant.procedure_template("Print a label", conn);
        let printed = print
            .slot(namespace, "printed tube", &tube, SlotRole::Input, 1, Some(1), conn)
            .expect("printed slot");
        print.publish(conn)?;
        let child = GetModel::<procedure_templates::table>::get_model_ref(&print).key();
        let organization = pair(organization.namespace_id, organization.id);
        conn.batch_execute(&format!(
            "INSERT INTO procedure_template_step_alternatives
             (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id,
              child_template_namespace_id, child_template_id,
              child_template_organization_namespace_id, child_template_organization_id,
              organization_namespace_id, organization_id, position)
             VALUES ({}, {}, {}, {organization}, {organization}, 1);",
            pair(step.namespace_id, step.id),
            pair(step.parent_template_namespace_id, step.parent_template_id),
            pair(child.namespace_id, child.id),
        ))?;
        let row: ProcedureTemplateStep = procedure_template_steps::table
            .find((
                step.parent_template_namespace_id,
                step.parent_template_id,
                step.namespace_id,
                step.id,
            ))
            .first(conn)?;
        let tubes = ProcedureTemplateGraph::new(&template, conn)?.root().slots()[0].clone();
        row.bind(&printed, &tubes, conn).expect("bind the printed tube");
        ProcedureTemplateGraph::new(&template, conn)
    })
    .graph;
    let label = &graph.root().task_graph().steps()[0];
    assert_eq!(label.bindings().len(), 2);
    assert_eq!(keys::bindings(label).count(), 1);
    laid_out(&graph, Direction::Right, &Unfolding::default());
    let (template, step) = (root(&graph), label.step().key());
    let html = render(move || view! { <BindingView graph template step /> }.into_any());
    assert!(html.contains("<td>tube</td><td>tube</td>"), "{html}");
    assert!(!html.contains("printed tube"), "{html}");
}
