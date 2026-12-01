//! Why the run model refused an action.

use diesel_builders::BuilderError;
use procedure_like::rows::TypedRowError;
use validation_errors::ValidationError;

use super::{Action, Situation};

/// Why the run model refused an action.
#[derive(Debug, thiserror::Error)]
pub enum RunError {
    /// A typed table does not exist under the name the row gives, or does
    /// not take a column or a value given for it.
    #[error(transparent)]
    Typed(TypedRowError),
    /// The state table refuses the action in the procedure's situation.
    #[error("cannot {action} a procedure that is {situation}")]
    Refused {
        /// The refused action.
        action: Action,
        /// The situation of the procedure.
        situation: Situation,
    },
    /// The root of a run cannot be skipped, since only a step can.
    #[error("the root of a run cannot be skipped")]
    RootSkipped,
    /// A run of a step repeating over the binding, or a procedure below
    /// one, is no longer planned, so the binding stays and the run is
    /// skipped instead.
    #[error("binding {} has runs that already left planned, skip them instead", .binding.id)]
    RepeatRunsStarted {
        /// The binding the runs repeat over.
        binding: aps::aps_assets::ProcedureAssetKey,
    },
    /// A builder refused a row before it reached the database.
    #[error(transparent)]
    Builder(BuilderError<ValidationError>),
    /// The database refused a statement, with the schema's message.
    #[error(transparent)]
    Diesel(#[from] diesel::result::Error),
}

impl From<BuilderError<ValidationError>> for RunError {
    fn from(error: BuilderError<ValidationError>) -> Self {
        match error {
            BuilderError::Diesel(error) => Self::Diesel(error),
            error => Self::Builder(error),
        }
    }
}

impl From<TypedRowError> for RunError {
    fn from(error: TypedRowError) -> Self {
        match error {
            TypedRowError::Database(error) => Self::Diesel(error),
            TypedRowError::Validation(error) => Self::Builder(BuilderError::Validation(error)),
            TypedRowError::Incomplete(error) => Self::Builder(BuilderError::Incomplete(error)),
            error => Self::Typed(error),
        }
    }
}
