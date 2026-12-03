//! The situation of each procedure of a run, derived from its rows.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use aps::{
    Procedure, ProcedureAsset, ProcedureParameterValue, aps_assets::ProcedureAssetKey,
    aps_procedure_template_parameters::ProcedureTemplateParameterKey, aps_procedures::ProcedureKey,
    aps_resources::ProcedureTemplateStepKey, procedure_assets, procedure_template_steps,
    procedures,
};
use diesel::{BoolExpressionMethods, ExpressionMethods, QueryDsl};
use diesel_builders::GetColumnExt;
use procedure_template_visitor::{ProcedureTemplateGraph, StepNode, TemplateNode};
use rosetta_utc::TimestampUTC;

use super::{RunConnection, keys, parameters::load_values};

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
    /// The step with this key, which precedes its own step, has a run that
    /// is neither `completed` nor `skipped`.
    Predecessor(ProcedureTemplateStepKey),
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
                        Blocker::Predecessor(step) => write!(formatter, "step {}", step.id)?,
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
    /// The procedures of the run, by key.
    pub(super) procedures: BTreeMap<ProcedureKey, Procedure>,
    /// The asset bindings of the procedures, by key.
    pub(super) bindings: BTreeMap<ProcedureAssetKey, ProcedureAsset>,
    /// The parameter values of the procedures, by procedure and parameter.
    pub(super) values:
        BTreeMap<(ProcedureKey, ProcedureTemplateParameterKey), ProcedureParameterValue>,
}

impl Run {
    /// The run made of `procedures`, all sharing one root, their `bindings`
    /// and their parameter `values`, over the templates of `graph`.
    #[must_use]
    pub fn new(
        graph: Arc<ProcedureTemplateGraph>,
        procedures: Vec<Procedure>,
        bindings: Vec<ProcedureAsset>,
        values: Vec<ProcedureParameterValue>,
    ) -> Self {
        let procedures =
            procedures.into_iter().map(|procedure| (procedure.key(), procedure)).collect();
        let bindings = bindings.into_iter().map(|binding| (binding.key(), binding)).collect();
        let values = values
            .into_iter()
            .map(|value| {
                let key = value.key();
                (
                    (
                        ProcedureKey {
                            namespace_id: key.procedure_namespace_id,
                            id: key.procedure_id,
                        },
                        ProcedureTemplateParameterKey {
                            namespace_id: key.parameter_namespace_id,
                            id: key.parameter_id,
                        },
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
    pub fn load<C: RunConnection>(
        graph: Arc<ProcedureTemplateGraph>,
        root: ProcedureKey,
        conn: &mut C,
    ) -> diesel::QueryResult<Self> {
        let procedures: Vec<Procedure> = conn.load_rows(
            procedures::table.filter(
                procedures::root_procedure_namespace_id
                    .eq(root.namespace_id)
                    .and(procedures::root_procedure_id.eq(root.id)),
            ),
        )?;
        let loaded: BTreeSet<ProcedureKey> = procedures.iter().map(Procedure::key).collect();
        let mut bindings: Vec<ProcedureAsset> = conn.load_rows(
            procedure_assets::table.filter(
                procedure_assets::procedure_id
                    .eq_any(loaded.iter().map(|key| key.id).collect::<Vec<_>>()),
            ),
        )?;
        bindings.retain(|binding| loaded.contains(&keys::bound_procedure(binding)));
        let values = load_values(&loaded, conn)?;
        Ok(Self::new(graph, procedures, bindings, values))
    }

    /// The procedures of the run, by key.
    #[must_use]
    pub const fn procedures(&self) -> &BTreeMap<ProcedureKey, Procedure> {
        &self.procedures
    }

    /// The asset bindings of the procedures of the run, by key.
    #[must_use]
    pub const fn bindings(&self) -> &BTreeMap<ProcedureAssetKey, ProcedureAsset> {
        &self.bindings
    }

    /// The situation of the procedure `id` of the run.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    #[must_use]
    pub fn situation(&self, id: ProcedureKey) -> Situation {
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
    ) -> Option<(ProcedureKey, &TemplateNode, &StepNode)> {
        let parent = keys::parent(procedure)?;
        let step = keys::step(procedure)?;
        let template = self.graph.template(self.procedures[&parent].procedure_template_key());
        let node = template
            .task_graph()
            .steps()
            .iter()
            .find(|node| node.step().key() == step)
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
                .map(|predecessor| Blocker::Predecessor(predecessor.step().key())),
        );
        blockers
    }

    /// Whether the runs of `step` under `parent` hold its successors back.
    /// A step is closed when the latest attempt of each of its runs is
    /// `completed` or `skipped`, and an optional step with no run in
    /// progress never holds back.
    fn holds_back(&self, parent: ProcedureKey, step: &StepNode) -> bool {
        let runs = self.runs(parent, step.step().key());
        let mut statuses = runs.iter().map(|run| {
            self.procedures[&run.procedure].get_column_ref::<procedures::status_id>().as_str()
        });
        if step.step().get_column::<procedure_template_steps::optional>() {
            return statuses.any(|status| status == "in_progress");
        }
        statuses.any(|status| !matches!(status, "completed" | "skipped"))
    }

    /// The runs of `step` under the procedure `parent`, one per repeat
    /// binding for a repeated step, each by its latest attempt. An attempt
    /// that is not `aborted` is the latest, since the schema admits one per
    /// run, and otherwise the aborted attempt that ended last.
    #[must_use]
    pub fn runs(&self, parent: ProcedureKey, step: ProcedureTemplateStepKey) -> Vec<StepRun> {
        let mut latest: BTreeMap<Option<ProcedureAssetKey>, (&Procedure, usize)> = BTreeMap::new();
        for attempt in self.procedures.values().filter(|procedure| {
            keys::parent(procedure) == Some(parent) && keys::step(procedure) == Some(step)
        }) {
            let aborted = usize::from(is_aborted(attempt));
            latest
                .entry(keys::repeat(attempt))
                .and_modify(|(current, count)| {
                    *count += aborted;
                    if rank(attempt) > rank(current) {
                        *current = attempt;
                    }
                })
                .or_insert((attempt, aborted));
        }
        latest
            .into_iter()
            .map(|(repeat, (attempt, aborted))| {
                StepRun {
                    procedure: attempt.key(),
                    repeat,
                    aborted: aborted - usize::from(is_aborted(attempt)),
                }
            })
            .collect()
    }
}

/// One run of a step, by its latest attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepRun {
    /// The latest attempt.
    pub procedure: ProcedureKey,
    /// The binding of the parent's repeat slot the run repeats over, none
    /// for a step that does not repeat.
    pub repeat: Option<ProcedureAssetKey>,
    /// How many attempts were aborted before the latest.
    pub aborted: usize,
}

/// Whether `attempt` is `aborted`.
fn is_aborted(attempt: &Procedure) -> bool {
    attempt.get_column_ref::<procedures::status_id>() == "aborted"
}

/// The order in which attempts of one run supersede each other: any attempt
/// that is not `aborted` above every aborted one, and aborted ones by when
/// they ended.
fn rank(attempt: &Procedure) -> (bool, Option<TimestampUTC>) {
    (!is_aborted(attempt), attempt.get_column::<procedures::ended_at>())
}
