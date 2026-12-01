//! The run model over runs of the pizza template of `aps-test-utils`, of a
//! template labelling each of its tubes, of one storing a vial through a
//! typed step, and of templates producing an asset.

use std::sync::Arc;

use aps::{
    ProcedureTemplate,
    aps_assets::ProcedureAssetKey,
    aps_procedure_template_parameters::ProcedureTemplateParameterKey,
    aps_procedures::ProcedureKey,
    aps_resources::{
        AssetModelKey, ProcedureTemplateKey, ProcedureTemplateSlotKey, ProcedureTemplateStepKey,
    },
    asset_models, assets, containers, procedure_assets, procedure_template_parameters,
    procedure_template_slots, procedure_template_steps, procedure_templates, procedures,
};
use aps_test_utils::{Replica, Tenant};
use aps_traits::{CanContain, ProcedureTemplateNode, ProcedureTemplateStepNode, SlotRole};
use aps_ui_components::run::{
    Action, Author, Blocker, ColumnValue, Holding, NewAsset, ParameterValue, Run, RunError,
    RunScope, Situation, keys, plan, start,
};
use diesel::{
    ExpressionMethods, QueryDsl, QueryResult, RunQueryDsl, SelectableHelper, SqliteConnection,
    connection::SimpleConnection,
};
use diesel_builders::{BuilderError, GetModel, prelude::*};
use procedure_template_visitor::ProcedureTemplateGraph;
use rosetta_utc::TimestampUTC;
use rosetta_uuid::Uuid;
use validation_errors::ValidationErrorKind;

/// A replica holding a published template, acting as its tenant's user.
struct Bench {
    replica: Replica,
    scope: RunScope,
    graph: Arc<ProcedureTemplateGraph>,
}

impl Bench {
    /// A bench holding a pizza with `toppings`.
    fn new(toppings: &[&str]) -> Self {
        Self::with(|tenant, conn| {
            let pizza = tenant.pizza(toppings, conn);
            ProcedureTemplateGraph::new(pizza.template(), conn)
        })
    }

