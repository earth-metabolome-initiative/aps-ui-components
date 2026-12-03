//! Creating a run whole, the root and a planned procedure for every step.

use aps::{
    Procedure, ProcedureColumns,
    aps_assets::ProcedureAssetKey,
    aps_organizations::OrganizationKey,
    aps_procedures::ProcedureKey,
    aps_resources::{ProcedureTemplateSlotKey, ProcedureTemplateStepKey, ResourceKey},
    procedure_templates, procedures, resources, table_names,
};
use aps_traits::validation::{flatten, validated};
use diesel::{ExpressionMethods, QueryDsl};
use diesel_builders::prelude::*;
use procedure_template_visitor::{ProcedureTemplateGraph, TemplateNode};
use rosetta_utc::TimestampUTC;
use rosetta_uuid::Uuid;

use super::{RunConnection, RunError, keys};

/// Who writes a run's rows: the user recording them, and the namespace the
/// rows the user creates live in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Author {
    /// User recording the rows, and by default performing what they start.
    pub user: Uuid,
    /// Namespace of the rows the user creates.
    pub namespace: Uuid,
}

impl Author {
    /// A key of a new row in the author's namespace.
    pub(super) fn new_key(self) -> (Uuid, Uuid) {
        (self.namespace, Uuid::new_v4())
    }
}

/// Where a run lives and who records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunScope {
    /// Organization holding the run.
    pub organization: OrganizationKey,
    /// Project holding the run.
    pub project: ResourceKey,
    /// Who records the run.
    pub author: Author,
}

/// Plans a run of the root template of `graph` in `scope`: the root and a
/// procedure for every step of the tree, all `planned`, in one transaction.
/// A step repeated over a slot gets its runs once the slot is bound, so
/// planning creates none of them. Returns the key of the root.
///
/// # Errors
///
/// Returns the database's refusal, a template that is not `published` among
/// them, and [`RunError::Typed`] when the procedure table the schema pairs
/// with a template's table has no typed rows.
pub fn plan<C: RunConnection>(
    graph: &ProcedureTemplateGraph,
    scope: RunScope,
    conn: &mut C,
) -> Result<ProcedureKey, RunError> {
    conn.transaction(|conn| Planner { graph, scope, conn }.root(None))
}

/// Starts a run of the root template of `graph` in `scope` at `started_at`:
/// the root `in_progress`, performed by the author, and a `planned`
/// procedure for every step of the tree, in one transaction. Returns the
/// key of the root.
///
/// # Errors
///
/// As [`plan`].
pub fn start<C: RunConnection>(
    graph: &ProcedureTemplateGraph,
    scope: RunScope,
    started_at: TimestampUTC,
    conn: &mut C,
) -> Result<ProcedureKey, RunError> {
    conn.transaction(|conn| Planner { graph, scope, conn }.root(Some(started_at)))
}

/// Inserts the procedures of a new run or of a new attempt in one.
pub(super) struct Planner<'run, C> {
    /// The templates the run follows.
    graph: &'run ProcedureTemplateGraph,
    /// Where the run lives.
    scope: RunScope,
    /// The connection inside the run's transaction.
    conn: &'run mut C,
}

/// Where a new procedure sits in its run.
struct Placement<'run> {
    /// Root of the run.
    root: ProcedureKey,
    /// Parent procedure and its template.
    parent: (ProcedureKey, &'run TemplateNode),
    /// Step of the parent template the procedure runs.
    step: ProcedureTemplateStepKey,
    /// Parent binding of the repeat slot the procedure runs for.
    repeat: Option<ProcedureAssetKey>,
}

