//! The run model over runs of the pizza template of `aps-test-utils` and of
//! a template labelling each of its tubes.

use std::sync::Arc;

use aps_asset_model_ancestors::procedure_assets;
use aps_procedure_templates::{
    procedure_template_slots, procedure_template_steps, procedure_templates,
};
use aps_procedures::{procedure_template_parameters, procedures};
use aps_test_utils::{Replica, Tenant};
use aps_traits::{ProcedureTemplateNode, ProcedureTemplateStepNode, SlotRole};
use aps_ui_components::run::{
    Action, Blocker, Holding, ParameterValue, Run, RunError, RunScope, Situation, plan, start,
};
use diesel::{
    ExpressionMethods, QueryDsl, QueryResult, RunQueryDsl, SqliteConnection,
    connection::SimpleConnection,
};
use diesel_builders::{BuilderError, GetColumnExt};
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
            let tube = tenant.physical_asset_model("Tube", conn);
            let label = tenant.procedure_template("Label a tube", conn);
            let labelled =
                label.slot("tube", &tube, SlotRole::Input, 1, Some(1), conn).expect("label slot");
            label.publish(conn)?;
            let template = tenant.procedure_template("Label tubes", conn);
            let tubes =
                template.slot("tube", &tube, SlotRole::Input, 1, None, conn).expect("tubes slot");
            let step = template.step(&label, "label", 0, conn).expect("label step");
            step.bind(&labelled, &tubes, conn).expect("bind the labelled tube");
            diesel::update(
                procedure_template_steps::table
                    .find(step.get_column::<procedure_template_steps::id>()),
            )
            .set(
                procedure_template_steps::repeat_slot_id
                    .eq(tubes.get_column::<procedure_template_slots::id>()),
            )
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
            let pizza = tenant.asset_model("Pizza", None, conn);
            let bake = tenant.procedure_template("Bake", conn);
            let bake_input = bake.slot("pizza", &pizza, SlotRole::Input, 1, Some(1), conn).unwrap();
            let bake_id = bake.get_column::<procedure_templates::id>();
            let temperature = Uuid::new_v4();
            parameter(
                tenant,
                bake_id,
                temperature,
                "temperature",
                "'number', 'temperature', 480.0, 300.0, 600.0",
                conn,
            )?;
            parameter(
                tenant,
                bake_id,
                Uuid::new_v4(),
                "minutes",
                "'number', 'duration', NULL, 0.0, NULL",
                conn,
            )?;
            bake.publish(conn)?;
            let make = tenant.procedure_template("Make a pizza", conn);
            let pizza_slot = make.slot("pizza", &pizza, SlotRole::Input, 1, Some(1), conn).unwrap();
            let step = make.step(&bake, "bake", 0, conn).unwrap();
            step.bind(&bake_input, &pizza_slot, conn).unwrap();
            conn.batch_execute(&format!(
                "INSERT INTO procedure_template_step_parameters
                    (step_id, parameter_id, parent_template_id, child_template_id, value_kind_id,
                    organization_id, number_value)
                    VALUES ({}, {}, {}, {}, 'number', {}, 500.0);",
                blob(step.get_column::<procedure_template_steps::id>()),
                blob(temperature),
                blob(make.get_column::<procedure_templates::id>()),
                blob(bake_id),
                blob(tenant.organization()),
            ))?;
            make.publish(conn)?;
            ProcedureTemplateGraph::new(&make, conn)
        })
    }

    /// The identifier of the parameter `name` the template of the procedure
    /// `id` of the run `root` heads declares.
    fn parameter(&mut self, root: Uuid, id: Uuid, name: &str) -> Uuid {
        self.run(root)
            .parameters(id)
            .iter()
            .find(|parameter| {
                parameter.get_column_ref::<procedure_template_parameters::name>() == name
            })
            .unwrap_or_else(|| panic!("the template declares a parameter named {name}"))
            .get_column::<procedure_template_parameters::id>()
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
            author: tenant.user(),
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
    fn start(&mut self) -> Uuid {
        let (graph, scope) = (Arc::clone(&self.graph), self.scope);
        self.write(|conn| start(&graph, scope, TimestampUTC::now(), conn)).unwrap()
    }

    /// The run `root` heads, as the replica holds it.
    fn run(&mut self, root: Uuid) -> Run {
        Run::load(Arc::clone(&self.graph), root, self.replica.connection()).unwrap()
    }

    /// Runs `action` on the run `root` heads, loaded fresh, as a client write.
    fn act<T>(
        &mut self,
        root: Uuid,
        action: impl FnOnce(&Run, &mut SqliteConnection) -> Result<T, RunError>,
    ) -> Result<T, RunError> {
        let run = self.run(root);
        self.write(|conn| action(&run, conn))
    }

    /// The identifier of the root step named `name`.
    fn step(&self, name: &str) -> Uuid {
        self.graph
            .root()
            .task_graph()
            .steps()
            .iter()
            .find(|step| step.step().get_column_ref::<procedure_template_steps::name>() == name)
            .unwrap_or_else(|| panic!("the pizza has a step named {name}"))
            .step()
            .get_column::<procedure_template_steps::id>()
    }

    /// The identifier of the slot `name` of the template the procedure `id`
    /// of the run `root` heads runs, and a holding of its own model alone.
    fn slot(&mut self, root: Uuid, id: Uuid, name: &str) -> (Uuid, Holding) {
        let template =
            self.run(root).procedures()[&id].get_column::<procedures::procedure_template_id>();
        let slot = self
            .graph
            .template(template)
            .slots()
            .iter()
            .find(|slot| slot.get_column_ref::<procedure_template_slots::name>() == name)
            .unwrap_or_else(|| panic!("the template has a slot named {name}"));
        (
            slot.get_column::<procedure_template_slots::id>(),
            Holding {
                model: slot.get_column::<procedure_template_slots::asset_model_id>(),
                asset: None,
            },
        )
    }

    /// The runs of the repeated step of the run `root` heads, by the repeat
    /// binding each runs for.
    fn repeated_runs(&mut self, root: Uuid) -> Vec<(Uuid, Uuid)> {
        self.run(root)
            .procedures()
            .iter()
            .filter_map(|(id, procedure)| {
                procedure
                    .get_column::<procedures::repeat_procedure_asset_id>()
                    .map(|binding| (binding, *id))
            })
            .collect()
    }

    /// The procedure of the run `root` heads that runs the root step `name`
    /// and is not aborted, else the only one.
    fn procedure(&mut self, root: Uuid, name: &str) -> Uuid {
        let step = self.step(name);
        let run = self.run(root);
        let mut attempts = run
            .procedures()
            .iter()
            .filter(|(_, procedure)| procedure.get_column::<procedures::step_id>() == Some(step))
            .collect::<Vec<_>>();
        attempts.sort_by_key(|(_, procedure)| {
            procedure.get_column_ref::<procedures::status_id>() != "aborted"
        });
        *attempts.last().unwrap_or_else(|| panic!("the run has a procedure of {name}")).0
    }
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
    let root_template = bench.graph.root().template().get_column::<procedure_templates::id>();
    for (id, procedure) in run.procedures() {
        assert_eq!(procedure.get_column::<procedures::root_procedure_id>(), root);
        if *id != root {
            assert_eq!(procedure.get_column_ref::<procedures::status_id>(), "planned");
            assert_eq!(procedure.get_column::<procedures::parent_procedure_id>(), Some(root));
            assert_eq!(
                procedure.get_column::<procedures::parent_template_id>(),
                Some(root_template)
            );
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
            .find(|(_, procedure)| procedure.get_column::<procedures::step_id>() == Some(step))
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
    bench.act(root, |run, conn| run.start(prepare, TimestampUTC::now(), author, conn)).unwrap();
    assert_eq!(bench.run(root).situation(prepare), Situation::InProgress);
    bench.act(root, |run, conn| run.start(prepare, TimestampUTC::now(), author, conn)).unwrap();
    assert_eq!(bench.run(root).situation(prepare), Situation::InProgress);
}

#[test]
fn starting_a_blocked_step_names_what_blocks_it() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let bake = bench.procedure(root, "bake");
    let author = bench.scope.author;
    let refusal = bench
        .act(root, |run, conn| run.start(bake, TimestampUTC::now(), author, conn))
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
    bench.act(root, |run, conn| run.start(prepare, TimestampUTC::now(), author, conn)).unwrap();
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
    bench.act(root, |run, conn| run.start(prepare, TimestampUTC::now(), author, conn)).unwrap();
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
    bench.act(root, |run, conn| run.start(prepare, TimestampUTC::now(), author, conn)).unwrap();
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
    assert_eq!(
        run.procedures()[&attempt].get_column::<procedures::step_id>(),
        Some(bench.step(PREPARE))
    );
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
    bench.act(root, |run, conn| run.schedule(prepare, Some(at), Some(author), conn)).unwrap();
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
    assert_eq!(
        bench.run(root).bindings()[&inherited]
            .get_column::<procedure_assets::parent_procedure_asset_id>(),
        Some(binding)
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
    bench.act(root, |run, conn| run.start(started, TimestampUTC::now(), author, conn)).unwrap();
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

/// Inserts into the template `template` of `tenant` the parameter `id`
/// named `name`, its kind, quantity, default and range columns given as SQL
/// literals in `kind`.
fn parameter(
    tenant: &Tenant,
    template: Uuid,
    id: Uuid,
    name: &str,
    kind: &str,
    conn: &mut SqliteConnection,
) -> QueryResult<()> {
    conn.batch_execute(&format!(
        "INSERT INTO procedure_template_parameters
            (id, organization_id, procedure_template_id, name, value_kind_id, quantity_kind_id,
            default_number, minimum_number, maximum_number)
            VALUES ({}, {}, {}, '{name}', {kind});",
        blob(id),
        blob(tenant.organization()),
        blob(template),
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
