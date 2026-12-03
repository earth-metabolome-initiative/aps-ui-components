//! The rows a run writes beside `procedures` and `procedure_assets`: the
//! measurements of a procedure of a typed template, and the asset a
//! `produced` slot creates. The model knows the typed tables only by
//! `table_name_id` and reaches them through [`aps::TypedRows`].

use aps::{
    AssetColumns,
    aps_assets::{AssetKey, ProcedureAssetKey},
    aps_procedures::ProcedureKey,
    aps_resources::{AssetModelKey, ProcedureTemplateSlotKey},
    asset_model_shape, asset_models, assets, procedure_shape, procedures, resources,
};
use aps_traits::validation::flatten;
use diesel::QueryDsl;
use diesel_builders::prelude::*;
use procedure_like::{
    rows::{ColumnValue, TypedRowError},
    shape::ProcedureShape,
};

use super::{Action, Author, Holding, Run, RunConnection, RunError, keys};

/// An asset a `produced` slot creates.
#[derive(Debug, Clone, PartialEq)]
pub struct NewAsset {
    /// Model of the asset, equal to or below the slot's.
    pub model: AssetModelKey,
    /// Name of the asset, unique in its project.
    pub name: String,
    /// Description of the asset.
    pub description: Option<String>,
    /// Values of the columns the asset's table requires beyond those of
    /// `assets`, keyed by the names [`aps::asset_model_shape`] gives for
    /// the model's table.
    pub values: Vec<(&'static str, ColumnValue)>,
}

impl Run {
    /// The measurements the template of the procedure `id` declares, none
    /// for a template of no typed table.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    #[must_use]
    pub fn measurement_shape(&self, id: ProcedureKey) -> Option<&'static ProcedureShape> {
        procedure_shape(self.procedures[&id].get_column_ref::<procedures::table_name_id>())
    }

    /// The measurements of the procedure `id`, keyed by the names of its
    /// [`Run::measurement_shape`].
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Typed`] for a procedure of no typed table, and
    /// the database's error.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    pub fn measurements<C: RunConnection>(
        &self,
        id: ProcedureKey,
        conn: &mut C,
    ) -> Result<Vec<(&'static str, Option<ColumnValue>)>, RunError> {
        let table = self.procedures[&id].get_column_ref::<procedures::table_name_id>();
        Ok(conn.typed_values(table, id.into())?)
    }

    /// Sets or clears the measurements `values` of the procedure `id`,
    /// keyed by the names of its [`Run::measurement_shape`].
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Refused`] for a closed procedure,
    /// [`RunError::Typed`] for a procedure of no typed table, a name it does
    /// not measure or a value of another type, and the refusal of the
    /// builder or the database.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    pub fn measure<C: RunConnection>(
        &self,
        id: ProcedureKey,
        values: &[(&str, Option<ColumnValue>)],
        conn: &mut C,
    ) -> Result<(), RunError> {
        self.judge(Action::Record, id)?;
        let table = self.procedures[&id].get_column_ref::<procedures::table_name_id>();
        conn.set_measurements(table, id, values)?;
        Ok(())
    }

    /// Creates `asset`, recorded by `author` in the project of the procedure
    /// `id`, and binds it to the `produced` slot `slot` of the procedure, in
    /// one transaction. Returns the key of the binding.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Refused`] for a closed procedure,
    /// [`RunError::Typed`] for a value the asset's table does not take or a
    /// required one missing, and the refusal of the builder or the
    /// database, a full slot among them.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run or `slot` not a slot
    /// of its template.
    pub fn produce<C: RunConnection>(
        &self,
        id: ProcedureKey,
        slot: ProcedureTemplateSlotKey,
        asset: NewAsset,
        author: Author,
        conn: &mut C,
    ) -> Result<ProcedureAssetKey, RunError> {
        self.judge(Action::Bind, id)?;
        let procedure = &self.procedures[&id];
        let (namespace_id, asset_id) = author.new_key();
        let columns = AssetColumns {
            key: AssetKey { namespace_id, id: asset_id },
            organization: keys::organization(procedure),
            project: keys::project(procedure),
            created_by_id: author.user,
            model: asset.model,
            name: asset.name,
            description: asset.description,
        };
        conn.transaction(|conn| {
            let model_table: String = conn.first_row(
                asset_models::table
                    .find((asset.model.namespace_id, asset.model.id))
                    .select(asset_models::table_name_id)
                    .limit(1),
            )?;
            match asset_model_shape(&model_table) {
                Some(shape) => {
                    conn.insert_produced_asset(shape.asset_table_name, &columns, &asset.values)?;
                }
                None if model_table == <asset_models::table as TableExt>::TABLE_NAME => {
                    insert_plain_asset(&columns, &asset.values, conn)?;
                }
                None => return Err(TypedRowError::UnknownTable(model_table).into()),
            }
            let holding = Holding { model: asset.model, asset: Some(columns.key) };
            self.insert_binding(id, slot, holding, None, author, conn)
        })
    }
}

/// Inserts the `assets` row of an asset of a model of no typed table, which
/// takes no column beyond those of `columns`.
fn insert_plain_asset<C: RunConnection>(
    columns: &AssetColumns,
    values: &[(&'static str, ColumnValue)],
    conn: &mut C,
) -> Result<(), TypedRowError> {
    if let Some((column, _)) = values.first() {
        return Err(TypedRowError::UnknownColumn {
            table: <assets::table as TableExt>::TABLE_NAME,
            column: (*column).to_owned(),
        });
    }
    let builder = assets::table::try_builder()?
        .set_column::<resources::namespace_id>(columns.key.namespace_id)
        .set_column::<resources::id>(columns.key.id)
        .set_column::<resources::organization_namespace_id>(columns.organization.namespace_id)
        .set_column::<resources::organization_id>(columns.organization.id)
        .set_column::<resources::parent_namespace_id>(Some(columns.project.namespace_id))
        .set_column::<resources::parent_id>(Some(columns.project.id))
        .set_column::<resources::created_by_id>(Some(columns.created_by_id))
        .set_column::<assets::organization_namespace_id>(columns.organization.namespace_id)
        .set_column::<assets::organization_id>(columns.organization.id)
        .set_column::<assets::project_namespace_id>(columns.project.namespace_id)
        .set_column::<assets::project_id>(columns.project.id)
        .set_column::<assets::table_name_id>(<assets::table as TableExt>::TABLE_NAME.to_owned())
        .set_column::<assets::model_namespace_id>(columns.model.namespace_id)
        .set_column::<assets::model_id>(columns.model.id)
        .try_set_column::<assets::name>(columns.name.clone())?
        .try_set_column::<assets::description>(columns.description.clone())?;
    flatten(conn.insert_rows(builder))?;
    Ok(())
}
