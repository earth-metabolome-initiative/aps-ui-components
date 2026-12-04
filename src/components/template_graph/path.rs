//! Paths of steps from a drawn template down to the steps nested inside it.

use std::fmt;

use aps::aps_resources::ProcedureTemplateStepKey;
use procedure_template_visitor::{ProcedureTemplateGraph, StepNode, TemplateNode};

/// The steps leading from a drawn template down to one of the steps nested
/// inside it, each a step of the template the step before it runs. The empty
/// path stands for the drawn template itself. Two steps running the same
/// child template lead to its steps along different paths.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StepPath(Vec<ProcedureTemplateStepKey>);

impl StepPath {
    /// The path one `step` further down.
    #[must_use]
    pub fn child(&self, step: ProcedureTemplateStepKey) -> Self {
        let mut steps = Vec::with_capacity(self.0.len() + 1);
        steps.extend_from_slice(&self.0);
        steps.push(step);
        Self(steps)
    }

    /// The steps of the path, outermost first.
    #[must_use]
    pub fn steps(&self) -> &[ProcedureTemplateStepKey] {
        &self.0
    }

    /// Whether the path leads nowhere, standing for the drawn template.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether the path runs through `ancestor` or is `ancestor`.
    #[must_use]
    pub fn starts_with(&self, ancestor: &Self) -> bool {
        self.0.starts_with(&ancestor.0)
    }

    /// The rest of the path below `ancestor`, none when it does not run
    /// through `ancestor`.
    #[must_use]
    pub fn below(&self, ancestor: &Self) -> Option<Self> {
        self.0.strip_prefix(ancestor.0.as_slice()).map(|rest| Self(rest.to_vec()))
    }

    /// The path `rest` continuing below `self`.
    #[must_use]
    pub fn join(&self, rest: &Self) -> Self {
        Self([self.0.as_slice(), rest.0.as_slice()].concat())
    }

    /// The steps of `graph` the path runs through from `template`, outermost
    /// first, none when a step of the path is not a step of the template the
    /// step before it runs.
    #[must_use]
    pub fn resolve<'graph>(
        &self,
        graph: &'graph ProcedureTemplateGraph,
        template: &'graph TemplateNode,
    ) -> Option<Vec<&'graph StepNode>> {
        let mut holder = template;
        let mut steps = Vec::with_capacity(self.0.len());
        for key in &self.0 {
            let step = holder.task_graph().steps().iter().find(|step| step.step().key() == *key)?;
            holder = graph.child_of(step);
            steps.push(step);
        }
        Some(steps)
    }
}

impl From<&StepNode> for StepPath {
    /// The path to `step`, a step of the drawn template.
    fn from(step: &StepNode) -> Self {
        Self(vec![step.step().key()])
    }
}

impl fmt::Display for StepPath {
    /// The identifiers of the path's steps joined by `/`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, step) in self.0.iter().enumerate() {
            if index > 0 {
                formatter.write_str("/")?;
            }
            write!(formatter, "{}", step.id)?;
        }
        Ok(())
    }
}