impl<'run, C: RunConnection> Planner<'run, C> {
    /// Inserts a planned attempt of the procedure `aborted` runs, at its
    /// place and for its repeat binding, recorded by `author`, and the tree
    /// below it. An aborted root gets a planned root of its own, which heads
    /// a new run.
    pub(super) fn retry(
        graph: &'run ProcedureTemplateGraph,
        aborted: &Procedure,
        author: Author,
        conn: &'run mut C,
    ) -> Result<ProcedureKey, RunError> {
        let scope = RunScope {
            organization: keys::organization(aborted),
            project: keys::project(aborted),
            author,
        };
        let mut planner = Self { graph, scope, conn };
        let template = graph.template(aborted.procedure_template_key());
        let (Some(parent), Some(step)) = (keys::parent(aborted), keys::step(aborted)) else {
            return planner.root(None);
        };
        let parent_template = graph.template(
            keys::parent_template(aborted).expect("a step's procedure names its parent template"),
        );
        let root = keys::root(aborted);
        let placement = Placement {
            root,
            parent: (parent, parent_template),
            step,
            repeat: keys::repeat(aborted),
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
        slot: ProcedureTemplateSlotKey,
        binding: ProcedureAssetKey,
        author: Author,
        conn: &'run mut C,
    ) -> Result<(), RunError> {
        let scope = RunScope {
            organization: keys::organization(procedure),
            project: keys::project(procedure),
            author,
        };
        let mut planner = Self { graph, scope, conn };
        let parent = procedure.key();
        let root = keys::root(procedure);
        let template = graph.template(procedure.procedure_template_key());
        for step in template.task_graph().steps() {
            if step.repeat_slot() != Some(slot) {
                continue;
            }
            let child = graph.child_of(step);
            let placement = Placement {
                root,
                parent: (parent, template),
                step: step.step().key(),
                repeat: Some(binding),
            };
            let run = planner.insert(child, Some(&placement), None)?;
            planner.steps(root, run, child)?;
        }
        Ok(())
    }

    /// Inserts the root, `in_progress` from `started_at` when given, and the
    /// tree below it.
    fn root(mut self, started_at: Option<TimestampUTC>) -> Result<ProcedureKey, RunError> {
        let template = self.graph.root();
        let (namespace_id, id) = self.scope.author.new_key();
        let root = ProcedureKey { namespace_id, id };
        self.insert_as(root, template, None, started_at)?;
        self.steps(root, root, template)?;
        Ok(root)
    }

    /// Inserts a planned procedure for every step of `template`, which the
    /// procedure `parent` runs, and the tree below each.
    fn steps(
        &mut self,
        root: ProcedureKey,
        parent: ProcedureKey,
        template: &'run TemplateNode,
    ) -> Result<(), RunError> {
        for step in template.task_graph().steps() {
            if step.repeat_slot().is_some() {
                continue;
            }
            let child = self.graph.child_of(step);
            let placement = Placement {
                root,
                parent: (parent, template),
                step: step.step().key(),
                repeat: None,
            };
            let procedure = self.insert(child, Some(&placement), None)?;
            self.steps(root, procedure, child)?;
        }
        Ok(())
    }

    /// Inserts a procedure of `template` at `placement` under a new key in
    /// the author's namespace.
    fn insert(
        &mut self,
        template: &TemplateNode,
        placement: Option<&Placement<'_>>,
        started_at: Option<TimestampUTC>,
    ) -> Result<ProcedureKey, RunError> {
        let (namespace_id, id) = self.scope.author.new_key();
        let key = ProcedureKey { namespace_id, id };
        self.insert_as(key, template, placement, started_at)?;
        Ok(key)
    }

    /// Inserts the procedure `key` of `template` at `placement`, the root
    /// when none, `in_progress` from `started_at` when given and `planned`
    /// otherwise, into the procedure table the schema pairs with the
    /// template's table.
    fn insert_as(
        &mut self,
        key: ProcedureKey,
        template: &TemplateNode,
        placement: Option<&Placement<'_>>,
        started_at: Option<TimestampUTC>,
    ) -> Result<(), RunError> {
        let scope = self.scope;
        let (status, performer) = match started_at {
            Some(_) => ("in_progress", Some(scope.author.user)),
            None => ("planned", None),
        };
        let template_key = template.template().key();
        let table: Option<String> = self.conn.first_row(
            table_names::table
                .filter(
                    table_names::id.eq_any(
                        procedure_templates::table
                            .find((template_key.namespace_id, template_key.id))
                            .select(procedure_templates::table_name_id),
                    ),
                )
                .select(table_names::instance_table_name_id)
                .limit(1),
        )?;
        let table = table
            .expect("the schema pairs every procedure template table with its procedure table");
        let columns = ProcedureColumns {
            key,
            organization: scope.organization,
            project: scope.project,
            created_by_id: scope.author.user,
            procedure_template: template_key,
            status_id: status.to_owned(),
            parent_procedure: placement.map(|placement| placement.parent.0),
            parent_template: placement.map(|placement| placement.parent.1.template().key()),
            step: placement.map(|placement| placement.step),
            root_procedure: placement.map_or(key, |placement| placement.root),
            repeat_procedure_asset: placement.and_then(|placement| placement.repeat),
            planned_for: None,
            started_at,
            ended_at: None,
            performed_by_id: performer,
            note: None,
        };
        if table == <procedures::table as TableExt>::TABLE_NAME {
            insert_plain(&columns, self.conn)?;
        } else {
            self.conn.insert_typed_procedure(&table, &columns)?;
        }
        Ok(())
    }
}

/// Inserts the `procedures` row `columns` of a template of no typed table.
fn insert_plain<C: RunConnection>(
    columns: &ProcedureColumns,
    conn: &mut C,
) -> Result<(), RunError> {
    let builder = validated(procedures::table::try_builder())?
        .set_column::<resources::namespace_id>(columns.key.namespace_id)
        .set_column::<resources::id>(columns.key.id)
        .set_column::<resources::organization_namespace_id>(columns.organization.namespace_id)
        .set_column::<resources::organization_id>(columns.organization.id)
        .set_column::<resources::parent_namespace_id>(Some(columns.project.namespace_id))
        .set_column::<resources::parent_id>(Some(columns.project.id))
        .set_column::<resources::created_by_id>(Some(columns.created_by_id))
        .set_column::<procedures::organization_namespace_id>(columns.organization.namespace_id)
        .set_column::<procedures::organization_id>(columns.organization.id)
        .set_column::<procedures::project_namespace_id>(columns.project.namespace_id)
        .set_column::<procedures::project_id>(columns.project.id)
        .set_column::<procedures::table_name_id>(
            <procedures::table as TableExt>::TABLE_NAME.to_owned(),
        )
        .set_column::<procedures::procedure_template_namespace_id>(
            columns.procedure_template.namespace_id,
        )
        .set_column::<procedures::procedure_template_id>(columns.procedure_template.id)
        .set_column::<procedures::status_id>(columns.status_id.clone())
        .set_column::<procedures::parent_procedure_namespace_id>(
            columns.parent_procedure.map(|key| key.namespace_id),
        )
        .set_column::<procedures::parent_procedure_id>(columns.parent_procedure.map(|key| key.id))
        .set_column::<procedures::parent_template_namespace_id>(
            columns.parent_template.map(|key| key.namespace_id),
        )
        .set_column::<procedures::parent_template_id>(columns.parent_template.map(|key| key.id))
        .set_column::<procedures::step_namespace_id>(columns.step.map(|key| key.namespace_id))
        .set_column::<procedures::step_id>(columns.step.map(|key| key.id))
        .set_column::<procedures::root_procedure_namespace_id>(columns.root_procedure.namespace_id)
        .set_column::<procedures::root_procedure_id>(columns.root_procedure.id)
        .set_column::<procedures::repeat_procedure_asset_namespace_id>(
            columns.repeat_procedure_asset.map(|key| key.namespace_id),
        )
        .set_column::<procedures::repeat_procedure_asset_id>(
            columns.repeat_procedure_asset.map(|key| key.id),
        )
        .set_column::<procedures::performed_by_id>(columns.performed_by_id);
    let builder = validated(builder.try_set_column::<procedures::started_at>(columns.started_at))?;
    flatten(conn.insert_rows(builder))?;
    Ok(())
}
