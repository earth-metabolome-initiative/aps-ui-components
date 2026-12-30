//! The steps of the pizza template of `aps-test-utils`, each dispatched to
//! the UI whose pattern of steps matches longest.

use std::sync::Arc;

use aps::{
    TableKind, TableNameAncestor, aps_procedure_templates::ProcedureTemplateKey,
    procedure_template_steps, table_name_ancestors,
};
use aps_ui_components::dispatch::{
    Element, KindHierarchy, Pattern, PatternError, Registry, Unit, dispatch,
};
use diesel::RunQueryDsl;
use diesel_builders::prelude::*;
use procedure_template_visitor::StepNode;

#[expect(dead_code, reason = "other test targets use the rest of the bench")]
mod bench;

use bench::{Bench, PREPARE};

/// The kind every pizza template has, the untyped template table.
const UNTYPED: TableKind = TableKind::ProcedureTemplates;

impl Bench {
    /// The kind hierarchy the store holds.
    fn kinds(&mut self) -> KindHierarchy {
        let rows: Vec<TableNameAncestor> =
            table_name_ancestors::table.load(self.store.connection()).unwrap();
        KindHierarchy::new(&rows)
    }

    /// The step `name` of the root template.
    fn node(&self, name: &str) -> &StepNode {
        let key = self.step(name);
        self.graph.root().task_graph().steps().iter().find(|node| node.step().key() == key).unwrap()
    }

    /// The template the root step `name` runs.
    fn runs(&self, name: &str) -> ProcedureTemplateKey {
        self.graph.child_of(self.node(name)).template().key()
    }

    /// The element matching the root step `name` alone.
    fn element(&self, name: &str) -> Element {
        Element::kind(UNTYPED).pinned(self.runs(name))
    }
}

/// The steps of each unit [`dispatch`] makes of the root template of
/// `bench` over `registry`, by name, a matched unit naming its UI first.
fn units(bench: &mut Bench, registry: &Registry<&'static str>) -> Vec<Vec<String>> {
    let kinds = bench.kinds();
    let graph = Arc::clone(&bench.graph);
    dispatch(registry, &kinds, &graph, graph.root())
        .into_iter()
        .map(|unit| {
            match unit {
                Unit::Matched { ui, steps } => {
                    std::iter::once((*ui).to_owned())
                        .chain(steps.iter().map(|step| name(step)))
                        .collect()
                }
                Unit::Step(step) => vec![name(step)],
            }
        })
        .collect()
}

/// The name of `step`.
fn name(step: &StepNode) -> String {
    step.step().get_column::<procedure_template_steps::name>()
}

/// `names` as owned strings.
fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// The pattern of `elements` with `edges` between their indices.
fn pattern(elements: Vec<Element>, edges: &[(usize, usize)]) -> Pattern {
    Pattern::new(elements, edges.to_vec()).unwrap()
}

#[test]
fn without_a_pattern_each_step_is_a_unit_of_its_own_in_position_order() {
    let mut bench = Bench::new(&["Add basil"]);
    assert_eq!(
        units(&mut bench, &Registry::default()),
        [owned(&[PREPARE]), owned(&["Add basil"]), owned(&["bake"])]
    );
}

#[test]
fn the_longest_whole_match_takes_its_steps_whatever_the_registration_order() {
    let mut bench = Bench::new(&["Add basil", "Add olives"]);
    let [dough, basil, bake] = [PREPARE, "Add basil", "bake"].map(|name| bench.element(name));
    let mut registry = Registry::default();
    registry.register(pattern(vec![dough.clone(), basil.clone(), bake], &[(0, 1), (1, 2)]), "long");
    registry.register(pattern(vec![dough, basil], &[(0, 1)]), "short");
    assert_eq!(
        units(&mut bench, &registry),
        [owned(&["long", PREPARE, "Add basil", "bake"]), owned(&["Add olives"])]
    );
}

#[test]
fn a_pattern_with_parallel_branches_matches_steps_running_side_by_side() {
    let mut bench = Bench::new(&["Add basil", "Add olives"]);
    let elements = [PREPARE, "Add basil", "Add olives", "bake"].map(|name| bench.element(name));
    let mut registry = Registry::default();
    registry.register(pattern(elements.to_vec(), &[(0, 1), (0, 2), (1, 3), (2, 3)]), "diamond");
    let mut units = units(&mut bench, &registry);
    units[0][2..4].sort();
    assert_eq!(units, [owned(&["diamond", PREPARE, "Add basil", "Add olives", "bake"])]);
}

#[test]
fn of_two_equal_matches_the_later_registration_wins() {
    let mut bench = Bench::new(&["Add basil"]);
    let [dough, basil] = [PREPARE, "Add basil"].map(|name| bench.element(name));
    let mut registry = Registry::default();
    registry.register(pattern(vec![dough.clone(), basil.clone()], &[(0, 1)]), "default");
    registry.register(pattern(vec![dough, basil], &[(0, 1)]), "override");
    assert_eq!(
        units(&mut bench, &registry),
        [owned(&["override", PREPARE, "Add basil"]), owned(&["bake"])]
    );
}

#[test]
fn a_pattern_found_only_in_part_takes_nothing() {
    let mut bench = Bench::new(&["Add basil", "Add olives"]);
    let [basil, olives] = ["Add basil", "Add olives"].map(|name| bench.element(name));
    let mut registry = Registry::default();
    registry.register(pattern(vec![basil, olives], &[(0, 1)]), "toppings in a row");
    let mut units = units(&mut bench, &registry);
    units[1..3].sort();
    assert_eq!(
        units,
        [owned(&[PREPARE]), owned(&["Add basil"]), owned(&["Add olives"]), owned(&["bake"])]
    );
}

#[test]
fn a_kind_matches_its_own_steps_and_those_of_the_kinds_extending_it() {
    let mut bench = Bench::new(&["Add basil"]);
    let kinds = bench.kinds();
    assert!(kinds.extends(TableKind::StorageProcedureTemplates, UNTYPED));
    assert!(kinds.extends(UNTYPED, UNTYPED));
    assert!(!kinds.extends(UNTYPED, TableKind::StorageProcedureTemplates));
    let mut registry = Registry::default();
    registry.register(pattern(vec![Element::kind(UNTYPED)], &[]), "any step");
    registry.register(
        pattern(vec![Element::kind(TableKind::StorageProcedureTemplates)], &[]),
        "storing",
    );
    assert_eq!(
        units(&mut bench, &registry),
        [
            owned(&["any step", PREPARE]),
            owned(&["any step", "Add basil"]),
            owned(&["any step", "bake"])
        ]
    );
}

#[test]
fn a_pattern_is_a_dag_over_its_own_elements() {
    let element = || Element::kind(UNTYPED);
    assert_eq!(Pattern::new(Vec::new(), Vec::new()).unwrap_err(), PatternError::Empty);
    assert_eq!(
        Pattern::new(vec![element()], vec![(0, 1)]).unwrap_err(),
        PatternError::NoSuchElement { index: 1 }
    );
    assert_eq!(
        Pattern::new(vec![element(), element()], vec![(0, 1), (1, 0)]).unwrap_err(),
        PatternError::Cycle
    );
}
