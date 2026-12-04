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
    aps_resources::{ProcedureTemplateKey, ProcedureTemplateStepKey},
    procedure_template_slots, procedure_template_steps,
};
use aps_test_utils::{Replica, Tenant};
use aps_ui_components::{
    components::{
        BindingView, Direction, GraphLayout, GraphRequest, LayoutError, Point, SlotList,
        TemplateGraph, TemplateGraphView, count_label, layers,
    },
    run::keys,
};
use diesel_builders::GetColumnExt;
use leptos::prelude::*;
use procedure_template_visitor::ProcedureTemplateGraph;

/// How long node may take to run ELK over one graph.
const ELK_WITHIN: Duration = Duration::from_secs(60);

/// The graph of a pizza with `toppings`, loaded from a fresh replica.
fn pizza(toppings: &[&str]) -> Arc<ProcedureTemplateGraph> {
    let mut replica = Replica::new();
    let tenant = replica.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
    replica.act_as(Some(tenant.user()));
    Arc::new(
        replica
            .write(|conn| {
                let pizza = tenant.pizza(toppings, conn);
                ProcedureTemplateGraph::new(pizza.template(), conn)
            })
            .unwrap(),
    )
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
            panic!("node did not lay out request {} within {ELK_WITHIN:?}", request.id());
        }
        thread::sleep(Duration::from_millis(20));
    };
    assert!(status.success(), "ELK refused request {}", request.id());
    reader.join().unwrap().unwrap()
}

/// The layout ELK answers for the root template of `graph` in `direction`.
fn laid_out(graph: &ProcedureTemplateGraph, direction: Direction) -> GraphLayout {
    let request = GraphRequest::new(graph, root(graph), direction, format!("{direction:?}"));
    request.layout(&elk(&request)).unwrap()
}

#[test]
fn each_step_lies_beyond_the_steps_it_waits_on() {
    let graph = pizza(&["Add olives", "Add basil"]);
    let task_graph = graph.root().task_graph();
    for direction in [Direction::Right, Direction::Down] {
        let layout = laid_out(&graph, direction);
        for step in task_graph.steps() {
            let after = layout.step(step).unwrap();
            for predecessor in task_graph.predecessors(step) {
                let before = layout.step(predecessor).unwrap();
                match direction {
                    Direction::Right => assert!(before.corner.x + before.width <= after.corner.x),
                    Direction::Down => assert!(before.corner.y + before.height <= after.corner.y),
                }
                assert!(layout.order(predecessor, step).is_some_and(|points| points.len() >= 2));
            }
        }
    }
}

#[test]
fn every_card_sits_apart_inside_the_frame() {
    let graph = pizza(&["Add olives", "Add basil"]);
    let steps = graph.root().task_graph().steps();
    for direction in [Direction::Right, Direction::Down] {
        let layout = laid_out(&graph, direction);
        let frame = layout.frame().unwrap();
        for (index, step) in steps.iter().enumerate() {
            let card = layout.step(step).unwrap();
            assert!(frame.contains(&card), "{direction:?}");
            for other in &steps[index + 1..] {
                assert!(!card.overlaps(&layout.step(other).unwrap()), "{direction:?}");
            }
        }
    }
}

#[test]
fn every_binding_runs_between_the_template_slot_and_the_step_port() {
    let graph = pizza(&["Add olives"]);
    for direction in [Direction::Right, Direction::Down] {
        let layout = laid_out(&graph, direction);
        let mut bindings = 0;
        for step in graph.root().task_graph().steps() {
            let child = graph.child_of(step);
            for binding in step.bindings() {
                let child_slot = keys::child_slot(binding);
                let points = layout.binding(step, child_slot).unwrap();
                let slot = layout.slot(keys::parent_slot(binding)).unwrap();
                let port = layout.port(step, child_slot).unwrap();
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
    let width = laid_out(&graph, Direction::Down).width;
    assert!(width <= 414.0, "the phone layout is {width} px wide");
    assert_eq!(Direction::for_width(414.0), Direction::Down);
    assert_eq!(Direction::for_width(1024.0), Direction::Right);
}

#[test]
fn an_answer_to_another_request_is_refused() {
    let graph = pizza(&[]);
    let asked = GraphRequest::new(&graph, root(&graph), Direction::Right, "asked".to_owned());
    let other = GraphRequest::new(&graph, root(&graph), Direction::Right, "other".to_owned());
    assert!(matches!(asked.layout(&elk(&other)), Err(LayoutError::Answer(_))));
}

#[test]
fn a_card_names_its_step_its_slots_and_their_models() {
    let graph = pizza(&["Add olives"]);
    let template = root(&graph);
    let layout = Arc::new(laid_out(&graph, Direction::Right));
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
    let model_names = Arc::new(BTreeMap::from([(oven.asset_model_key(), "Wood oven".to_owned())]));
    let bake_id = bake.step().key().id.to_string();
    let view_graph = Arc::clone(&graph);
    let html = render(move || {
        view! { <TemplateGraphView graph=view_graph template model_names layout /> }.into_any()
    });
    let card = at(&html, &format!(r#"data-step="{bake_id}""#));
    let end = card + html[card..].find("</article>").unwrap();
    let card = &html[card..end];
    for text in [">bake<", ">oven<", ">Wood oven, 1 or more<", ">dough<", ">pizza<"] {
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
