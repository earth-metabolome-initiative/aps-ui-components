//! The bench every run-model cell acts on, over the store of its test
//! target.

use std::sync::Arc;

use aps::{
    ProcedureTemplateSlot,
    aps_procedures::ProcedureKey,
    aps_resources::{ProcedureTemplateSlotKey, ProcedureTemplateStepKey},
    asset_models, procedure_template_slots, procedure_template_steps, procedure_templates,
    procedures,
};
use aps_test_utils::Tenant;
use aps_traits::{ProcedureTemplateNode, ProcedureTemplateStepNode, SlotRole};
use aps_ui_components::run::{Author, Holding, Run, RunError, RunScope, keys, start};
use diesel::{ExpressionMethods, QueryDsl, QueryResult, RunQueryDsl};
use diesel_builders::{GetModel, NestedModel, prelude::*};
use procedure_template_visitor::ProcedureTemplateGraph;
use rosetta_utc::TimestampUTC;
use rosetta_uuid::Uuid;

use crate::{Store, StoreConnection};

/// The root step of the pizza that prepares the dough.
pub(crate) const PREPARE: &str = "prepare the dough";

/// A store holding a published template, acting as its tenant's user.
pub(crate) struct Bench {
    pub(crate) store: Store,
    pub(crate) scope: RunScope,
    pub(crate) graph: Arc<ProcedureTemplateGraph>,
}

impl Bench {
    /// A bench holding a pizza with `toppings`.
    pub(crate) fn new(toppings: &[&str]) -> Self {
        Self::with(|tenant, conn| {
            let pizza = tenant.pizza(toppings, conn);
            ProcedureTemplateGraph::new(pizza.template(), conn)
        })
    }

    /// A bench holding "Build a fridge", whose slot `fridge` produces one
    /// fridge, a container.
    pub(crate) fn fridge_builder() -> Self {
        Self::with(|tenant, conn| {
            let fridge = tenant.container_model("Fridge", conn);
            producer(tenant, "Build a fridge", "fridge", &fridge, conn)
        })
    }

    /// A bench holding the template `build` inserts and publishes.
    pub(crate) fn with(
        build: impl FnOnce(&Tenant, &mut StoreConnection) -> QueryResult<ProcedureTemplateGraph>,
    ) -> Self {
        let mut store = Store::new();
        let tenant = store.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
        store.act_as(Some(tenant.user()));
        let graph = store.write(|conn| build(&tenant, conn)).unwrap();
        let scope = RunScope {
            organization: tenant.organization(),
            project: tenant.project(),
            author: Author { user: tenant.user(), namespace: tenant.namespace() },
        };
        Self { store, scope, graph: Arc::new(graph) }
    }

