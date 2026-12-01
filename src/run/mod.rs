//! The run model without UI. A run is the tree of procedures one root
//! procedure heads. [`plan`] and [`start`] create it whole, and [`Run`]
//! derives from its rows the [`Situation`] of each of its procedures, which
//! chooses the actions a step offers and explains why one is blocked.
//!
//! The model holds no copy of the schema's rules. A write breaking one is
//! refused by the database it runs on, the replica included, and the error
//! carries the schema's own message.

mod bindings;
mod error;
mod events;
pub mod keys;
mod parameters;
mod plan;
mod situation;
mod typed;

pub use bindings::Holding;
pub use error::RunError;
pub use events::Action;
pub use parameters::ParameterValue;
pub use plan::{Author, RunScope, plan, start};
pub use procedure_like::rows::ColumnValue;
pub use situation::{Blocker, Run, Situation};
pub use typed::NewAsset;
