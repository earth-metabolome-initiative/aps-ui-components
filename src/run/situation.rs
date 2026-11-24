//! The situation of each procedure of a run, derived from its rows.

use std::{collections::BTreeMap, sync::Arc};

use aps_asset_model_ancestors::{ProcedureAsset, procedure_assets};
use aps_procedure_templates::procedure_template_steps;
use aps_procedures::{Procedure, ProcedureParameterValue, procedure_parameter_values, procedures};
use diesel::{ExpressionMethods, QueryDsl, RunQueryDsl, SelectableHelper, SqliteConnection};
use diesel_builders::{GetColumnExt, LoadMany};
use procedure_template_visitor::{ProcedureTemplateGraph, StepNode, TemplateNode};
use rosetta_utc::TimestampUTC;
use rosetta_uuid::Uuid;

use super::parameters::load_values;

/// Where a procedure of a run stands, which decides the actions it offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Situation {
    /// `planned`, waiting on what each blocker names.
    Blocked(Vec<Blocker>),
    /// `planned` with nothing to wait on.
    Ready,
    /// `in_progress`.
    InProgress,
    /// `completed`.
    Completed,
    /// `aborted`.
    Aborted,
    /// `skipped`.
    Skipped,
}

/// What a planned procedure waits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Blocker {
    /// Its parent procedure is not `in_progress`.
    Parent,
    /// The step with this identifier, which precedes its own step, has a run
    /// that is neither `completed` nor `skipped`.
    Predecessor(Uuid),
}

impl core::fmt::Display for Situation {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Blocked(blockers) => {
                formatter.write_str("blocked")?;
                for (index, blocker) in blockers.iter().enumerate() {
                    formatter.write_str(if index == 0 { " by " } else { " and " })?;
                    match blocker {
                        Blocker::Parent => formatter.write_str("its parent")?,
                        Blocker::Predecessor(step) => write!(formatter, "step {step}")?,
                    }
                }
                Ok(())
            }
            Self::Ready => formatter.write_str("ready"),
            Self::InProgress => formatter.write_str("in progress"),
            Self::Completed => formatter.write_str("completed"),
            Self::Aborted => formatter.write_str("aborted"),
            Self::Skipped => formatter.write_str("skipped"),
        }
    }
}

/// The procedures of one run, the tree its root heads, and their asset
/// bindings, over the templates they follow.
#[derive(Debug, Clone)]
pub struct Run {
    /// The templates the run follows.
    pub(super) graph: Arc<ProcedureTemplateGraph>,
    /// The procedures of the run, by identifier.
    pub(super) procedures: BTreeMap<Uuid, Procedure>,
    /// The asset bindings of the procedures, by identifier.
    pub(super) bindings: BTreeMap<Uuid, ProcedureAsset>,
    /// The parameter values of the procedures, by procedure and parameter.
    pub(super) values: BTreeMap<(Uuid, Uuid), ProcedureParameterValue>,
}

impl Run {
    /// The run made of `procedures`, all sharing one `root_procedure_id`,
    /// their `bindings` and their parameter `values`, over the templates of
    /// `graph`.
    #[must_use]
    pub fn new(
        graph: Arc<ProcedureTemplateGraph>,
        procedures: Vec<Procedure>,
        bindings: Vec<ProcedureAsset>,
        values: Vec<ProcedureParameterValue>,
    ) -> Self {
        let procedures = procedures
            .into_iter()
            .map(|procedure| (procedure.get_column::<procedures::id>(), procedure))
            .collect();
        let bindings = bindings
            .into_iter()
            .map(|binding| (binding.get_column::<procedure_assets::id>(), binding))
            .collect();
        let values = values
            .into_iter()
            .map(|value| {
                (
                    (
                        value.get_column::<procedure_parameter_values::procedure_id>(),
                        value.get_column::<procedure_parameter_values::parameter_id>(),
                    ),
                    value,
                )
            })
            .collect();
        Self { graph, procedures, bindings, values }
    }

    /// Loads the run `root` heads through `conn`.
    ///
    /// # Errors
    ///
    /// Returns the error of the connection.
    pub fn load(
        graph: Arc<ProcedureTemplateGraph>,
        root: Uuid,
        conn: &mut SqliteConnection,
    ) -> diesel::QueryResult<Self> {
        let procedures = <(procedures::root_procedure_id,)>::load_many((root,), conn)?;
        let bindings = procedure_assets::table
            .filter(
                procedure_assets::procedure_id
                    .eq_any(procedures.iter().map(GetColumnExt::get_column::<procedures::id>)),
            )
            .select(ProcedureAsset::as_select())
            .load(conn)?;
        let values =
            load_values(procedures.iter().map(GetColumnExt::get_column::<procedures::id>), conn)?;
        Ok(Self::new(graph, procedures, bindings, values))
    }

