//! The actions of the state table that change the assets a procedure binds,
//! each judged against the situation [`Run`] derives and written in one
//! transaction. Binding a repeat slot plans the runs of the steps repeating
//! over it, and unbinding it deletes them while they are all planned.

use aps_asset_model_ancestors::{procedure_assets, procedure_template_slot_bindings};
use aps_procedure_templates::{
    procedure_template_slots, procedure_template_steps, procedure_templates,
};
use aps_procedures::{procedure_parameter_values, procedures};
use aps_resources::{ownables, resources};
use aps_traits::validation::flatten;
use diesel::{Connection, ExpressionMethods, QueryDsl, RunQueryDsl, SqliteConnection};
use diesel_builders::{BuildableTable, GetColumnExt, Insert, SetColumnExt};
use rosetta_uuid::Uuid;

use super::{Action, Run, RunError, plan::Planner};

/// What a binding holds: an asset model, and the asset when it is tracked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Holding {
    /// Model of the asset, equal to or below the slot's.
    pub model: Uuid,
    /// The tracked asset, none when only its model is known.
    pub asset: Option<Uuid>,
}

impl Run {
    /// The bindings of the parent procedure that the slot `slot` of the
    /// procedure `id` may inherit: the parent's bindings of the parent slot
    /// its step binds `slot` to, only the run's own repeat binding for the
    /// repeat slot. None when its step binds no parent slot to `slot`, which
    /// then takes assets of its own.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    #[must_use]
    pub fn inheritable(&self, id: Uuid, slot: Uuid) -> Option<Vec<Uuid>> {
        let procedure = &self.procedures[&id];
        let (parent, _, step) = self.step_of(procedure)?;
        let parent_slot =
            step.binding_of(slot)?.get_column::<procedure_template_slot_bindings::parent_slot_id>();
        if step.step().get_column::<procedure_template_steps::repeat_slot_id>() == Some(parent_slot)
        {
            return Some(
                procedure
                    .get_column::<procedures::repeat_procedure_asset_id>()
                    .into_iter()
                    .collect(),
            );
        }
        Some(
            self.bindings
                .iter()
                .filter(|(_, binding)| {
                    binding.get_column::<procedure_assets::procedure_id>() == parent
                        && binding.get_column::<procedure_assets::slot_id>() == parent_slot
                })
                .map(|(id, _)| *id)
                .collect(),
        )
    }

    /// Binds `holding` to the slot `slot` of the procedure `id`, planning
    /// the runs, recorded by `author`, of every step repeating over the
    /// slot. Returns the identifier of the binding.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Refused`] for a closed procedure, and the
    /// database's refusal, a slot its step binds to a parent slot, a full
    /// slot or an asset another run consumes among them.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run or `slot` not a slot
    /// of its template.
    pub fn bind(
        &self,
        id: Uuid,
        slot: Uuid,
        holding: Holding,
        author: Uuid,
        conn: &mut SqliteConnection,
    ) -> Result<Uuid, RunError> {
        self.judge(Action::Bind, id)?;
        conn.transaction(|conn| self.insert_binding(id, slot, holding, None, author, conn))
    }

    /// Binds to the slot `slot` of the procedure `id` what the parent's
    /// binding `parent_binding` holds, one of [`Run::inheritable`], planning
    /// the runs, recorded by `author`, of every step repeating over the
    /// slot. Returns the identifier of the binding.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Refused`] for a closed procedure, and the
    /// database's refusal, a binding the slot cannot inherit among them.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run below the root,
    /// `slot` not a slot of its template or `parent_binding` not a binding
    /// of the run.
    pub fn inherit(
        &self,
        id: Uuid,
        slot: Uuid,
        parent_binding: Uuid,
        author: Uuid,
        conn: &mut SqliteConnection,
    ) -> Result<Uuid, RunError> {
        self.judge(Action::Bind, id)?;
        let row = &self.bindings[&parent_binding];
        let holding = Holding {
            model: row.get_column::<procedure_assets::asset_model_id>(),
            asset: row.get_column::<procedure_assets::asset_id>(),
        };
        let parent = self.procedures[&id]
            .get_column::<procedures::parent_procedure_id>()
            .expect("only a step inherits a binding");
        conn.transaction(|conn| {
            self.insert_binding(id, slot, holding, Some((parent_binding, parent)), author, conn)
        })
    }

