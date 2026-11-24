//! The read-only template views over the pizza template of `aps-test-utils`.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use aps_procedure_templates::{procedure_template_steps, procedure_templates};
use aps_test_utils::{Replica, Tenant};
use aps_ui_components::components::{BindingView, SlotList, TemplateGraph, count_label, layers};
use diesel_builders::GetColumnExt;
use leptos::prelude::*;
use procedure_template_visitor::ProcedureTemplateGraph;
use rosetta_uuid::Uuid;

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

/// The identifier of the root template of `graph`.
fn root(graph: &ProcedureTemplateGraph) -> Uuid {
    graph.root().template().get_column::<procedure_templates::id>()
}

/// The identifier of the root step of `graph` named `name`.
fn step(graph: &ProcedureTemplateGraph, name: &str) -> Uuid {
    graph
        .root()
        .task_graph()
        .steps()
        .iter()
        .find(|step| step.step().get_column_ref::<procedure_template_steps::name>() == name)
        .unwrap_or_else(|| panic!("the pizza has a step named {name}"))
        .step()
        .get_column::<procedure_template_steps::id>()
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

#[test]
fn the_graph_draws_each_layer_after_the_one_before() {
    let graph = pizza(&["Add olives", "Add basil"]);
    let template = root(&graph);
    let html = render(move || view! { <TemplateGraph graph template /> }.into_any());
    let first = at(&html, r#"data-layer="0""#);
    let second = at(&html, r#"data-layer="1""#);
    let third = at(&html, r#"data-layer="2""#);
    assert!((first..second).contains(&at(&html, "prepare the dough")));
    assert!((second..third).contains(&at(&html, ">Add olives<")));
    assert!((second..third).contains(&at(&html, ">Add basil<")));
    assert!(third < at(&html, ">bake<"));
    assert!(html.contains("after prepare the dough"));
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
