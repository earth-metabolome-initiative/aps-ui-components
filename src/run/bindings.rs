//! The actions of the state table that change the assets a procedure binds,
//! each judged against the situation [`Run`] derives and written in one
//! transaction. Binding a repeat slot plans the runs of the steps repeating
//! over it, and unbinding it deletes them while they are all planned.

use aps::{
    aps_assets::{AssetKey, ProcedureAssetKey},
    aps_procedures::ProcedureKey,
    aps_resources::{AssetModelKey, ProcedureTemplateSlotKey},
    procedure_assets, procedure_parameter_values, procedure_template_slots, procedures, resources,
};
use aps_traits::validation::flatten;
use diesel::{BoolExpressionMethods, ExpressionMethods, QueryDsl};
use diesel_builders::prelude::*;

use super::{Action, Author, Run, RunConnection, RunError, keys, plan::Planner};

/// What a binding holds: an asset model, and the asset when it is tracked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Holding {
    /// Model of the asset, equal to or below the slot's.
    pub model: AssetModelKey,
    /// The tracked asset, none when only its model is known.
    pub asset: Option<AssetKey>,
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
    pub fn inheritable(
        &self,
        id: ProcedureKey,
        slot: ProcedureTemplateSlotKey,
    ) -> Option<Vec<ProcedureAssetKey>> {
        let procedure = &self.procedures[&id];
        let (parent, _, step) = self.step_of(procedure)?;
        let parent_slot = keys::parent_slot(step.binding_of(slot)?);
        if step.repeat_slot() == Some(parent_slot) {
            return Some(keys::repeat(procedure).into_iter().collect());
        }
        Some(
            self.bindings
                .iter()
                .filter(|(_, binding)| {
                    keys::bound_procedure(binding) == parent
                        && keys::bound_slot(binding) == parent_slot
                })
                .map(|(key, _)| *key)
                .collect(),
        )
    }

    /// Binds `holding` to the slot `slot` of the procedure `id`, planning
    /// the runs, recorded by `author`, of every step repeating over the
    /// slot. Returns the key of the binding.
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
    pub fn bind<C: RunConnection>(
        &self,
        id: ProcedureKey,
        slot: ProcedureTemplateSlotKey,
        holding: Holding,
        author: Author,
        conn: &mut C,
    ) -> Result<ProcedureAssetKey, RunError> {
        self.judge(Action::Bind, id)?;
        conn.transaction(|conn| self.insert_binding(id, slot, holding, None, author, conn))
    }

    /// Binds to the slot `slot` of the procedure `id` what the parent's
    /// binding `parent_binding` holds, one of [`Run::inheritable`], planning
    /// the runs, recorded by `author`, of every step repeating over the
    /// slot. Returns the key of the binding.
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
    pub fn inherit<C: RunConnection>(
        &self,
        id: ProcedureKey,
        slot: ProcedureTemplateSlotKey,
        parent_binding: ProcedureAssetKey,
        author: Author,
        conn: &mut C,
    ) -> Result<ProcedureAssetKey, RunError> {
        self.judge(Action::Bind, id)?;
        let row = &self.bindings[&parent_binding];
        let holding = Holding { model: keys::bound_model(row), asset: keys::bound_asset(row) };
        let parent = keys::parent(&self.procedures[&id]).expect("only a step inherits a binding");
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
    pub fn rebind<C: RunConnection>(
        &self,
        binding: ProcedureAssetKey,
        holding: Holding,
        conn: &mut C,
    ) -> Result<(), RunError> {
        self.judge(Action::Bind, keys::bound_procedure(&self.bindings[&binding]))?;
        conn.execute_statement(
            diesel::update(procedure_assets::table.find((binding.namespace_id, binding.id))).set((
                procedure_assets::asset_model_namespace_id.eq(holding.model.namespace_id),
                procedure_assets::asset_model_id.eq(holding.model.id),
                procedure_assets::asset_namespace_id.eq(holding.asset.map(|key| key.namespace_id)),
                procedure_assets::asset_id.eq(holding.asset.map(|key| key.id)),
            )),
        )?;
        Ok(())
    }

    /// Removes the binding `binding`, after deleting the runs of the steps
    /// repeating over it, each with its tree deepest first. The server
    /// removes what the deleted resources own.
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
    pub fn unbind<C: RunConnection>(
        &self,
        binding: ProcedureAssetKey,
        conn: &mut C,
    ) -> Result<(), RunError> {
        self.judge(Action::Unbind, keys::bound_procedure(&self.bindings[&binding]))?;
        let mut doomed = Vec::new();
        for (run, procedure) in &self.procedures {
            if keys::repeat(procedure) == Some(binding) {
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
                conn.execute_statement(diesel::delete(
                    procedure_parameter_values::table.filter(
                        procedure_parameter_values::procedure_namespace_id
                            .eq(procedure.namespace_id)
                            .and(procedure_parameter_values::procedure_id.eq(procedure.id)),
                    ),
                ))?;
                conn.execute_statement(diesel::delete(
                    procedure_assets::table.filter(
                        procedure_assets::procedure_namespace_id
                            .eq(procedure.namespace_id)
                            .and(procedure_assets::procedure_id.eq(procedure.id)),
                    ),
                ))?;
                conn.execute_statement(diesel::delete(
                    procedures::table.find((procedure.namespace_id, procedure.id)),
                ))?;
                conn.execute_statement(diesel::delete(
                    resources::table.find((procedure.namespace_id, procedure.id)),
                ))?;
            }
            conn.execute_statement(diesel::delete(
                procedure_assets::table.find((binding.namespace_id, binding.id)),
            ))?;
            Ok(())
        })
    }

    /// Inserts the binding of `holding` to the slot `slot` of the procedure
    /// `id`, inheriting the parent binding and procedure `parent` when
    /// given, and plans the runs of the steps repeating over the slot.
    pub(super) fn insert_binding<C: RunConnection>(
        &self,
        id: ProcedureKey,
        slot: ProcedureTemplateSlotKey,
        holding: Holding,
        parent: Option<(ProcedureAssetKey, ProcedureKey)>,
        author: Author,
        conn: &mut C,
    ) -> Result<ProcedureAssetKey, RunError> {
        let procedure = &self.procedures[&id];
        let template_key = procedure.procedure_template_key();
        let template = self.graph.template(template_key);
        let slot_row = template.slot(slot).expect("the slot belongs to the procedure's template");
        let slot_model = slot_row.asset_model_key();
        let organization = keys::organization(procedure);
        let (namespace_id, binding_id) = author.new_key();
        let binding = ProcedureAssetKey { namespace_id, id: binding_id };
        flatten(
            conn.insert_rows(
                procedure_assets::table::builder()
                    .set_column::<procedure_assets::namespace_id>(binding.namespace_id)
                    .set_column::<procedure_assets::id>(binding.id)
                    .set_column::<procedure_assets::organization_namespace_id>(
                        organization.namespace_id,
                    )
                    .set_column::<procedure_assets::organization_id>(organization.id)
                    .set_column::<procedure_assets::procedure_namespace_id>(id.namespace_id)
                    .set_column::<procedure_assets::procedure_id>(id.id)
                    .set_column::<procedure_assets::procedure_template_namespace_id>(
                        template_key.namespace_id,
                    )
                    .set_column::<procedure_assets::procedure_template_id>(template_key.id)
                    .set_column::<procedure_assets::slot_namespace_id>(slot.namespace_id)
                    .set_column::<procedure_assets::slot_id>(slot.id)
                    .set_column::<procedure_assets::slot_asset_model_namespace_id>(
                        slot_model.namespace_id,
                    )
                    .set_column::<procedure_assets::slot_asset_model_id>(slot_model.id)
                    .set_column::<procedure_assets::slot_role_id>(
                        slot_row.get_column::<procedure_template_slots::role_id>(),
                    )
                    .set_column::<procedure_assets::asset_model_namespace_id>(
                        holding.model.namespace_id,
                    )
                    .set_column::<procedure_assets::asset_model_id>(holding.model.id)
                    .set_column::<procedure_assets::asset_namespace_id>(
                        holding.asset.map(|key| key.namespace_id),
                    )
                    .set_column::<procedure_assets::asset_id>(holding.asset.map(|key| key.id))
                    .set_column::<procedure_assets::parent_procedure_asset_namespace_id>(
                        parent.map(|(row, _)| row.namespace_id),
                    )
                    .set_column::<procedure_assets::parent_procedure_asset_id>(
                        parent.map(|(row, _)| row.id),
                    )
                    .set_column::<procedure_assets::parent_procedure_namespace_id>(
                        parent.map(|(_, procedure)| procedure.namespace_id),
                    )
                    .set_column::<procedure_assets::parent_procedure_id>(
                        parent.map(|(_, procedure)| procedure.id),
                    ),
            ),
        )?;
        Planner::repeat(&self.graph, procedure, slot, binding, author, conn)?;
        Ok(binding)
    }
}