    /// A bench holding "Label tubes", whose slot `tube` takes any number
    /// of tubes and whose step `label` runs "Label a tube" once per tube.
    fn labels() -> Self {
        Self::with(|tenant, conn| {
            let namespace = tenant.namespace();
            let tube = tenant.physical_asset_model("Tube", conn);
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

    /// A bench holding "Make a pizza", whose step `bake` runs "Bake". Bake
    /// declares `temperature`, defaulting to 480 and fixed at 500 by the
    /// step, and `minutes`, without a default.
    fn bake() -> Self {
        Self::with(|tenant, conn| {
            let namespace = tenant.namespace();
            let pizza = tenant.asset_model("Pizza", None, conn);
            let bake = tenant.procedure_template("Bake", conn);
            let bake_input =
                bake.slot(namespace, "pizza", &pizza, SlotRole::Input, 1, Some(1), conn).unwrap();
            let bake_key = template_key(&bake);
            let temperature = Uuid::new_v4();
            parameter(
                tenant,
                bake_key,
                temperature,
                "temperature",
                "'number', 'temperature', 480.0, 300.0, 600.0",
                conn,
            )?;
            parameter(
                tenant,
                bake_key,
                Uuid::new_v4(),
                "minutes",
                "'number', 'duration', NULL, 0.0, NULL",
                conn,
            )?;
            bake.publish(conn)?;
            let make = tenant.procedure_template("Make a pizza", conn);
            let pizza_slot =
                make.slot(namespace, "pizza", &pizza, SlotRole::Input, 1, Some(1), conn).unwrap();
            let step = make.step(namespace, &bake, "bake", 0, conn).unwrap();
            step.bind(&bake_input, &pizza_slot, conn).unwrap();
            let (step, make_key) = (step.key(), template_key(&make));
            let organization = tenant.organization();
            conn.batch_execute(&format!(
                "INSERT INTO procedure_template_step_parameters
                    (step_namespace_id, step_id, parameter_namespace_id, parameter_id,
                    parent_template_namespace_id, parent_template_id, child_template_namespace_id,
                    child_template_id, value_kind_id, organization_namespace_id, organization_id,
                    number_value)
                    VALUES ({}, {}, {}, {}, 'number', {}, 500.0);",
                pair(step.namespace_id, step.id),
                pair(namespace, temperature),
                pair(make_key.namespace_id, make_key.id),
                pair(bake_key.namespace_id, bake_key.id),
                pair(organization.namespace_id, organization.id),
            ))?;
            make.publish(conn)?;
            ProcedureTemplateGraph::new(&make, conn)
        })
    }

    /// A bench holding "Store samples", whose step `store` runs the typed
    /// storage template "Store", which stores the vial its parent binds into
    /// the fridge its parent binds and measures the temperature it keeps.
    fn storage() -> Self {
        Self::with(|tenant, conn| {
            let namespace = tenant.namespace();
            let fridge = tenant.container_model("Fridge", conn);
            let vial = tenant.physical_asset_model("Vial", conn);
            fridge
                .can_contain(namespace, &vial, 1, tenant.user(), conn)
                .expect("a fridge holds a vial");
            let models = [model_key(&fridge), model_key(&vial)];
            let store = [(); 3].map(|()| Uuid::new_v4());
            let root = [(); 3].map(|()| Uuid::new_v4());
            let step = pair(namespace, Uuid::new_v4());
            let organization = tenant.organization();
            let organization = pair(organization.namespace_id, organization.id);
            let [fridge_model, vial_model] = models.map(|model| pair(model.namespace_id, model.id));
            conn.batch_execute(&storage_template(
                tenant,
                "storage_procedure_templates",
                "Store",
                store,
                models,
            ))?;
            let [store_id, store_fridge, store_vial] = store.map(|id| pair(namespace, id));
            conn.batch_execute(&format!(
                "INSERT INTO storage_procedure_templates
                    (namespace_id, id, organization_namespace_id, organization_id,
                    stored_into_slot_namespace_id, stored_into_slot_id, stored_into_model_namespace_id,
                    stored_into_model_id, stored_asset_slot_namespace_id, stored_asset_slot_id,
                    stored_asset_model_namespace_id, stored_asset_model_id, temperature_k)
                    VALUES ({store_id}, {organization}, {store_fridge}, {fridge_model}, {store_vial},
                    {vial_model}, 277.15);
                UPDATE procedure_templates SET state_id = 'published'
                    WHERE namespace_id = {} AND id = {};",
                blob(namespace),
                blob(store[0]),
            ))?;
            conn.batch_execute(&storage_template(
                tenant,
                "procedure_templates",
                "Store samples",
                root,
                models,
            ))?;
            let [root_id, root_fridge, root_vial] = root.map(|id| pair(namespace, id));
            conn.batch_execute(&format!(
                "INSERT INTO procedure_template_steps
                    (namespace_id, id, organization_namespace_id, organization_id,
                    parent_template_namespace_id, parent_template_id, child_template_namespace_id,
                    child_template_id, name, position)
                    VALUES ({step}, {organization}, {root_id}, {store_id}, 'store', 0);"
            ))?;
            for (child_slot, parent_slot, model) in
                [(&store_fridge, &root_fridge, &fridge_model), (&store_vial, &root_vial, &vial_model)]
            {
                conn.batch_execute(&format!(
                    "INSERT INTO procedure_template_slot_bindings
                        (step_namespace_id, step_id, child_slot_namespace_id, child_slot_id,
                        parent_template_namespace_id, parent_template_id, child_template_namespace_id,
                        child_template_id, parent_slot_namespace_id, parent_slot_id,
                        child_asset_model_namespace_id, child_asset_model_id,
                        parent_asset_model_namespace_id, parent_asset_model_id, child_role_id,
                        parent_role_id, organization_namespace_id, organization_id)
                        VALUES ({step}, {child_slot}, {root_id}, {store_id}, {parent_slot}, {model},
                        {model}, 'input', 'input', {organization});"
                ))?;
            }
            conn.batch_execute(&format!(
                "UPDATE procedure_templates SET state_id = 'published'
                    WHERE namespace_id = {} AND id = {};",
                blob(namespace),
                blob(root[0])
            ))?;
            let root = procedure_templates::table
                .find((namespace, root[0]))
                .select(ProcedureTemplate::as_select())
                .first(conn)?;
            ProcedureTemplateGraph::new(&(root,), conn)
        })
    }

    /// A bench holding "Build a fridge", whose slot `fridge` produces one
    /// fridge, a container.
    fn fridge_builder() -> Self {
        Self::with(|tenant, conn| {
            let fridge = tenant.container_model("Fridge", conn);
            producer(tenant, "Build a fridge", "fridge", &fridge, conn)
        })
    }

    /// A bench holding "Roll a dough ball", whose slot `dough ball` produces
    /// one asset of a model of no typed table.
    fn dough_ball_roller() -> Self {
        Self::with(|tenant, conn| {
            let ball = tenant.asset_model("Dough ball", None, conn);
            producer(tenant, "Roll a dough ball", "dough ball", &ball, conn)
        })
    }

    /// The key of the parameter `name` the template of the procedure `id`
    /// of the run `root` heads declares.
    fn parameter(
        &mut self,
        root: ProcedureKey,
        id: ProcedureKey,
        name: &str,
    ) -> ProcedureTemplateParameterKey {
        self.run(root)
            .parameters(id)
            .iter()
            .find(|parameter| {
                parameter.get_column_ref::<procedure_template_parameters::name>() == name
            })
            .unwrap_or_else(|| panic!("the template declares a parameter named {name}"))
            .key()
    }

    /// A bench holding the template `build` inserts and publishes.
    fn with(
        build: impl FnOnce(&Tenant, &mut SqliteConnection) -> QueryResult<ProcedureTemplateGraph>,
    ) -> Self {
        let mut replica = Replica::new();
        let tenant = replica.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
        replica.act_as(Some(tenant.user()));
        let graph = replica.write(|conn| build(&tenant, conn)).unwrap();
        let scope = RunScope {
            organization: tenant.organization(),
            project: tenant.project(),
            author: Author { user: tenant.user(), namespace: tenant.namespace() },
        };
        Self { replica, scope, graph: Arc::new(graph) }
    }

    /// Runs `action` as a client write, its refusal rolled back.
    fn write<T>(
        &mut self,
        action: impl FnOnce(&mut SqliteConnection) -> Result<T, RunError>,
    ) -> Result<T, RunError> {
        let mut refusal = None;
        let outcome = self.replica.write(|conn| {
            action(conn).map_err(|error| {
                refusal = Some(error);
                diesel::result::Error::RollbackTransaction
            })
        });
        match (outcome, refusal) {
            (Ok(value), _) => Ok(value),
            (Err(_), Some(error)) => Err(error),
            (Err(error), None) => Err(RunError::Diesel(error)),
        }
    }

    /// Starts a run of the pizza now, returning its root.
    fn start(&mut self) -> ProcedureKey {
        let (graph, scope) = (Arc::clone(&self.graph), self.scope);
        self.write(|conn| start(&graph, scope, TimestampUTC::now(), conn)).unwrap()
    }

    /// The run `root` heads, as the replica holds it.
    fn run(&mut self, root: ProcedureKey) -> Run {
        Run::load(Arc::clone(&self.graph), root, self.replica.connection()).unwrap()
    }

    /// Runs `action` on the run `root` heads, loaded fresh, as a client write.
    fn act<T>(
        &mut self,
        root: ProcedureKey,
        action: impl FnOnce(&Run, &mut SqliteConnection) -> Result<T, RunError>,
    ) -> Result<T, RunError> {
        let run = self.run(root);
        self.write(|conn| action(&run, conn))
    }

    /// The key of the root step named `name`.
    fn step(&self, name: &str) -> ProcedureTemplateStepKey {
        self.graph
            .root()
            .task_graph()
            .steps()
            .iter()
            .find(|step| step.step().get_column_ref::<procedure_template_steps::name>() == name)
            .unwrap_or_else(|| panic!("the pizza has a step named {name}"))
            .step()
            .key()
    }

    /// The key of the slot `name` of the template the procedure `id` of the
    /// run `root` heads runs, and a holding of its own model alone.
    fn slot(
        &mut self,
        root: ProcedureKey,
        id: ProcedureKey,
        name: &str,
    ) -> (ProcedureTemplateSlotKey, Holding) {
        let template = self.run(root).procedures()[&id].procedure_template_key();
        let slot = self
            .graph
            .template(template)
            .slots()
            .iter()
            .find(|slot| slot.get_column_ref::<procedure_template_slots::name>() == name)
            .unwrap_or_else(|| panic!("the template has a slot named {name}"));
        (slot.key(), Holding { model: slot.asset_model_key(), asset: None })
    }

    /// The runs of the repeated step of the run `root` heads, by the repeat
    /// binding each runs for.
    fn repeated_runs(&mut self, root: ProcedureKey) -> Vec<(ProcedureAssetKey, ProcedureKey)> {
        self.run(root)
            .procedures()
            .iter()
            .filter_map(|(id, procedure)| keys::repeat(procedure).map(|binding| (binding, *id)))
            .collect()
    }

    /// The procedure of the run `root` heads that runs the root step `name`
    /// and is not aborted, else the only one.
    fn procedure(&mut self, root: ProcedureKey, name: &str) -> ProcedureKey {
        let step = self.step(name);
        let run = self.run(root);
        let mut attempts = run
            .procedures()
            .iter()
            .filter(|(_, procedure)| keys::step(procedure) == Some(step))
            .collect::<Vec<_>>();
        attempts.sort_by_key(|(_, procedure)| {
            procedure.get_column_ref::<procedures::status_id>() != "aborted"
        });
        *attempts.last().unwrap_or_else(|| panic!("the run has a procedure of {name}")).0
    }
}

/// The key of the template `template`.
fn template_key(template: &impl GetModel<procedure_templates::table>) -> ProcedureTemplateKey {
    GetModel::<procedure_templates::table>::get_model_ref(template).key()
}

/// The key of the asset model `model`.
fn model_key(model: &impl GetModel<asset_models::table>) -> AssetModelKey {
    GetModel::<asset_models::table>::get_model_ref(model).key()
}

/// Whether `outcome` is the database refusing a write with a message
/// containing `message`.
fn refused_by_schema<T: core::fmt::Debug>(outcome: Result<T, RunError>, message: &str) {
    match outcome {
        Err(RunError::Diesel(error)) => {
            assert!(error.to_string().contains(message), "{error} does not say {message}");
        }
        other => panic!("the schema should refuse with {message}, got {other:?}"),
    }
}

const PREPARE: &str = "prepare the dough";

#[test]
fn starting_creates_the_root_in_progress_and_every_step_planned() {
    let mut bench = Bench::new(&["basil"]);
    let root = bench.start();
    let run = bench.run(root);
    assert_eq!(run.procedures().len(), 1 + bench.graph.root().task_graph().steps().len());
    assert_eq!(run.situation(root), Situation::InProgress);
    let root_template = bench.graph.root().template().key();
    for (id, procedure) in run.procedures() {
        assert_eq!(keys::root(procedure), root);
        if *id != root {
            assert_eq!(procedure.get_column_ref::<procedures::status_id>(), "planned");
            assert_eq!(keys::parent(procedure), Some(root));
            assert_eq!(keys::parent_template(procedure), Some(root_template));
        }
    }
}

#[test]
fn a_started_run_readies_the_first_step_and_blocks_the_rest_on_it() {
    let mut bench = Bench::new(&["basil"]);
    let root = bench.start();
    let (prepare, basil, bake) = (bench.step(PREPARE), bench.step("basil"), bench.step("bake"));
    let run = bench.run(root);
    let situation_of = |step| {
        let (id, _) = run
            .procedures()
            .iter()
            .find(|(_, procedure)| keys::step(procedure) == Some(step))
            .unwrap();
        run.situation(*id)
    };
    assert_eq!(situation_of(prepare), Situation::Ready);
    assert_eq!(situation_of(basil), Situation::Blocked(vec![Blocker::Predecessor(prepare)]));
    assert_eq!(situation_of(bake), Situation::Blocked(vec![Blocker::Predecessor(basil)]));
}

#[test]
fn a_planned_run_blocks_every_step_on_its_parent() {
    let mut bench = Bench::new(&[]);
    let (graph, scope) = (Arc::clone(&bench.graph), bench.scope);
    let root = bench.write(|conn| plan(&graph, scope, conn)).unwrap();
    let prepare = bench.procedure(root, PREPARE);
    let run = bench.run(root);
    assert_eq!(run.situation(root), Situation::Ready);
    assert_eq!(run.situation(prepare), Situation::Blocked(vec![Blocker::Parent]));
}

#[test]
fn starting_a_ready_step_puts_it_in_progress_and_again_changes_nothing() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let prepare = bench.procedure(root, PREPARE);
    let author = bench.scope.author;
    bench.act(root, |run, conn| run.start(prepare, TimestampUTC::now(), author.user, conn)).unwrap();
    assert_eq!(bench.run(root).situation(prepare), Situation::InProgress);
    bench.act(root, |run, conn| run.start(prepare, TimestampUTC::now(), author.user, conn)).unwrap();
    assert_eq!(bench.run(root).situation(prepare), Situation::InProgress);
}

#[test]
fn starting_a_blocked_step_names_what_blocks_it() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let bake = bench.procedure(root, "bake");
    let author = bench.scope.author;
    let refusal = bench
        .act(root, |run, conn| run.start(bake, TimestampUTC::now(), author.user, conn))
        .unwrap_err();
    assert!(matches!(
        &refusal,
        RunError::Refused {
            action: Action::Start,
            situation: Situation::Blocked(blockers),
        } if *blockers == [Blocker::Predecessor(bench.step(PREPARE))]
    ));
}

#[test]
fn skipping_a_required_step_needs_a_reason_and_closes_it_for_its_successors() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let (prepare, bake) = (bench.procedure(root, PREPARE), bench.procedure(root, "bake"));
    refused_by_schema(
        bench.act(root, |run, conn| run.skip(prepare, TimestampUTC::now(), None, conn)),
        "without a reason",
    );
    bench
        .act(root, |run, conn| run.skip(prepare, TimestampUTC::now(), Some("no flour"), conn))
        .unwrap();
    let run = bench.run(root);
    assert_eq!(run.situation(prepare), Situation::Skipped);
    assert_eq!(
        run.procedures()[&prepare].get_column_ref::<procedures::note>().as_deref(),
        Some("no flour")
    );
    assert_eq!(run.situation(bake), Situation::Ready);
}

