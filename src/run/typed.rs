//! The rows a run writes beside `procedures` and `procedure_assets`: the
//! measurements of a procedure of a typed template, and the asset a
//! `produced` slot creates. The model knows the typed tables only by
//! `table_name_id` and reaches them through [`aps::TypedRows`].

use aps::{
    TypedRows, asset_model_shape, asset_models, assets, ownables, procedure_shape, resources,
};
use aps_procedures::procedures;
use diesel::{Connection, QueryDsl, RunQueryDsl, SqliteConnection};
use diesel_builders::{
    BuildableTable, GetColumnExt, Insert, SetColumnExt, TableExt, TrySetColumnExt,
};
use procedure_like::{
    rows::{AssetColumns, ColumnValue, TypedRowError},
    shape::ProcedureShape,
};
use rosetta_uuid::Uuid;

use super::{Action, Holding, Run, RunError};

/// An asset a `produced` slot creates.
#[derive(Debug, Clone, PartialEq)]
pub struct NewAsset {
    /// Model of the asset, equal to or below the slot's.
    pub model: Uuid,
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
    pub fn measurement_shape(&self, id: Uuid) -> Option<&'static ProcedureShape> {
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
    pub fn measurements(
        &self,
        id: Uuid,
        conn: &mut SqliteConnection,
    ) -> Result<Vec<(&'static str, Option<ColumnValue>)>, RunError> {
        let table = self.procedures[&id].get_column_ref::<procedures::table_name_id>();
        Ok(conn.typed_values(table, id)?)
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
    pub fn measure(
        &self,
        id: Uuid,
        values: &[(&str, Option<ColumnValue>)],
        conn: &mut SqliteConnection,
    ) -> Result<(), RunError> {
        self.judge(Action::Record, id)?;
        let table = self.procedures[&id].get_column_ref::<procedures::table_name_id>();
        conn.set_measurements(table, id, values)?;
        Ok(())
    }

    /// Creates `asset`, recorded by `author` in the project of the procedure
    /// `id`, and binds it to the `produced` slot `slot` of the procedure, in
    /// one transaction. Returns the identifier of the binding.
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
    pub fn produce(
        &self,
        id: Uuid,
        slot: Uuid,
        asset: NewAsset,
        author: Uuid,
        conn: &mut SqliteConnection,
    ) -> Result<Uuid, RunError> {
        self.judge(Action::Bind, id)?;
        let procedure = &self.procedures[&id];
        let columns = AssetColumns {
            id: Uuid::new_v4(),
            organization_id: procedure.get_column::<procedures::organization_id>(),
            project_id: procedure.get_column::<procedures::project_id>(),
            created_by_id: author,
            model_id: asset.model,
            name: asset.name,
            description: asset.description,
        };
        conn.transaction(|conn| {
            let model_table: String = asset_models::table
                .find(asset.model)
                .select(asset_models::table_name_id)
                .first(conn)?;
            match asset_model_shape(&model_table) {
                Some(shape) => {
                    conn.insert_produced_asset(shape.asset_table_name, &columns, &asset.values)?;
                }
                None if model_table == <asset_models::table as TableExt>::TABLE_NAME => {
                    insert_plain_asset(&columns, &asset.values, conn)?;
                }
                None => return Err(TypedRowError::UnknownTable(model_table).into()),
            }
            let holding = Holding { model: asset.model, asset: Some(columns.id) };
            self.insert_binding(id, slot, holding, None, author, conn)
        })
    }
}

/// Inserts the `assets` row of an asset of a model of no typed table, which
/// takes no column beyond those of `columns`.
fn insert_plain_asset(
    columns: &AssetColumns,
    values: &[(&'static str, ColumnValue)],
    conn: &mut SqliteConnection,
) -> Result<(), TypedRowError> {
    if let Some((column, _)) = values.first() {
        return Err(TypedRowError::UnknownColumn {
            table: <assets::table as TableExt>::TABLE_NAME,
            column: (*column).to_owned(),
        });
    }
    let builder = assets::table::try_builder()?
        .set_column::<resources::id>(columns.id)
        .set_column::<resources::organization_id>(columns.organization_id)
        .set_column::<ownables::organization_id>(columns.organization_id)
        .set_column::<ownables::project_id>(columns.project_id)
        .set_column::<ownables::created_by_id>(columns.created_by_id)
        .set_column::<assets::organization_id>(columns.organization_id)
        .set_column::<assets::project_id>(columns.project_id)
        .set_column::<assets::table_name_id>(<assets::table as TableExt>::TABLE_NAME.to_owned())
        .set_column::<assets::model_id>(columns.model_id)
        .try_set_column::<assets::name>(columns.name.clone())?
        .try_set_column::<assets::description>(columns.description.clone())?;
    builder.insert(conn)?;
    Ok(())
}
