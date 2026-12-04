//! The run view over runs of the pizza template of `aps-test-utils`, of a
//! template labelling each of its tubes and of one making a pizza as a step,
//! each step dispatched to the UI whose pattern of steps matches longest.

use std::{collections::BTreeMap, sync::Arc};

use aps::{
    TableNameAncestor,
    aps_assets::AssetKey,
    aps_procedures::ProcedureKey,
    aps_resources::{AssetModelKey, ProcedureTemplateKey},
    assets, procedure_template_steps, resources, table_name_ancestors,
};
use aps_traits::{ProcedureTemplateNode, ProcedureTemplateStepNode, SlotRole};
use aps_ui_components::{
    components::{Matched, MatchedUi, RunView},
    dispatch::{Element, KindHierarchy, Pattern, PatternError, Registry, Unit, dispatch},
    run::{Holding, Run, RunScope, keys},
};
use diesel::{ExpressionMethods, QueryDsl, RunQueryDsl, SqliteConnection};
use diesel_builders::prelude::*;
use leptos::{prelude::*, view};
use procedure_template_visitor::{ProcedureTemplateGraph, StepNode};
use rosetta_utc::TimestampUTC;
use rosetta_uuid::Uuid;

#[expect(dead_code, reason = "the run-model tests use the rest of the bench")]
#[path = "run_model/bench.rs"]
mod bench;

/// The store every bench of this target acts on.
use aps_test_utils::Replica as Store;
use bench::{Bench, PREPARE};

/// The connection of [`Store`].
type StoreConnection = SqliteConnection;

/// The kind every pizza template has, the untyped template table.
const UNTYPED: &str = "procedure_templates";

impl Bench {
    /// A bench holding "Label tubes", whose slot `tube` takes any number of
    /// tubes and whose step `label` runs "Label a tube" once per tube.
    fn labels() -> Self {
        Self::with(|tenant, conn| {
            let namespace = tenant.namespace();
            let tube = tenant.asset_model("Tube", None, conn);
            let label = tenant.procedure_template("Label a tube", conn);
            let labelled = label
                .slot(namespace, "tube", &tube, SlotRole::Input, 1, Some(1), conn)
                .expect("label slot");
            label.publish(conn)?;
            let template = tenant.procedure_template("Label tubes", conn);
            let tubes = template
                .slot(namespace, "tube", &tube, SlotRole::Input, 1, None, conn)
                .expect("tubes slot");
            let step = template.step(namespace, &label, "label", 0, conn).expect("label step");
            step.bind(&labelled, &tubes, conn).expect("bind the labelled tube");
            let (step, tubes) = (step.key(), tubes.key());
            diesel::update(procedure_template_steps::table.find((step.namespace_id, step.id)))
                .set((
                    procedure_template_steps::repeat_slot_namespace_id.eq(Some(tubes.namespace_id)),
                    procedure_template_steps::repeat_slot_id.eq(Some(tubes.id)),
                ))
                .execute(conn)?;
            template.publish(conn)?;
            ProcedureTemplateGraph::new(&template, conn)
        })
    }