#[test]
fn the_root_cannot_be_skipped_and_a_started_step_cannot_either() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let prepare = bench.procedure(root, PREPARE);
    let author = bench.scope.author;
    assert!(matches!(
        bench.act(root, |run, conn| run.skip(root, TimestampUTC::now(), Some("no"), conn)),
        Err(RunError::RootSkipped)
    ));
    bench.act(root, |run, conn| run.start(prepare, TimestampUTC::now(), author.user, conn)).unwrap();
    assert!(matches!(
        bench.act(root, |run, conn| run.skip(prepare, TimestampUTC::now(), Some("no"), conn)),
        Err(RunError::Refused { action: Action::Skip, situation: Situation::InProgress })
    ));
}

#[test]
fn completing_a_step_with_an_empty_slot_is_refused_by_the_schema() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let prepare = bench.procedure(root, PREPARE);
    let author = bench.scope.author;
    assert!(matches!(
        bench.act(root, |run, conn| run.complete(prepare, TimestampUTC::now(), conn)),
        Err(RunError::Refused { action: Action::Complete, situation: Situation::Ready })
    ));
    bench.act(root, |run, conn| run.start(prepare, TimestampUTC::now(), author.user, conn)).unwrap();
    refused_by_schema(
        bench.act(root, |run, conn| run.complete(prepare, TimestampUTC::now(), conn)),
        "below its minimum count",
    );
}

