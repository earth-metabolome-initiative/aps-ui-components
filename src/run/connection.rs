//! The connections the run model drives: a client's SQLite replica and the
//! PostgreSQL server alike. Every statement the model runs is named here, and
//! [`RunConnection`] holds for any connection that runs them all.

use aps::{
    Procedure, ProcedureAsset, ProcedureParameterValue, TypedRows, asset_models, assets,
    procedure_assets, procedure_parameter_values, procedure_templates, procedures, resources,
    table_names,
};
use aps_traits::validation::IntoValidationError;
use diesel::{
    Connection, QueryResult, RunQueryDsl,
    associations::HasTable,
    connection::LoadConnection,
    dsl::{And, Eq, EqAny, Filter, Find, Limit, Select, Update},
    query_builder::{DeleteStatement, IntoUpdateTarget},
    query_dsl::{LoadQuery, methods::ExecuteDsl},
};
use diesel_builders::{BuilderResult, HasTableExt, Insert, TableBuilder, TableExt};
use rosetta_utc::TimestampUTC;
use rosetta_uuid::Uuid;

/// The statement deleting the rows `Target` selects.
type Delete<Target> =
    DeleteStatement<<Target as HasTable>::Table, <Target as IntoUpdateTarget>::WhereClause>;

/// The `procedures` row of a key.
type ProcedureRow = Find<procedures::table, (Uuid, Uuid)>;

/// The `procedure_assets` row of a key.
type BindingRow = Find<procedure_assets::table, (Uuid, Uuid)>;

/// The `procedure_parameter_values` row of a procedure's and a parameter's
/// keys.
type ValueRow = Find<procedure_parameter_values::table, (Uuid, Uuid, Uuid, Uuid)>;

/// Starting a procedure: its status, start and performer.
pub type StartStatement = Update<
    ProcedureRow,
    (
        Eq<procedures::status_id, &'static str>,
        Eq<procedures::started_at, Option<TimestampUTC>>,
        Eq<procedures::performed_by_id, Option<Uuid>>,
    ),
>;

/// Skipping a procedure: its status, end and, when given, the reason as its
/// note.
pub type SkipStatement = Update<
    ProcedureRow,
    (
        Eq<procedures::status_id, &'static str>,
        Eq<procedures::ended_at, Option<TimestampUTC>>,
        Option<Eq<procedures::note, String>>,
    ),
>;

