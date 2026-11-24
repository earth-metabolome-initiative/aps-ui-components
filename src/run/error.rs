//! Why the run model refused an action.

use diesel_builders::BuilderError;
use validation_errors::ValidationError;

use super::{Action, Situation};

/// Why the run model refused an action.
#[derive(Debug, thiserror::Error)]
pub enum RunError {
    /// The template is typed, and its procedures are rows of a typed table
    /// the model cannot write yet.
    #[error(
        "template \"{template}\" records its procedures in `{table}`, which the runner cannot write yet"
    )]
    TypedTemplate {
        /// Name of the template.
        template: String,
        /// Typed template table it belongs to.
        table: String,
    },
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
    #[error("binding {binding} has runs that already left planned, skip them instead")]
    RepeatRunsStarted {
        /// The binding the runs repeat over.
        binding: rosetta_uuid::Uuid,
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