    /// The procedures of the run, by identifier.
    #[must_use]
    pub const fn procedures(&self) -> &BTreeMap<Uuid, Procedure> {
        &self.procedures
    }

    /// The asset bindings of the procedures of the run, by identifier.
    #[must_use]
    pub const fn bindings(&self) -> &BTreeMap<Uuid, ProcedureAsset> {
        &self.bindings
    }

    /// The situation of the procedure `id` of the run.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    #[must_use]
    pub fn situation(&self, id: Uuid) -> Situation {
        let procedure = &self.procedures[&id];
        match procedure.get_column_ref::<procedures::status_id>().as_str() {
            "in_progress" => Situation::InProgress,
            "completed" => Situation::Completed,
            "aborted" => Situation::Aborted,
            "skipped" => Situation::Skipped,
            _ => {
                let blockers = self.blockers(procedure);
                if blockers.is_empty() { Situation::Ready } else { Situation::Blocked(blockers) }
            }
        }
    }

    /// The parent procedure of `procedure`, the template that parent runs
    /// and the step of it `procedure` runs, none for the root.
    pub(super) fn step_of(
        &self,
        procedure: &Procedure,
    ) -> Option<(Uuid, &TemplateNode, &StepNode)> {
        let parent = procedure.get_column::<procedures::parent_procedure_id>()?;
        let step = procedure.get_column::<procedures::step_id>()?;
        let template = self
            .graph
            .template(self.procedures[&parent].get_column::<procedures::procedure_template_id>());
        let node = template
            .task_graph()
            .steps()
            .iter()
            .find(|node| node.step().get_column::<procedure_template_steps::id>() == step)
            .expect("a procedure's step belongs to its parent's template");
        Some((parent, template, node))
    }

    /// What the planned `procedure` waits on.
    fn blockers(&self, procedure: &Procedure) -> Vec<Blocker> {
        let Some((parent, template, step)) = self.step_of(procedure) else {
            return Vec::new();
        };
        let mut blockers = Vec::new();
        if self.procedures[&parent].get_column_ref::<procedures::status_id>() != "in_progress" {
            blockers.push(Blocker::Parent);
        }
        blockers.extend(
            template
                .task_graph()
                .predecessors(step)
                .filter(|predecessor| self.holds_back(parent, predecessor))
                .map(|predecessor| {
                    Blocker::Predecessor(
                        predecessor.step().get_column::<procedure_template_steps::id>(),
                    )
                }),
        );
        blockers
    }

    /// Whether the runs of `step` under `parent` hold its successors back.
    /// A step is closed when the latest attempt of each of its runs is
    /// `completed` or `skipped`, and an optional step with no run in
    /// progress never holds back.
    fn holds_back(&self, parent: Uuid, step: &StepNode) -> bool {
        let attempts =
            self.latest_attempts(parent, step.step().get_column::<procedure_template_steps::id>());
        if step.step().get_column::<procedure_template_steps::optional>() {
            return attempts
                .iter()
                .any(|attempt| attempt.get_column_ref::<procedures::status_id>() == "in_progress");
        }
        attempts.iter().any(|attempt| {
            !matches!(
                attempt.get_column_ref::<procedures::status_id>().as_str(),
                "completed" | "skipped"
            )
        })
    }

    /// The latest attempt of each run of `step` under `parent`, one per
    /// repeat binding for a repeated step. An attempt that is not `aborted`
    /// is the latest, since the schema admits one per run, and otherwise the
    /// aborted attempt that ended last.
    fn latest_attempts(&self, parent: Uuid, step: Uuid) -> Vec<&Procedure> {
        let mut latest: BTreeMap<Option<Uuid>, &Procedure> = BTreeMap::new();
        for attempt in self.procedures.values().filter(|procedure| {
            procedure.get_column::<procedures::parent_procedure_id>() == Some(parent)
                && procedure.get_column::<procedures::step_id>() == Some(step)
        }) {
            let run = attempt.get_column::<procedures::repeat_procedure_asset_id>();
            latest
                .entry(run)
                .and_modify(|current| {
                    if rank(attempt) > rank(current) {
                        *current = attempt;
                    }
                })
                .or_insert(attempt);
        }
        latest.into_values().collect()
    }
}

/// The order in which attempts of one run supersede each other: any attempt
/// that is not `aborted` above every aborted one, and aborted ones by when
/// they ended.
fn rank(attempt: &Procedure) -> (bool, Option<TimestampUTC>) {
    (
        attempt.get_column_ref::<procedures::status_id>() != "aborted",
        attempt.get_column::<procedures::ended_at>(),
    )
}
