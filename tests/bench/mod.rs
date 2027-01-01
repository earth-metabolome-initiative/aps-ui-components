//! The templates the tests and the demo snapshot read, in an APS replica.

pub(crate) mod drawn;

use std::sync::Arc;

use aps::{
    ProcedureTemplateSlot, aps_procedure_template_steps::ProcedureTemplateStepKey, asset_models,
    procedure_template_steps, procedure_templates,
};
use aps_test_utils::{Replica, Tenant};
use aps_traits::{ProcedureTemplateNode, ProcedureTemplateStepNode, SlotRole};
use diesel::{ExpressionMethods, QueryDsl, QueryResult, RunQueryDsl, SqliteConnection};
use diesel_builders::{GetModel, NestedModel, prelude::*};
use procedure_template_visitor::ProcedureTemplateGraph;
use rosetta_uuid::Uuid;

/// The root step of the pizza that prepares the dough.
pub(crate) const PREPARE: &str = "prepare the dough";

/// A replica holding a published template, acting as its tenant's user.
pub(crate) struct Bench {
    pub(crate) store: Replica,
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

    /// A bench holding the template `build` inserts and publishes.
    pub(crate) fn with(
        build: impl FnOnce(&Tenant, &mut SqliteConnection) -> QueryResult<ProcedureTemplateGraph>,
    ) -> Self {
        let mut store = Replica::new();
        let tenant = store.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
        store.act_as(Some(tenant.user()));
        let graph = store.write(|conn| build(&tenant, conn)).unwrap();
        Self { store, graph: Arc::new(graph) }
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
        &mut SqliteConnection,
    ) -> QueryResult<()>,
    conn: &mut SqliteConnection,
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
    diesel::update(procedure_template_steps::table.find((
        step.parent_template_namespace_id,
        step.parent_template_id,
        step.namespace_id,
        step.id,
    )))
    .set((
        procedure_template_steps::flow_slot_namespace_id.eq(Some(tubes.namespace_id)),
        procedure_template_steps::flow_slot_id.eq(Some(tubes.id)),
    ))
    .execute(conn)?;
    Ok(LabelTubes { label, template, step })
}

/// "Pizza night" of `tenant` as the graph [`night_template`] inserts.
pub(crate) fn pizza_night(
    tenant: &Tenant,
    conn: &mut SqliteConnection,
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
    conn: &mut SqliteConnection,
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