#[test]
fn aborting_the_root_aborts_its_open_steps_first() {
    let mut bench = Bench::new(&["basil"]);
    let root = bench.start();
    let prepare = bench.procedure(root, PREPARE);
    let author = bench.scope.author;
    bench.act(root, |run, conn| run.start(prepare, TimestampUTC::now(), author.user, conn)).unwrap();
    bench.act(root, |run, conn| run.abort(root, TimestampUTC::now(), conn)).unwrap();
    let run = bench.run(root);
    for id in run.procedures().keys() {
        assert_eq!(run.situation(*id), Situation::Aborted);
    }
    bench.act(root, |run, conn| run.abort(root, TimestampUTC::now(), conn)).unwrap();
}

#[test]
fn retrying_an_aborted_step_plans_a_new_attempt_its_successors_wait_on() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let (prepare, bake) = (bench.procedure(root, PREPARE), bench.procedure(root, "bake"));
    let author = bench.scope.author;
    assert!(matches!(
        bench.act(root, |run, conn| run.retry(prepare, author, conn)),
        Err(RunError::Refused { action: Action::Retry, situation: Situation::Ready })
    ));
    bench.act(root, |run, conn| run.abort(prepare, TimestampUTC::now(), conn)).unwrap();
    assert_eq!(
        bench.run(root).situation(bake),
        Situation::Blocked(vec![Blocker::Predecessor(bench.step(PREPARE))])
    );
    let attempt = bench.act(root, |run, conn| run.retry(prepare, author, conn)).unwrap();
    let run = bench.run(root);
    assert_eq!(run.situation(prepare), Situation::Aborted);
    assert_eq!(run.situation(attempt), Situation::Ready);
    assert_eq!(keys::step(&run.procedures()[&attempt]), Some(bench.step(PREPARE)));
    assert_eq!(
        run.situation(bake),
        Situation::Blocked(vec![Blocker::Predecessor(bench.step(PREPARE))])
    );
}

