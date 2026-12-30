//! What a tap on a template graph asks for, and the template open full screen
//! and the steps expanded that the taps leave.

use std::collections::BTreeSet;

use aps::aps_procedure_templates::ProcedureTemplateKey;
use procedure_template_visitor::{ProcedureTemplateGraph, StepNode, TemplateNode};

use super::{Direction, GraphRequest, StepPath};

/// What a tap on a [`super::TemplateGraphView`] asks for, naming its step by
/// the path from the template the view was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tap {
    /// Draw the step's child template in a frame in place of its card.
    Expand(StepPath),
    /// Draw the expanded step as its card again, folding every step expanded
    /// inside it too.
    Fold(StepPath),
    /// Show the step's child template full screen, the template itself at
    /// the empty path.
    Open(StepPath),
}

/// The template open full screen and the steps drawn expanded, each by its
/// path from the template a [`super::TemplateGraphView`] was given. The
/// default opens that template with every step drawn as its card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unfolding {
    /// The path to the template open full screen.
    shown: StepPath,
    /// The paths of the expanded steps.
    expanded: BTreeSet<StepPath>,
}

/// The template an [`Unfolding`] opens full screen, as found in a graph.
pub(super) struct Level<'graph> {
    /// The steps leading to the template, outermost first.
    pub(super) steps: Vec<&'graph StepNode>,
    /// The template open full screen.
    pub(super) template: &'graph TemplateNode,
    /// The expanded steps, by their paths from the template.
    pub(super) expanded: BTreeSet<StepPath>,
}

impl Unfolding {
    /// The path to the template open full screen, empty for the template the
    /// view was given.
    #[must_use]
    pub fn shown(&self) -> &StepPath {
        &self.shown
    }

    /// Applies what `tap` asks for.
    pub fn apply(&mut self, tap: Tap) {
        match tap {
            Tap::Expand(path) => {
                self.expanded.insert(path);
            }
            Tap::Fold(path) => self.expanded.retain(|expanded| !expanded.starts_with(&path)),
            Tap::Open(path) => self.shown = path,
        }
    }

    /// The request laying out the template open full screen from the template
    /// `root` of `graph`, identified by `id`, with its expanded steps drawn as
    /// frames, none when the shown path does not lead through `graph`.
    #[must_use]
    pub fn request(
        &self,
        graph: &ProcedureTemplateGraph,
        root: ProcedureTemplateKey,
        direction: Direction,
        id: String,
    ) -> Option<GraphRequest> {
        let level = self.level(graph, root)?;
        Some(GraphRequest::new(
            graph,
            level.template.template().key(),
            direction,
            id,
            &level.expanded,
        ))
    }

    /// The template open full screen from the template `root` of `graph`,
    /// none when the shown path does not lead through `graph`.
    pub(super) fn level<'graph>(
        &self,
        graph: &'graph ProcedureTemplateGraph,
        root: ProcedureTemplateKey,
    ) -> Option<Level<'graph>> {
        let root = graph.template(root);
        let steps = self.shown.resolve(graph, root)?;
        let template = steps.last().map_or(root, |step| graph.child_of(step));
        let expanded = self.expanded.iter().filter_map(|path| path.below(&self.shown)).collect();
        Some(Level { steps, template, expanded })
    }
}
