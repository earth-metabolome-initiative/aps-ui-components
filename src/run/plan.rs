//! Creating a run whole, the root and a planned procedure for every step.

use aps_procedure_templates::{procedure_template_steps, procedure_templates};
use aps_procedures::{Procedure, procedures};
use aps_resources::{ownables, resources};
use aps_traits::validation::{flatten, validated};
use diesel::{Connection, SqliteConnection};
use diesel_builders::{
    BuildableTable, GetColumnExt, Insert, SetColumnExt, TableExt, TrySetColumnExt,
};
use procedure_template_visitor::{ProcedureTemplateGraph, TemplateNode};
use rosetta_utc::TimestampUTC;
use rosetta_uuid::Uuid;

use super::RunError;

/// Where a run lives and who records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunScope {
    /// Organization holding the run.
    pub organization: Uuid,
    /// Project holding the run.
    pub project: Uuid,
    /// User recording the run, and by default performing it.
    pub author: Uuid,
}

/// Plans a run of the root template of `graph` in `scope`: the root and a
/// procedure for every step of the tree, all `planned`, in one transaction.
/// A step repeated over a slot gets its runs once the slot is bound, so
/// planning creates none of them. Returns the identifier of the root.
///
/// # Errors
///
/// Returns [`RunError::TypedTemplate`] when a template of the tree is typed,
/// and the database's refusal otherwise, a template that is not `published`
/// among them.
pub fn plan(
    graph: &ProcedureTemplateGraph,
    scope: RunScope,
    conn: &mut SqliteConnection,
) -> Result<Uuid, RunError> {
    conn.transaction(|conn| Planner { graph, scope, conn }.root(None))
}

/// Starts a run of the root template of `graph` in `scope` at `started_at`:
/// the root `in_progress`, performed by the author, and a `planned`
/// procedure for every step of the tree, in one transaction. Returns the
/// identifier of the root.
///
/// # Errors
///
/// As [`plan`].
pub fn start(
    graph: &ProcedureTemplateGraph,
    scope: RunScope,
    started_at: TimestampUTC,
    conn: &mut SqliteConnection,
) -> Result<Uuid, RunError> {
    conn.transaction(|conn| Planner { graph, scope, conn }.root(Some(started_at)))
}

/// Inserts the procedures of a new run or of a new attempt in one.
pub(super) struct Planner<'run> {
    /// The templates the run follows.
    graph: &'run ProcedureTemplateGraph,
    /// Where the run lives.
    scope: RunScope,
    /// The connection inside the run's transaction.
    conn: &'run mut SqliteConnection,
}

/// Where a new procedure sits in its run.
struct Placement<'run> {
    /// Root of the run.
    root: Uuid,
    /// Parent procedure and its template.
    parent: (Uuid, &'run TemplateNode),
    /// Step of the parent template the procedure runs.
    step: Uuid,
    /// Parent binding of the repeat slot the procedure runs for.
    repeat: Option<Uuid>,
}

impl<'run> Planner<'run> {
    /// Inserts a planned attempt of the procedure `aborted` runs, at its
    /// place and for its repeat binding, recorded by `author`, and the tree
    /// below it. An aborted root gets a planned root of its own, which heads
    /// a new run.
    pub(super) fn retry(
        graph: &'run ProcedureTemplateGraph,
        aborted: &Procedure,
        author: Uuid,
        conn: &'run mut SqliteConnection,
    ) -> Result<Uuid, RunError> {
        let scope = RunScope {
            organization: aborted.get_column::<procedures::organization_id>(),
            project: aborted.get_column::<procedures::project_id>(),
            author,
        };
        let mut planner = Self { graph, scope, conn };
        let template = graph.template(aborted.get_column::<procedures::procedure_template_id>());
        let (Some(parent), Some(parent_template), Some(step)) = (
            aborted.get_column::<procedures::parent_procedure_id>(),
            aborted.get_column::<procedures::parent_template_id>(),
            aborted.get_column::<procedures::step_id>(),
        ) else {
            return planner.root(None);
        };
        let root = aborted.get_column::<procedures::root_procedure_id>();
        let placement = Placement {
            root,
            parent: (parent, graph.template(parent_template)),
            step,
            repeat: aborted.get_column::<procedures::repeat_procedure_asset_id>(),
        };
        let attempt = planner.insert(template, Some(&placement), None)?;
        planner.steps(root, attempt, template)?;
        Ok(attempt)
    }