#[test]
fn a_closed_step_keeps_its_schedule_and_its_note_stays_editable() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let prepare = bench.procedure(root, PREPARE);
    let (author, at) = (bench.scope.author, TimestampUTC::now());
    bench
        .act(root, |run, conn| run.schedule(prepare, Some(at), Some(author.user), conn))
        .unwrap();
    assert_eq!(
        bench.run(root).procedures()[&prepare]
            .get_column::<procedures::planned_for>()
            .map(|planned| planned.as_microsecond()),
        Some(at.as_microsecond())
    );
    bench.act(root, |run, conn| run.skip(prepare, at, Some("no flour"), conn)).unwrap();
    assert!(matches!(
        bench.act(root, |run, conn| run.schedule(prepare, None, None, conn)),
        Err(RunError::Refused { action: Action::Schedule, situation: Situation::Skipped })
    ));
    bench.act(root, |run, conn| run.edit_note(prepare, Some("flour ran out"), conn)).unwrap();
    refused_by_schema(
        bench.act(root, |run, conn| run.edit_note(prepare, None, conn)),
        "without a reason",
    );
}

#[test]
fn a_step_inherits_what_its_parent_binds_and_cannot_pick_its_own() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let prepare = bench.procedure(root, PREPARE);
    let author = bench.scope.author;
    let (root_flour, flour) = bench.slot(root, root, "flour");
    let binding =
        bench.act(root, |run, conn| run.bind(root, root_flour, flour, author, conn)).unwrap();
    let (prepare_flour, _) = bench.slot(root, prepare, "flour");
    assert_eq!(bench.run(root).inheritable(prepare, prepare_flour), Some(vec![binding]));
    refused_by_schema(
        bench.act(root, |run, conn| run.bind(prepare, prepare_flour, flour, author, conn)),
        "must bind the asset its parent binds",
    );
    let inherited = bench
        .act(root, |run, conn| run.inherit(prepare, prepare_flour, binding, author, conn))
        .unwrap();
    let run = bench.run(root);
    let inherited = &run.bindings()[&inherited];
    assert_eq!(
        (
            inherited.get_column::<procedure_assets::parent_procedure_asset_namespace_id>(),
            inherited.get_column::<procedure_assets::parent_procedure_asset_id>(),
        ),
        (Some(binding.namespace_id), Some(binding.id))
    );
    assert!(matches!(
        bench.act(root, |run, conn| run.unbind(binding, conn)),
        Err(RunError::Diesel(_))
    ));
}

#[test]
fn a_skipped_step_takes_no_binding() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let bake = bench.procedure(root, "bake");
    let author = bench.scope.author;
    let (oven, holding) = bench.slot(root, bake, "oven");
    bench
        .act(root, |run, conn| run.skip(bake, TimestampUTC::now(), Some("no oven"), conn))
        .unwrap();
    assert!(matches!(
        bench.act(root, |run, conn| run.bind(bake, oven, holding, author, conn)),
        Err(RunError::Refused { action: Action::Bind, situation: Situation::Skipped })
    ));
}

