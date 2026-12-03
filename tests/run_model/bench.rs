//! The bench every run-model cell acts on, over the store of its test
//! target.

use std::sync::Arc;

use aps::{
    aps_procedures::ProcedureKey,
    aps_resources::{ProcedureTemplateSlotKey, ProcedureTemplateStepKey},
    asset_models, procedure_template_slots, procedure_template_steps, procedures,
};
use aps_test_utils::Tenant;
use aps_traits::{ProcedureTemplateNode, SlotRole};
use aps_ui_components::run::{Author, Holding, Run, RunError, RunScope, keys, start};
use diesel::QueryResult;
use diesel_builders::{GetModel, prelude::*};
use procedure_template_visitor::ProcedureTemplateGraph;
use rosetta_utc::TimestampUTC;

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
