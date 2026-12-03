//! The actions of the state table that change a procedure's own row, each
//! judged against the situation [`Run`] derives and written in one
//! transaction. What the situation leaves to the schema, a missing skip
//! reason or a slot below its minimum, is refused by the database.

use aps::{aps_procedures::ProcedureKey, procedures};
use diesel::{ExpressionMethods, QueryDsl};
use diesel_builders::GetColumnExt;
use rosetta_utc::TimestampUTC;
use rosetta_uuid::Uuid;

use super::{Author, Run, RunConnection, RunError, Situation, keys, plan::Planner};

/// An action on one procedure of a run, named in a refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Starting the procedure.
    Start,
    /// Skipping the procedure.
    Skip,
    /// Completing the procedure.
    Complete,
    /// Aborting the procedure.
    Abort,
    /// Retrying an aborted procedure.
    Retry,
    /// Setting when the procedure is planned for or who performs it.
    Schedule,
    /// Binding an asset or a model to a slot, or changing what a binding
    /// holds.
    Bind,
    /// Removing a binding.
    Unbind,
    /// Recording or clearing a parameter value or a measurement.
    Record,
    /// Editing the procedure's note.
    EditNote,
}

impl core::fmt::Display for Action {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            Self::Start => "start",
            Self::Skip => "skip",
            Self::Complete => "complete",
            Self::Abort => "abort",
            Self::Retry => "retry",
            Self::Schedule => "schedule",
            Self::Bind => "bind an asset of",
            Self::Unbind => "unbind an asset of",
            Self::Record => "record a value of",
            Self::EditNote => "edit the note",
        })
    }
}

/// What the state table does with an action in a situation.
enum Cell {
    /// The action runs.
    Allowed,
    /// The procedure already is where the action leads.
    NoOp,
    /// The action is refused.
    Refused,
}

/// The cell of the state table for `action` in `situation`.
const fn cell(action: Action, situation: &Situation) -> Cell {
    use Situation::{Aborted, Blocked, Completed, InProgress, Ready, Skipped};
    match (action, situation) {
        (Action::EditNote, _)
        | (Action::Start, Ready)
        | (Action::Skip, Blocked(_) | Ready)
        | (
            Action::Abort | Action::Schedule | Action::Bind | Action::Unbind | Action::Record,
            Blocked(_) | Ready | InProgress,
        )
        | (Action::Complete, InProgress)
        | (Action::Retry, Aborted) => Cell::Allowed,
        (Action::Start, InProgress | Completed)
        | (Action::Skip, Skipped)
        | (Action::Complete, Completed)
        | (Action::Abort, Aborted) => Cell::NoOp,
        _ => Cell::Refused,
    }
}

impl Run {
    /// Whether the situation permits `action`, excluding no-ops and skipping
    /// the root.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    #[must_use]
    pub fn offers(&self, action: Action, id: ProcedureKey) -> bool {
        if action == Action::Skip && keys::step(&self.procedures[&id]).is_none() {
            return false;
        }
        matches!(cell(action, &self.situation(id)), Cell::Allowed)
    }

    /// Whether `action` runs on the procedure `id`, `false` when the
    /// procedure already is where it leads.
    pub(super) fn judge(&self, action: Action, id: ProcedureKey) -> Result<bool, RunError> {
        let situation = self.situation(id);
        match cell(action, &situation) {
            Cell::Allowed => Ok(true),
            Cell::NoOp => Ok(false),
            Cell::Refused => Err(RunError::Refused { action, situation }),
        }
    }