#[test]
fn each_binding_of_a_repeat_slot_plans_a_run_inheriting_only_it() {
    let mut bench = Bench::labels();
    let root = bench.start();
    let author = bench.scope.author;
    let (tubes, tube) = bench.slot(root, root, "tube");
    let first = bench.act(root, |run, conn| run.bind(root, tubes, tube, author, conn)).unwrap();
    let second = bench.act(root, |run, conn| run.bind(root, tubes, tube, author, conn)).unwrap();
    let mut runs = bench.repeated_runs(root);
    runs.sort_unstable();
    let mut bindings = vec![first, second];
    bindings.sort_unstable();
    assert_eq!(runs.iter().map(|(binding, _)| *binding).collect::<Vec<_>>(), bindings);
    let run = bench.run(root);
    for (binding, procedure) in runs {
        assert_eq!(run.situation(procedure), Situation::Ready);
        let (labelled, _) = bench.slot(root, procedure, "tube");
        assert_eq!(run.inheritable(procedure, labelled), Some(vec![binding]));
    }
}

#[test]
fn unbinding_a_repeat_binding_deletes_its_planned_runs_and_spares_started_ones() {
    let mut bench = Bench::labels();
    let root = bench.start();
    let author = bench.scope.author;
    let (tubes, tube) = bench.slot(root, root, "tube");
    let first = bench.act(root, |run, conn| run.bind(root, tubes, tube, author, conn)).unwrap();
    let second = bench.act(root, |run, conn| run.bind(root, tubes, tube, author, conn)).unwrap();
    let (_, started) =
        *bench.repeated_runs(root).iter().find(|(binding, _)| *binding == second).unwrap();
    bench.act(root, |run, conn| run.start(started, TimestampUTC::now(), author.user, conn)).unwrap();
    bench.act(root, |run, conn| run.unbind(first, conn)).unwrap();
    let run = bench.run(root);
    assert!(!run.bindings().contains_key(&first));
    assert_eq!(bench.repeated_runs(root), vec![(second, started)]);
    assert!(matches!(
        bench.act(root, |run, conn| run.unbind(second, conn)),
        Err(RunError::RepeatRunsStarted { binding }) if binding == second
    ));
}

#[test]
fn aborting_a_procedure_carries_its_status_into_its_bindings() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let author = bench.scope.author;
    let (flour_slot, flour) = bench.slot(root, root, "flour");
    let binding =
        bench.act(root, |run, conn| run.bind(root, flour_slot, flour, author, conn)).unwrap();
    bench.act(root, |run, conn| run.abort(root, TimestampUTC::now(), conn)).unwrap();
    assert_eq!(
        bench.run(root).bindings()[&binding].get_column_ref::<procedure_assets::status_id>(),
        "aborted"
    );
}

/// `id` as a SQLite blob literal.
fn blob(id: Uuid) -> String {
    format!("x'{}'", id.to_string().replace('-', ""))
}

/// The namespace and identifier of a row as two SQLite blob literals, in the
/// order the schema declares them.
fn pair(namespace_id: Uuid, id: Uuid) -> String {
    format!("{}, {}", blob(namespace_id), blob(id))
}

/// Inserts into the template `template` of `tenant` the parameter `id` of
/// the tenant's namespace named `name`, its kind, quantity, default and
/// range columns given as SQL literals in `kind`.
fn parameter(
    tenant: &Tenant,
    template: ProcedureTemplateKey,
    id: Uuid,
    name: &str,
    kind: &str,
    conn: &mut SqliteConnection,
) -> QueryResult<()> {
    let organization = tenant.organization();
    conn.batch_execute(&format!(
        "INSERT INTO procedure_template_parameters
            (namespace_id, id, organization_namespace_id, organization_id,
            procedure_template_namespace_id, procedure_template_id, name, value_kind_id,
            quantity_kind_id, default_number, minimum_number, maximum_number)
            VALUES ({}, {}, {}, '{name}', {kind});",
        pair(tenant.namespace(), id),
        pair(organization.namespace_id, organization.id),
        pair(template.namespace_id, template.id),
    ))
}

#[test]
fn a_parameter_starts_from_the_step_value_then_from_what_is_recorded() {
    let mut bench = Bench::bake();
    let root = bench.start();
    let bake = bench.procedure(root, "bake");
    let (temperature, minutes) =
        (bench.parameter(root, bake, "temperature"), bench.parameter(root, bake, "minutes"));
    let run = bench.run(root);
    assert_eq!(run.starting_value(bake, temperature), Some(ParameterValue::Number(500.0)));
    assert_eq!(run.starting_value(bake, minutes), None);
    bench
        .act(root, |run, conn| run.record(bake, minutes, ParameterValue::Number(12.0), conn))
        .unwrap();
    bench
        .act(root, |run, conn| run.record(bake, minutes, ParameterValue::Number(15.0), conn))
        .unwrap();
    assert_eq!(bench.run(root).starting_value(bake, minutes), Some(ParameterValue::Number(15.0)));
    bench.act(root, |run, conn| run.clear(bake, minutes, conn)).unwrap();
    assert_eq!(bench.run(root).recorded(bake, minutes), None);
}