    /// Inserts, for every step of the template of `procedure` that repeats
    /// over `slot`, a planned run for its new binding `binding` recorded by
    /// `author`, and the tree below each.
    pub(super) fn repeat(
        graph: &'run ProcedureTemplateGraph,
        procedure: &Procedure,
        slot: Uuid,
        binding: Uuid,
        author: Uuid,
        conn: &'run mut SqliteConnection,
    ) -> Result<(), RunError> {
        let scope = RunScope {
            organization: procedure.get_column::<procedures::organization_id>(),
            project: procedure.get_column::<procedures::project_id>(),
            author,
        };
        let mut planner = Self { graph, scope, conn };
        let parent = procedure.get_column::<procedures::id>();
        let root = procedure.get_column::<procedures::root_procedure_id>();
        let template = graph.template(procedure.get_column::<procedures::procedure_template_id>());
        for step in template.task_graph().steps() {
            if step.step().get_column::<procedure_template_steps::repeat_slot_id>() != Some(slot) {
                continue;
            }
            let child = graph.child_of(step);
            let placement = Placement {
                root,
                parent: (parent, template),
                step: step.step().get_column::<procedure_template_steps::id>(),
                repeat: Some(binding),
            };
            let run = planner.insert(child, Some(&placement), None)?;
            planner.steps(root, run, child)?;
        }
        Ok(())
    }

    /// Inserts the root, `in_progress` from `started_at` when given, and the
    /// tree below it.
    fn root(mut self, started_at: Option<TimestampUTC>) -> Result<Uuid, RunError> {
        let template = self.graph.root();
        let root = self.insert(template, None, started_at)?;
        self.steps(root, root, template)?;
        Ok(root)
    }

    /// Inserts a planned procedure for every step of `template`, which the
    /// procedure `parent` runs, and the tree below each.
    fn steps(
        &mut self,
        root: Uuid,
        parent: Uuid,
        template: &'run TemplateNode,
    ) -> Result<(), RunError> {
        for step in template.task_graph().steps() {
            if step.step().get_column::<procedure_template_steps::repeat_slot_id>().is_some() {
                continue;
            }
            let child = self.graph.child_of(step);
            let placement = Placement {
                root,
                parent: (parent, template),
                step: step.step().get_column::<procedure_template_steps::id>(),
                repeat: None,
            };
            let procedure = self.insert(child, Some(&placement), None)?;
            self.steps(root, procedure, child)?;
        }
        Ok(())
    }

    /// Inserts a procedure of `template` at `placement`, the root when none,
    /// `in_progress` from `started_at` when given and `planned` otherwise.
    fn insert(
        &mut self,
        template: &TemplateNode,
        placement: Option<&Placement<'_>>,
        started_at: Option<TimestampUTC>,
    ) -> Result<Uuid, RunError> {
        let table = template.template().get_column::<procedure_templates::table_name_id>();
        if table != <procedure_templates::table as TableExt>::TABLE_NAME {
            return Err(RunError::TypedTemplate {
                template: template.template().get_column::<procedure_templates::name>(),
                table,
            });
        }
        let id = Uuid::new_v4();
        let scope = self.scope;
        let (status, performer) = match started_at {
            Some(_) => ("in_progress", Some(scope.author)),
            None => ("planned", None),
        };
        let builder = validated(procedures::table::try_builder())?
            .set_column::<resources::id>(id)
            .set_column::<resources::organization_id>(scope.organization)
            .set_column::<procedures::organization_id>(scope.organization)
            .set_column::<procedures::project_id>(scope.project)
            .set_column::<ownables::organization_id>(scope.organization)
            .set_column::<ownables::project_id>(scope.project)
            .set_column::<ownables::created_by_id>(scope.author)
            .set_column::<procedures::table_name_id>(
                <procedures::table as TableExt>::TABLE_NAME.to_owned(),
            )
            .set_column::<procedures::procedure_template_id>(
                template.template().get_column::<procedure_templates::id>(),
            )
            .set_column::<procedures::status_id>(status.to_owned())
            .set_column::<procedures::parent_procedure_id>(
                placement.map(|placement| placement.parent.0),
            )
            .set_column::<procedures::parent_template_id>(placement.map(|placement| {
                placement.parent.1.template().get_column::<procedure_templates::id>()
            }))
            .set_column::<procedures::step_id>(placement.map(|placement| placement.step))
            .set_column::<procedures::root_procedure_id>(
                placement.map_or(id, |placement| placement.root),
            )
            .set_column::<procedures::repeat_procedure_asset_id>(
                placement.and_then(|placement| placement.repeat),
            )
            .set_column::<procedures::performed_by_id>(performer);
        let builder = validated(builder.try_set_column::<procedures::started_at>(started_at))?;
        flatten(builder.insert(self.conn))?;
        Ok(id)
    }
}