/// Completing or aborting a procedure: its status and end.
pub type CloseStatement = Update<
    ProcedureRow,
    (Eq<procedures::status_id, &'static str>, Eq<procedures::ended_at, Option<TimestampUTC>>),
>;

/// Scheduling a procedure: when it is planned for and who performs it.
pub type ScheduleStatement = Update<
    ProcedureRow,
    (
        Eq<procedures::planned_for, Option<TimestampUTC>>,
        Eq<procedures::performed_by_id, Option<Uuid>>,
    ),
>;

/// Setting or clearing a procedure's note.
pub type NoteStatement = Update<ProcedureRow, Eq<procedures::note, Option<String>>>;

/// Making a binding hold another model or asset.
pub type RebindStatement = Update<
    BindingRow,
    (
        Eq<procedure_assets::asset_model_namespace_id, Uuid>,
        Eq<procedure_assets::asset_model_id, Uuid>,
        Eq<procedure_assets::asset_namespace_id, Option<Uuid>>,
        Eq<procedure_assets::asset_id, Option<Uuid>>,
    ),
>;

/// Replacing a recorded parameter value.
pub type RecordStatement = Update<
    ValueRow,
    (
        Eq<procedure_parameter_values::number_value, Option<f64>>,
        Eq<procedure_parameter_values::text_value, Option<String>>,
        Eq<procedure_parameter_values::boolean_value, Option<bool>>,
    ),
>;

/// Removing a recorded parameter value.
pub type ClearStatement = Delete<ValueRow>;

/// Removing every parameter value a procedure recorded.
pub type DeleteValuesStatement = Delete<
    Filter<
        procedure_parameter_values::table,
        And<
            Eq<procedure_parameter_values::procedure_namespace_id, Uuid>,
            Eq<procedure_parameter_values::procedure_id, Uuid>,
        >,
    >,
>;

/// Removing every binding of a procedure.
pub type DeleteBindingsStatement = Delete<
    Filter<
        procedure_assets::table,
        And<
            Eq<procedure_assets::procedure_namespace_id, Uuid>,
            Eq<procedure_assets::procedure_id, Uuid>,
        >,
    >,
>;

/// Removing a procedure's `procedures` row.
pub type DeleteProcedureStatement = Delete<ProcedureRow>;

/// Removing a procedure's `resources` row.
pub type DeleteResourceStatement = Delete<Find<resources::table, (Uuid, Uuid)>>;

/// Removing a binding.
pub type DeleteBindingStatement = Delete<BindingRow>;

/// The procedures of the run a root heads.
pub type RunProceduresQuery = Filter<
    procedures::table,
    And<Eq<procedures::root_procedure_namespace_id, Uuid>, Eq<procedures::root_procedure_id, Uuid>>,
>;

/// The bindings of procedures of any namespace with the given identifiers.
pub type BindingsQuery =
    Filter<procedure_assets::table, EqAny<procedure_assets::procedure_id, Vec<Uuid>>>;

/// The parameter values of procedures of any namespace with the given
/// identifiers.
pub type ValuesQuery = Filter<
    procedure_parameter_values::table,
    EqAny<procedure_parameter_values::procedure_id, Vec<Uuid>>,
>;

/// The procedure table the schema pairs with the table of a procedure
/// template.
pub type InstanceTableQuery = Limit<
    Select<
        Filter<
            table_names::table,
            EqAny<
                table_names::id,
                Select<
                    Find<procedure_templates::table, (Uuid, Uuid)>,
                    procedure_templates::table_name_id,
                >,
            >,
        >,
        table_names::instance_table_name_id,
    >,
>;

/// The table of an asset model.
pub type ModelTableQuery =
    Limit<Select<Find<asset_models::table, (Uuid, Uuid)>, asset_models::table_name_id>>;

/// A connection that runs `Statement`.
pub trait Executes<Statement> {
    /// Runs `statement`, returning how many rows it changed.
    ///
    /// # Errors
    ///
    /// Returns the database's refusal.
    fn execute_statement(&mut self, statement: Statement) -> QueryResult<usize>;
}

impl<C, Statement> Executes<Statement> for C
where
    C: Connection,
    Statement: ExecuteDsl<C>,
{
    fn execute_statement(&mut self, statement: Statement) -> QueryResult<usize> {
        ExecuteDsl::execute(statement, self)
    }
}

/// A connection that loads the rows of `Query` as `Row`.
pub trait Loads<Query, Row> {
    /// Every row `query` selects.
    ///
    /// # Errors
    ///
    /// Returns the error of the connection.
    fn load_rows(&mut self, query: Query) -> QueryResult<Vec<Row>>;

    /// The first row `query` selects.
    ///
    /// # Errors
    ///
    /// Returns [`diesel::result::Error::NotFound`] when it selects none, and
    /// the error of the connection.
    fn first_row(&mut self, query: Query) -> QueryResult<Row>;
}

impl<C, Query, Row> Loads<Query, Row> for C
where
    C: Connection,
    Query: RunQueryDsl<C> + for<'query> LoadQuery<'query, C, Row>,
{
    fn load_rows(&mut self, query: Query) -> QueryResult<Vec<Row>> {
        query.load(self)
    }

    fn first_row(&mut self, query: Query) -> QueryResult<Row> {
        query.get_result(self)
    }
}

/// A connection that inserts the rows `Builder` holds.
pub trait Inserts<Builder: HasTableExt> {
    /// Why the builder refuses its rows.
    type Error: IntoValidationError;

    /// Inserts the rows of `builder`, returning the model of its table.
    ///
    /// # Errors
    ///
    /// Returns the builder's or the database's refusal.
    fn insert_rows(
        &mut self,
        builder: Builder,
    ) -> BuilderResult<<Builder::Table as TableExt>::Model, Self::Error>;
}

impl<C, Builder> Inserts<Builder> for C
where
    Builder: Insert<C>,
    Builder::ValidationError: IntoValidationError,
{
    type Error = Builder::ValidationError;

    fn insert_rows(
        &mut self,
        builder: Builder,
    ) -> BuilderResult<<Builder::Table as TableExt>::Model, Self::Error> {
        builder.insert(self)
    }
}

/// A connection the run model drives, which runs every statement the model
/// writes and reads.
pub trait RunConnection:
    LoadConnection
    + TypedRows
    + Executes<StartStatement>
    + Executes<SkipStatement>
    + Executes<CloseStatement>
    + Executes<ScheduleStatement>
    + Executes<NoteStatement>
    + Executes<RebindStatement>
    + Executes<RecordStatement>
    + Executes<ClearStatement>
    + Executes<DeleteValuesStatement>
    + Executes<DeleteBindingsStatement>
    + Executes<DeleteProcedureStatement>
    + Executes<DeleteResourceStatement>
    + Executes<DeleteBindingStatement>
    + Loads<RunProceduresQuery, Procedure>
    + Loads<BindingsQuery, ProcedureAsset>
    + Loads<ValuesQuery, ProcedureParameterValue>
    + Loads<InstanceTableQuery, Option<String>>
    + Loads<ModelTableQuery, String>
    + Inserts<TableBuilder<procedures::table>>
    + Inserts<TableBuilder<procedure_assets::table>>
    + Inserts<TableBuilder<procedure_parameter_values::table>>
    + Inserts<TableBuilder<assets::table>>
{
}

impl<C> RunConnection for C where
    C: LoadConnection
        + TypedRows
        + Executes<StartStatement>
        + Executes<SkipStatement>
        + Executes<CloseStatement>
        + Executes<ScheduleStatement>
        + Executes<NoteStatement>
        + Executes<RebindStatement>
        + Executes<RecordStatement>
        + Executes<ClearStatement>
        + Executes<DeleteValuesStatement>
        + Executes<DeleteBindingsStatement>
        + Executes<DeleteProcedureStatement>
        + Executes<DeleteResourceStatement>
        + Executes<DeleteBindingStatement>
        + Loads<RunProceduresQuery, Procedure>
        + Loads<BindingsQuery, ProcedureAsset>
        + Loads<ValuesQuery, ProcedureParameterValue>
        + Loads<InstanceTableQuery, Option<String>>
        + Loads<ModelTableQuery, String>
        + Inserts<TableBuilder<procedures::table>>
        + Inserts<TableBuilder<procedure_assets::table>>
        + Inserts<TableBuilder<procedure_parameter_values::table>>
        + Inserts<TableBuilder<assets::table>>
{
}