    /// A bench holding "Pizza night", whose one step `make the pizza` runs
    /// the pizza with basil, a template with steps of its own.
    fn pizza_night() -> Self {
        Self::with(|tenant, conn| {
            let pizza = tenant.pizza(&["Add basil"], conn);
            let night = tenant.procedure_template("Pizza night", conn);
            night
                .step(tenant.namespace(), pizza.template(), "make the pizza", 0, conn)
                .expect("pizza step");
            night.publish(conn)?;
            ProcedureTemplateGraph::new(&night, conn)
        })
    }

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
    assert!(kinds.extends("storage_procedure_templates", UNTYPED));
    assert!(kinds.extends(UNTYPED, UNTYPED));
    assert!(!kinds.extends(UNTYPED, "storage_procedure_templates"));
    let mut registry = Registry::default();
    registry.register(pattern(vec![Element::kind(UNTYPED)], &[]), "any step");
    registry.register(pattern(vec![Element::kind("storage_procedure_templates")], &[]), "storing");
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

/// The HTML [`RunView`] renders of `run` at the procedure `procedure`, the
/// UIs of `registry` taking the steps they match and `asset_names` naming the
/// assets of repeated runs.
fn render(
    bench: &mut Bench,
    run: Run,
    procedure: ProcedureKey,
    registry: Registry<MatchedUi>,
    asset_names: BTreeMap<AssetKey, String>,
) -> String {
    let graph = Arc::clone(&bench.graph);
    let kinds = Arc::new(bench.kinds());
    let registry = Arc::new(registry);
    Owner::new().with(move || {
        let run = Signal::stored(run);
        let asset_names = Signal::stored(asset_names);
        let on_select = Callback::new(|_: ProcedureKey| ());
        view! { <RunView graph run procedure registry kinds asset_names on_select /> }.to_html()
    })
}

/// The byte offset of `needle` in `html`.
fn at(html: &str, needle: &str) -> usize {
    html.find(needle).unwrap_or_else(|| panic!("{needle} is not in {html}"))
}

/// The card of the procedure `id` in `html`, up to the next card.
fn card(html: &str, id: ProcedureKey) -> &str {
    let start = at(html, &format!(r#"data-procedure="{}""#, id.id));
    let rest = &html[start..];
    let end = rest[1..].find("data-procedure=").map_or(rest.len(), |offset| offset + 1);
    &rest[..end]
}

#[test]
fn each_step_shows_its_situation_and_what_it_waits_on() {
    let mut bench = Bench::new(&["Add basil"]);
    let root = bench.start();
    let [dough, basil] = [PREPARE, "Add basil"].map(|name| bench.procedure(root, name));
    let run = bench.run(root);
    let html = render(&mut bench, run, root, Registry::default(), BTreeMap::new());
    assert!(card(&html, dough).contains(r#"data-situation="ready""#), "{html}");
    let basil = card(&html, basil);
    assert!(basil.contains(r#"data-situation="blocked""#), "{basil}");
    assert!(basil.contains(&format!("waiting on {PREPARE}")), "{basil}");
}

#[test]
fn a_matched_ui_stands_where_the_cards_of_its_steps_would() {
    let mut bench = Bench::new(&["Add basil"]);
    let root = bench.start();
    let [dough, basil, bake] =
        [PREPARE, "Add basil", "bake"].map(|name| bench.procedure(root, name));
    let elements = vec![bench.element(PREPARE), bench.element("Add basil")];
    let mut registry: Registry<MatchedUi> = Registry::default();
    registry.register(
        pattern(elements, &[(0, 1)]),
        Arc::new(|matched: Matched| {
            let steps = matched.steps.len().to_string();
            view! { <p data-ui="dough and basil" data-steps=steps></p> }.into_any()
        }),
    );
    let run = bench.run(root);
    let html = render(&mut bench, run, root, registry, BTreeMap::new());
    assert!(html.contains(r#"data-ui="dough and basil" data-steps="2""#), "{html}");
    for procedure in [dough, basil] {
        assert!(!html.contains(&format!(r#"data-procedure="{}""#, procedure.id)), "{html}");
    }
    assert!(card(&html, bake).contains(r#"data-situation="blocked""#));
}

/// Inserts into the project of `scope` the asset `name` of the plain asset
/// model `model`, created by the scope's author.
fn asset(
    scope: RunScope,
    model: AssetModelKey,
    name: &str,
    conn: &mut StoreConnection,
) -> AssetKey {
    let key = AssetKey { namespace_id: scope.author.namespace, id: Uuid::new_v4() };
    assets::table::try_builder()
        .unwrap()
        .set_column::<resources::namespace_id>(key.namespace_id)
        .set_column::<resources::id>(key.id)
        .set_column::<resources::organization_namespace_id>(scope.organization.namespace_id)
        .set_column::<resources::organization_id>(scope.organization.id)
        .set_column::<resources::parent_namespace_id>(Some(scope.project.namespace_id))
        .set_column::<resources::parent_id>(Some(scope.project.id))
        .set_column::<resources::created_by_id>(Some(scope.author.user))
        .set_column::<assets::organization_namespace_id>(scope.organization.namespace_id)
        .set_column::<assets::organization_id>(scope.organization.id)
        .set_column::<assets::project_namespace_id>(scope.project.namespace_id)
        .set_column::<assets::project_id>(scope.project.id)
        .set_column::<assets::table_name_id>("assets".to_owned())
        .set_column::<assets::model_namespace_id>(model.namespace_id)
        .set_column::<assets::model_id>(model.id)
        .try_set_column::<assets::name>(name.to_owned())
        .unwrap()
        .insert(conn)
        .unwrap();
    key
}

#[test]
fn each_run_of_a_repeated_step_is_named_by_the_asset_it_repeats_over() {
    let mut bench = Bench::labels();
    let root = bench.start();
    let author = bench.scope.author;
    let (tubes, holding) = bench.slot(root, root, "tube");
    let scope = bench.scope;
    let names = ["tube A", "tube B"];
    let assets = names
        .map(|name| bench.store.write(|conn| Ok(asset(scope, holding.model, name, conn))).unwrap());
    for asset in assets {
        let holding = Holding { asset: Some(asset), ..holding };
        bench.act(root, |run, conn| run.bind(root, tubes, holding, author, conn)).unwrap();
    }
    let run = bench.run(root);
    let asset_names = assets.into_iter().zip(names.map(str::to_owned)).collect();
    let html = render(&mut bench, run, root, Registry::default(), asset_names);
    assert_eq!(html.matches("data-procedure=").count(), 2, "{html}");
    for name in names {
        assert!(html.contains(&format!(">{name}<")), "{html}");
    }
}

#[test]
fn the_runs_of_a_repeated_step_follow_their_asset_names_numbers_by_value_unnamed_last() {
    let mut bench = Bench::labels();
    let root = bench.start();
    let author = bench.scope.author;
    let (tubes, holding) = bench.slot(root, root, "tube");
    let scope = bench.scope;
    let names = ["tube 10", "tube B", "tube 2", "tube", "tube 02", "tube A", "tube 1"];
    let labelled = names
        .map(|name| bench.store.write(|conn| Ok(asset(scope, holding.model, name, conn))).unwrap());
    let unlabelled = ["first unnamed", "second unnamed"]
        .map(|name| bench.store.write(|conn| Ok(asset(scope, holding.model, name, conn))).unwrap());
    for asset in labelled.into_iter().chain(unlabelled) {
        let holding = Holding { asset: Some(asset), ..holding };
        bench.act(root, |run, conn| run.bind(root, tubes, holding, author, conn)).unwrap();
    }
    let run = bench.run(root);
    let asset_names = labelled.into_iter().zip(names.map(str::to_owned)).collect();
    let html = render(&mut bench, run, root, Registry::default(), asset_names);
    let order = ["tube", "tube 1", "tube 02", "tube 2", "tube 10", "tube A", "tube B"];
    let offsets: Vec<usize> = order.iter().map(|name| at(&html, &format!(">{name}<"))).collect();
    assert!(offsets.is_sorted(), "{html}");
    let after_labelled = &html[at(&html, ">tube B<")..];
    assert_eq!(after_labelled.matches("data-procedure=").count(), unlabelled.len(), "{html}");
}

#[test]
fn a_retried_step_counts_the_attempts_aborted_before_it() {
    let mut bench = Bench::new(&["Add basil"]);
    let root = bench.start();
    let author = bench.scope.author;
    let dough = bench.procedure(root, PREPARE);
    bench.act(root, |run, conn| run.start(dough, TimestampUTC::now(), author.user, conn)).unwrap();
    bench.act(root, |run, conn| run.abort(dough, TimestampUTC::now(), conn)).unwrap();
    bench.act(root, |run, conn| run.retry(dough, author, conn)).unwrap();
    let retried = bench.procedure(root, PREPARE);
    let run = bench.run(root);
    let html = render(&mut bench, run, root, Registry::default(), BTreeMap::new());
    assert_eq!(html.matches(&format!(r#"data-step="{}""#, bench.step(PREPARE).id)).count(), 1);
    let retried = card(&html, retried);
    assert!(retried.contains(r#"data-situation="ready""#), "{retried}");
    assert!(retried.contains("attempt 2"), "{retried}");
}

#[test]
fn a_step_skipped_against_its_template_shows_as_a_deviation_with_its_reason() {
    let mut bench = Bench::new(&["Add basil"]);
    let root = bench.start();
    let basil = bench.procedure(root, "Add basil");
    bench
        .act(root, |run, conn| run.skip(basil, TimestampUTC::now(), Some("out of basil"), conn))
        .unwrap();
    let run = bench.run(root);
    let html = render(&mut bench, run, root, Registry::default(), BTreeMap::new());
    let basil = card(&html, basil);
    assert!(basil.contains(r#"data-situation="skipped""#), "{basil}");
    assert!(basil.contains("deviation: out of basil"), "{basil}");
}

#[test]
fn a_deeper_level_draws_its_own_steps_under_a_breadcrumb_to_the_root() {
    let mut bench = Bench::pizza_night();
    let root = bench.start();
    let pizza = bench.procedure(root, "make the pizza");
    let run = bench.run(root);
    let template = bench.graph.template(run.procedures()[&pizza].procedure_template_key());
    let prepare = template
        .task_graph()
        .steps()
        .iter()
        .find(|node| name(node) == PREPARE)
        .unwrap()
        .step()
        .key();
    let dough = *run
        .procedures()
        .iter()
        .find(|(_, procedure)| {
            keys::parent(procedure) == Some(pizza) && keys::step(procedure) == Some(prepare)
        })
        .unwrap()
        .0;
    let html = render(&mut bench, run, pizza, Registry::default(), BTreeMap::new());
    let night = at(&html, ">Pizza night<");
    let make = at(&html, ">Make a pizza<");
    assert!(night < make && make < at(&html, &format!(r#"data-procedure="{}""#, dough.id)));
    assert!(card(&html, dough).contains("waiting on its parent"), "{html}");
}