#[test]
fn a_parameter_takes_only_its_kind_and_only_while_its_step_is_open() {
    let mut bench = Bench::bake();
    let root = bench.start();
    let bake = bench.procedure(root, "bake");
    let minutes = bench.parameter(root, bake, "minutes");
    let outcome = bench.act(root, |run, conn| {
        run.record(bake, minutes, ParameterValue::Text("twelve".to_owned()), conn)
    });
    let Err(RunError::Builder(BuilderError::Validation(refusal))) = outcome else {
        panic!("the builder should refuse a text value for a number parameter, got {outcome:?}");
    };
    assert!(matches!(
        refusal.kind(),
        ValidationErrorKind::CheckViolated { fields, .. } if fields.contains(&"value_kind_id")
    ));
    bench
        .act(root, |run, conn| run.skip(bake, TimestampUTC::now(), Some("no oven"), conn))
        .unwrap();
    assert!(matches!(
        bench.act(root, |run, conn| run.record(bake, minutes, ParameterValue::Number(12.0), conn)),
        Err(RunError::Refused { action: Action::Record, situation: Situation::Skipped })
    ));
}

/// The statements inserting the draft template `id` named `name` of `tenant`
/// into the template table `table`, with an input slot for one fridge and
/// one for a vial placed into it, of the models `[fridge, vial]`, all in the
/// tenant's namespace.
fn storage_template(
    tenant: &Tenant,
    table: &str,
    name: &str,
    [id, fridge_slot, vial_slot]: [Uuid; 3],
    [fridge, vial]: [AssetModelKey; 2],
) -> String {
    let (namespace, organization, project) =
        (tenant.namespace(), tenant.organization(), tenant.project());
    let organization = pair(organization.namespace_id, organization.id);
    let (project, user) = (pair(project.namespace_id, project.id), blob(tenant.user()));
    let (id, fridge_slot, vial_slot) =
        (pair(namespace, id), pair(namespace, fridge_slot), pair(namespace, vial_slot));
    let (fridge, vial) = (pair(fridge.namespace_id, fridge.id), pair(vial.namespace_id, vial.id));
    format!(
        "INSERT INTO resources
            (namespace_id, id, kind, organization_namespace_id, organization_id, parent_namespace_id,
            parent_id, parent_kind, created_by_id)
            VALUES ({id}, 'ownable', {organization}, {project}, 'project', {user});
        INSERT INTO procedure_templates
            (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id,
            project_id, table_name_id, name)
            VALUES ({id}, {organization}, {project}, '{table}', '{name}');
        INSERT INTO procedure_template_slots
            (namespace_id, id, organization_namespace_id, organization_id,
            procedure_template_namespace_id, procedure_template_id, name, asset_model_namespace_id,
            asset_model_id, role_id, minimum_count, maximum_count)
            VALUES ({fridge_slot}, {organization}, {id}, 'fridge', {fridge}, 'input', 1, 1);
        INSERT INTO procedure_template_slots
            (namespace_id, id, organization_namespace_id, organization_id,
            procedure_template_namespace_id, procedure_template_id, name, asset_model_namespace_id,
            asset_model_id, role_id, minimum_count, maximum_count, placed_into_slot_namespace_id,
            placed_into_slot_id)
            VALUES ({vial_slot}, {organization}, {id}, 'vial', {vial}, 'input', 1, 1, {fridge_slot});"
    )
}

/// The bench of [`Bench::storage`] with a started run whose root binds a
/// fridge and a vial by model and whose `store` step inherits both, with
/// the root and the `store` procedure.
fn storing() -> (Bench, ProcedureKey, ProcedureKey) {
    let mut bench = Bench::storage();
    let root = bench.start();
    let store = bench.procedure(root, "store");
    let author = bench.scope.author;
    for name in ["fridge", "vial"] {
        let (parent_slot, holding) = bench.slot(root, root, name);
        let parent_binding = bench
            .act(root, |run, conn| run.bind(root, parent_slot, holding, author, conn))
            .unwrap();
        let (slot, _) = bench.slot(root, store, name);
        bench
            .act(root, |run, conn| run.inherit(store, slot, parent_binding, author, conn))
            .unwrap();
    }
    (bench, root, store)
}

#[test]
fn a_typed_step_is_planned_in_its_typed_table_without_measurements() {
    let (mut bench, root, store) = storing();
    let run = bench.run(root);
    assert!(run.measurement_shape(root).is_none());
    let shape = run.measurement_shape(store).expect("the store step is typed");
    assert_eq!(shape.table_name, "storage_procedures");
    assert_eq!(
        run.measurements(store, bench.replica.connection()).unwrap(),
        vec![("temperature_k", None)]
    );
}