    /// Starts the procedure `id` at `at`, performed by `performer`.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Refused`] unless the procedure is ready, naming
    /// what blocks it when it is blocked, and the database's refusal.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    pub fn start<C: RunConnection>(
        &self,
        id: ProcedureKey,
        at: TimestampUTC,
        performer: Uuid,
        conn: &mut C,
    ) -> Result<(), RunError> {
        if self.judge(Action::Start, id)? {
            conn.execute_statement(
                diesel::update(procedures::table.find((id.namespace_id, id.id))).set((
                    procedures::status_id.eq("in_progress"),
                    procedures::started_at.eq(Some(at)),
                    procedures::performed_by_id.eq(Some(performer)),
                )),
            )?;
        }
        Ok(())
    }

    /// Skips the planned procedure `id` at `at`, after its open descendants
    /// deepest first, writing `reason` to the note of each. A step the
    /// template does not mark optional needs the reason.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::RootSkipped`] for the root, [`RunError::Refused`]
    /// unless the procedure is planned, and the database's refusal, a
    /// required step without a reason among them.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    pub fn skip<C: RunConnection>(
        &self,
        id: ProcedureKey,
        at: TimestampUTC,
        reason: Option<&str>,
        conn: &mut C,
    ) -> Result<(), RunError> {
        if self.procedures[&id].get_column::<procedures::step_id>().is_none() {
            return Err(RunError::RootSkipped);
        }
        if !self.judge(Action::Skip, id)? {
            return Ok(());
        }
        conn.transaction(|conn| {
            for procedure in self.open_descendants(id).into_iter().chain([id]) {
                conn.execute_statement(
                    diesel::update(procedures::table.find((procedure.namespace_id, procedure.id)))
                        .set((
                            procedures::status_id.eq("skipped"),
                            procedures::ended_at.eq(Some(at)),
                            reason.map(|reason| procedures::note.eq(reason.to_owned())),
                        )),
                )?;
            }
            Ok(())
        })
    }

    /// Completes the procedure `id` in progress at `at`.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Refused`] unless the procedure is in progress,
    /// and the database's refusal, a slot below its minimum, a required
    /// parameter or step left open or an open child among them.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    pub fn complete<C: RunConnection>(
        &self,
        id: ProcedureKey,
        at: TimestampUTC,
        conn: &mut C,
    ) -> Result<(), RunError> {
        if self.judge(Action::Complete, id)? {
            conn.execute_statement(
                diesel::update(procedures::table.find((id.namespace_id, id.id))).set((
                    procedures::status_id.eq("completed"),
                    procedures::ended_at.eq(Some(at)),
                )),
            )?;
        }
        Ok(())
    }

    /// Aborts the procedure `id` at `at`, after its open descendants
    /// deepest first.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Refused`] for a completed or skipped procedure,
    /// and the database's refusal.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    pub fn abort<C: RunConnection>(
        &self,
        id: ProcedureKey,
        at: TimestampUTC,
        conn: &mut C,
    ) -> Result<(), RunError> {
        if !self.judge(Action::Abort, id)? {
            return Ok(());
        }
        conn.transaction(|conn| {
            for procedure in self.open_descendants(id).into_iter().chain([id]) {
                conn.execute_statement(
                    diesel::update(procedures::table.find((procedure.namespace_id, procedure.id)))
                        .set((
                            procedures::status_id.eq("aborted"),
                            procedures::ended_at.eq(Some(at)),
                        )),
                )?;
            }
            Ok(())
        })
    }

    /// Plans a new attempt of the step the aborted procedure `id` runs, for
    /// the same repeat binding, with a planned procedure for every step of
    /// its template. Returns the key of the new attempt.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Refused`] unless the procedure is aborted, and
    /// the database's refusal.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    pub fn retry<C: RunConnection>(
        &self,
        id: ProcedureKey,
        author: Author,
        conn: &mut C,
    ) -> Result<ProcedureKey, RunError> {
        self.judge(Action::Retry, id)?;
        conn.transaction(|conn| Planner::retry(&self.graph, &self.procedures[&id], author, conn))
    }

    /// Sets when the procedure `id` is planned for and who performs it.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Refused`] unless the procedure is planned or in
    /// progress, and the database's refusal, a performer other than the
    /// caller among them.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    pub fn schedule<C: RunConnection>(
        &self,
        id: ProcedureKey,
        planned_for: Option<TimestampUTC>,
        performer: Option<Uuid>,
        conn: &mut C,
    ) -> Result<(), RunError> {
        self.judge(Action::Schedule, id)?;
        conn.execute_statement(
            diesel::update(procedures::table.find((id.namespace_id, id.id))).set((
                procedures::planned_for.eq(planned_for),
                procedures::performed_by_id.eq(performer),
            )),
        )?;
        Ok(())
    }

    /// Sets the note of the procedure `id`, which every situation admits.
    ///
    /// # Errors
    ///
    /// Returns the database's refusal, clearing the reason of a skipped
    /// required step among them.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    pub fn edit_note<C: RunConnection>(
        &self,
        id: ProcedureKey,
        note: Option<&str>,
        conn: &mut C,
    ) -> Result<(), RunError> {
        self.judge(Action::EditNote, id)?;
        conn.execute_statement(
            diesel::update(procedures::table.find((id.namespace_id, id.id)))
                .set(procedures::note.eq(note.map(str::to_owned))),
        )?;
        Ok(())
    }

    /// The descendants of the procedure `id` that are planned or in
    /// progress, each after its own descendants.
    fn open_descendants(&self, id: ProcedureKey) -> Vec<ProcedureKey> {
        let mut order = Vec::new();
        self.after_descendants(id, &mut order);
        order.pop();
        order.retain(|procedure| {
            matches!(
                self.procedures[procedure].get_column_ref::<procedures::status_id>().as_str(),
                "planned" | "in_progress"
            )
        });
        order
    }

    /// Appends to `order` the descendants of the procedure `id`, each after
    /// its own descendants, then `id`.
    pub(super) fn after_descendants(&self, id: ProcedureKey, order: &mut Vec<ProcedureKey>) {
        for (child, procedure) in &self.procedures {
            if keys::parent(procedure) == Some(id) {
                self.after_descendants(*child, order);
            }
        }
        order.push(id);
    }
}