    /// Makes the binding `binding` hold `holding`.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Refused`] for a closed procedure, and the
    /// database's refusal, a binding a step or a repeated run inherits
    /// among them.
    ///
    /// # Panics
    ///
    /// Panics when `binding` is not a binding of the run.
    pub fn rebind(
        &self,
        binding: Uuid,
        holding: Holding,
        conn: &mut SqliteConnection,
    ) -> Result<(), RunError> {
        self.judge(
            Action::Bind,
            self.bindings[&binding].get_column::<procedure_assets::procedure_id>(),
        )?;
        diesel::update(procedure_assets::table.find(binding))
            .set((
                procedure_assets::asset_model_id.eq(holding.model),
                procedure_assets::asset_id.eq(holding.asset),
            ))
            .execute(conn)?;
        Ok(())
    }

    /// Removes the binding `binding`, after deleting the runs of the steps
    /// repeating over it, each with its tree deepest first.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Refused`] for a closed procedure,
    /// [`RunError::RepeatRunsStarted`] when a run of the binding or a
    /// procedure below one is no longer planned, and the database's
    /// refusal, a binding a step inherits among them.
    ///
    /// # Panics
    ///
    /// Panics when `binding` is not a binding of the run.
    pub fn unbind(&self, binding: Uuid, conn: &mut SqliteConnection) -> Result<(), RunError> {
        self.judge(
            Action::Unbind,
            self.bindings[&binding].get_column::<procedure_assets::procedure_id>(),
        )?;
        let mut doomed = Vec::new();
        for (run, procedure) in &self.procedures {
            if procedure.get_column::<procedures::repeat_procedure_asset_id>() == Some(binding) {
                self.after_descendants(*run, &mut doomed);
            }
        }
        if doomed.iter().any(|procedure| {
            self.procedures[procedure].get_column_ref::<procedures::status_id>() != "planned"
        }) {
            return Err(RunError::RepeatRunsStarted { binding });
        }
        conn.transaction(|conn| {
            for procedure in doomed {
                diesel::delete(
                    procedure_parameter_values::table
                        .filter(procedure_parameter_values::procedure_id.eq(procedure)),
                )
                .execute(conn)?;
                diesel::delete(
                    procedure_assets::table.filter(procedure_assets::procedure_id.eq(procedure)),
                )
                .execute(conn)?;
                diesel::delete(procedures::table.find(procedure)).execute(conn)?;
                diesel::delete(ownables::table.filter(ownables::id.eq(procedure))).execute(conn)?;
                diesel::delete(resources::table.filter(resources::id.eq(procedure)))
                    .execute(conn)?;
            }
            diesel::delete(procedure_assets::table.find(binding)).execute(conn)?;
            Ok(())
        })
    }

    /// Inserts the binding of `holding` to the slot `slot` of the procedure
    /// `id`, inheriting the parent binding and procedure `parent` when
    /// given, and plans the runs of the steps repeating over the slot.
    pub(super) fn insert_binding(
        &self,
        id: Uuid,
        slot: Uuid,
        holding: Holding,
        parent: Option<(Uuid, Uuid)>,
        author: Uuid,
        conn: &mut SqliteConnection,
    ) -> Result<Uuid, RunError> {
        let procedure = &self.procedures[&id];
        let template =
            self.graph.template(procedure.get_column::<procedures::procedure_template_id>());
        let slot_row = template.slot(slot).expect("the slot belongs to the procedure's template");
        let binding = Uuid::new_v4();
        flatten(
            procedure_assets::table::builder()
                .set_column::<procedure_assets::id>(binding)
                .set_column::<procedure_assets::organization_id>(
                    procedure.get_column::<procedures::organization_id>(),
                )
                .set_column::<procedure_assets::procedure_id>(id)
                .set_column::<procedure_assets::procedure_template_id>(
                    template.template().get_column::<procedure_templates::id>(),
                )
                .set_column::<procedure_assets::status_id>(
                    procedure.get_column::<procedures::status_id>(),
                )
                .set_column::<procedure_assets::slot_id>(slot)
                .set_column::<procedure_assets::slot_asset_model_id>(
                    slot_row.get_column::<procedure_template_slots::asset_model_id>(),
                )
                .set_column::<procedure_assets::slot_role_id>(
                    slot_row.get_column::<procedure_template_slots::role_id>(),
                )
                .set_column::<procedure_assets::asset_model_id>(holding.model)
                .set_column::<procedure_assets::asset_id>(holding.asset)
                .set_column::<procedure_assets::parent_procedure_asset_id>(
                    parent.map(|(row, _)| row),
                )
                .set_column::<procedure_assets::parent_procedure_id>(
                    parent.map(|(_, procedure)| procedure),
                )
                .insert(conn),
        )?;
        Planner::repeat(&self.graph, procedure, slot, binding, author, conn)?;
        Ok(binding)
    }
}