#[test]
fn a_typed_step_completes_only_once_its_required_measurement_is_set() {
    let (mut bench, root, store) = storing();
    let author = bench.scope.author;
    bench.act(root, |run, conn| run.start(store, TimestampUTC::now(), author.user, conn)).unwrap();
    assert!(matches!(
        bench.act(root, |run, conn| run.complete(store, TimestampUTC::now(), conn)),
        Err(RunError::Diesel(_))
    ));
    let kept = Some(ColumnValue::DoublePrecision(278.0));
    bench
        .act(root, |run, conn| run.measure(store, &[("temperature_k", kept.clone())], conn))
        .unwrap();
    bench.act(root, |run, conn| run.complete(store, TimestampUTC::now(), conn)).unwrap();
    let run = bench.run(root);
    assert_eq!(run.situation(store), Situation::Completed);
    assert_eq!(
        run.measurements(store, bench.replica.connection()).unwrap(),
        vec![("temperature_k", kept)]
    );
}

#[test]
fn a_skipped_step_takes_no_measurement() {
    let (mut bench, root, store) = storing();
    bench
        .act(root, |run, conn| {
            run.skip(store, TimestampUTC::now(), Some("the fridge is broken"), conn)
        })
        .unwrap();
    assert!(matches!(
        bench.act(root, |run, conn| {
            run.measure(
                store,
                &[("temperature_k", Some(ColumnValue::DoublePrecision(278.0)))],
                conn,
            )
        }),
        Err(RunError::Refused { action: Action::Record, situation: Situation::Skipped })
    ));
}

#[test]
fn producing_an_asset_creates_it_as_a_row_of_its_model_and_binds_it() {
    let mut bench = Bench::fridge_builder();
    let root = bench.start();
    let author = bench.scope.author;
    let (slot, Holding { model, .. }) = bench.slot(root, root, "fridge");
    let fridge =
        NewAsset { model, name: "Fridge 1".to_owned(), description: None, values: Vec::new() };
    let binding =
        bench.act(root, |run, conn| run.produce(root, slot, fridge, author, conn)).unwrap();
    let asset = keys::bound_asset(&bench.run(root).bindings()[&binding])
        .expect("the binding holds the produced fridge");
    let (namespace_id, id): (Uuid, Uuid) = containers::table
        .find((asset.namespace_id, asset.id))
        .select((containers::container_model_namespace_id, containers::container_model_id))
        .first(bench.replica.connection())
        .unwrap();
    assert_eq!(AssetModelKey { namespace_id, id }, model);
    bench.act(root, |run, conn| run.complete(root, TimestampUTC::now(), conn)).unwrap();
}

#[test]
fn a_refused_binding_takes_its_produced_asset_back_with_it() {
    let mut bench = Bench::fridge_builder();
    let root = bench.start();
    let author = bench.scope.author;
    let (slot, Holding { model, .. }) = bench.slot(root, root, "fridge");
    let fridge = |name: &str| {
        NewAsset { model, name: name.to_owned(), description: None, values: Vec::new() }
    };
    bench.act(root, |run, conn| run.produce(root, slot, fridge("Fridge 1"), author, conn)).unwrap();
    let run = bench.run(root);
    let refused = bench
        .replica
        .write(|conn| Ok(run.produce(root, slot, fridge("Fridge 2"), author, conn)))
        .unwrap();
    assert!(matches!(refused, Err(RunError::Diesel(_))), "got {refused:?}");
    let names: Vec<String> = assets::table
        .filter(assets::model_namespace_id.eq(model.namespace_id))
        .filter(assets::model_id.eq(model.id))
        .select(assets::name)
        .load(bench.replica.connection())
        .unwrap();
    assert_eq!(names, ["Fridge 1"]);
}

/// Inserts and publishes the template `name` of `tenant`, whose slot `slot`
/// produces one asset of `model`.
fn producer(
    tenant: &Tenant,
    name: &str,
    slot: &str,
    model: &impl GetModel<asset_models::table>,
    conn: &mut SqliteConnection,
) -> QueryResult<ProcedureTemplateGraph> {
    let template = tenant.procedure_template(name, conn);
    template.slot(tenant.namespace(), slot, model, SlotRole::Produced, 1, Some(1), conn).unwrap();
    template.publish(conn)?;
    ProcedureTemplateGraph::new(&template, conn)
}

#[test]
fn producing_an_asset_of_an_untyped_model_creates_a_plain_asset() {
    let mut bench = Bench::dough_ball_roller();
    let root = bench.start();
    let author = bench.scope.author;
    let (slot, Holding { model, .. }) = bench.slot(root, root, "dough ball");
    let ball = NewAsset { model, name: "Ball 1".to_owned(), description: None, values: Vec::new() };
    let binding = bench.act(root, |run, conn| run.produce(root, slot, ball, author, conn)).unwrap();
    let asset = keys::bound_asset(&bench.run(root).bindings()[&binding])
        .expect("the binding holds the produced dough ball");
    let (table, namespace_id, id): (String, Uuid, Uuid) = assets::table
        .find((asset.namespace_id, asset.id))
        .select((assets::table_name_id, assets::model_namespace_id, assets::model_id))
        .first(bench.replica.connection())
        .unwrap();
    assert_eq!((table.as_str(), AssetModelKey { namespace_id, id }), ("assets", model));
}