    /// Runs `action` as a client write, its refusal rolled back.
    pub(crate) fn write<T>(
        &mut self,
        action: impl FnOnce(&mut StoreConnection) -> Result<T, RunError>,
    ) -> Result<T, RunError> {
        let mut refusal = None;
        let outcome = self.store.write(|conn| {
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

    /// Starts a run of the template now, returning its root.
    pub(crate) fn start(&mut self) -> ProcedureKey {
        let (graph, scope) = (Arc::clone(&self.graph), self.scope);
        self.write(|conn| start(&graph, scope, TimestampUTC::now(), conn)).unwrap()
    }

    /// The run `root` heads, as the store holds it.
    pub(crate) fn run(&mut self, root: ProcedureKey) -> Run {
        Run::load(Arc::clone(&self.graph), root, self.store.connection()).unwrap()
    }

    /// Runs `action` on the run `root` heads, loaded fresh, as a client write.
    pub(crate) fn act<T>(
        &mut self,
        root: ProcedureKey,
        action: impl FnOnce(&Run, &mut StoreConnection) -> Result<T, RunError>,
    ) -> Result<T, RunError> {
        let run = self.run(root);
        self.write(|conn| action(&run, conn))
    }

    /// The key of the root step named `name`.
    pub(crate) fn step(&self, name: &str) -> ProcedureTemplateStepKey {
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
    pub(crate) fn slot(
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

    /// The procedure of the run `root` heads that runs the root step `name`
    /// and is not aborted, else the only one.
    pub(crate) fn procedure(&mut self, root: ProcedureKey, name: &str) -> ProcedureKey {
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

/// Inserts and publishes the template `name` of `tenant`, whose slot `slot`
/// produces one asset of `model`.
pub(crate) fn producer(
    tenant: &Tenant,
    name: &str,
    slot: &str,
    model: &impl GetModel<asset_models::table>,
    conn: &mut StoreConnection,
) -> QueryResult<ProcedureTemplateGraph> {
    let template = tenant.procedure_template(name, conn);
    template.slot(tenant.namespace(), slot, model, SlotRole::Produced, 1, Some(1), conn).unwrap();
    template.publish(conn)?;
    ProcedureTemplateGraph::new(&template, conn)
}

/// A draft "Label tubes" and the published "Label a tube" its step `label`
/// runs.
pub(crate) struct LabelTubes {
    pub(crate) label: NestedModel<procedure_templates::table>,
    pub(crate) template: NestedModel<procedure_templates::table>,
    pub(crate) step: ProcedureTemplateStepKey,
}

/// Inserts "Label tubes" of `tenant` as a draft, whose slot `tube` takes any
/// number of `tube` assets and whose step `label` runs "Label a tube" once per
/// tube. `prepare` adds to "Label a tube" before it is published.
pub(crate) fn label_tubes(
    tenant: &Tenant,
    tube: &impl GetModel<asset_models::table>,
    prepare: impl FnOnce(
        &NestedModel<procedure_templates::table>,
        &mut StoreConnection,
    ) -> QueryResult<()>,
    conn: &mut StoreConnection,
) -> QueryResult<LabelTubes> {
    let namespace = tenant.namespace();
    let label = tenant.procedure_template("Label a tube", conn);
    let labelled =
        label.slot(namespace, "tube", tube, SlotRole::Input, 1, Some(1), conn).expect("label slot");
    prepare(&label, conn)?;
    label.publish(conn)?;
    let template = tenant.procedure_template("Label tubes", conn);
    let tubes =
        template.slot(namespace, "tube", tube, SlotRole::Input, 1, None, conn).expect("tubes slot");
    let step = template.step(namespace, &label, "label", 0, conn).expect("label step");
    step.bind(&labelled, &tubes, conn).expect("bind the labelled tube");
    let (step, tubes) = (step.key(), tubes.key());
    diesel::update(procedure_template_steps::table.find((step.namespace_id, step.id)))
        .set((
            procedure_template_steps::repeat_slot_namespace_id.eq(Some(tubes.namespace_id)),
            procedure_template_steps::repeat_slot_id.eq(Some(tubes.id)),
        ))
        .execute(conn)?;
    Ok(LabelTubes { label, template, step })
}

/// "Pizza night" of `tenant` as the graph [`night_template`] inserts.
pub(crate) fn pizza_night(
    tenant: &Tenant,
    conn: &mut StoreConnection,
) -> QueryResult<ProcedureTemplateGraph> {
    let brush = tenant.asset_model("Cleaning brush", None, conn);
    let night = night_template(tenant, &brush, conn)?;
    ProcedureTemplateGraph::new(&night.template, conn)
}

/// A published "Pizza night" and its slot `brush`.
pub(crate) struct Night {
    pub(crate) template: NestedModel<procedure_templates::table>,
    pub(crate) brush: ProcedureTemplateSlot,
}

/// Inserts and publishes "Pizza night" of `tenant`, whose steps "first pizza"
/// and "second pizza" both run Make a pizza with olives, and whose step
/// "clean the oven" runs "Clean the oven", which has no steps, after both
/// with the night's slot `brush` of `brush` assets.
pub(crate) fn night_template(
    tenant: &Tenant,
    brush: &impl GetModel<asset_models::table>,
    conn: &mut StoreConnection,
) -> QueryResult<Night> {
    let namespace = tenant.namespace();
    let pizza = tenant.pizza(&["Add olives"], conn);
    let clean = tenant.procedure_template("Clean the oven", conn);
    let clean_brush = clean
        .slot(namespace, "brush", brush, SlotRole::Instrument, 1, Some(1), conn)
        .expect("brush slot");
    clean.publish(conn)?;
    let night = tenant.procedure_template("Pizza night", conn);
    let night_brush = night
        .slot(namespace, "brush", brush, SlotRole::Instrument, 1, Some(1), conn)
        .expect("night brush slot");
    let first = night.step(namespace, pizza.template(), "first pizza", 0, conn).expect("first");
    let second = night.step(namespace, pizza.template(), "second pizza", 0, conn).expect("second");
    let cleaning = night.step(namespace, &clean, "clean the oven", 1, conn).expect("clean");
    cleaning.bind(&clean_brush, &night_brush, conn).expect("bind the brush");
    first.precedes(&cleaning, conn).expect("first before cleaning");
    second.precedes(&cleaning, conn).expect("second before cleaning");
    night.publish(conn)?;
    Ok(Night { template: night, brush: night_brush })
}

/// Encodes a namespaced key for replica fixture statements.
pub(crate) fn pair(namespace: Uuid, identifier: Uuid) -> String {
    format!("x'{}', x'{}'", namespace.simple(), identifier.simple())
}

/// Whether `outcome` is the database refusing a write with a message
/// containing `message`.
pub(crate) fn refused_by_schema<T: core::fmt::Debug>(outcome: Result<T, RunError>, message: &str) {
    match outcome {
        Err(RunError::Diesel(error)) => {
            assert!(error.to_string().contains(message), "{error} does not say {message}");
        }
        other => panic!("the schema should refuse with {message}, got {other:?}"),
    }
}
