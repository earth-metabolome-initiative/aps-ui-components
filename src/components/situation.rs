//! Shared presentation of a procedure's situation.

use aps::procedure_template_steps;
use diesel_builders::GetColumnExt;
use procedure_template_visitor::TemplateNode;

use crate::run::{Blocker, Situation};

/// Maps a run situation to its presentation.
pub(super) const fn situation_style(situation: &Situation) -> (&'static str, &'static str) {
    match situation {
        Situation::Blocked(_) => ("blocked", "border-situation-blocked"),
        Situation::Ready => ("ready", "border-situation-ready"),
        Situation::InProgress => ("in-progress", "border-situation-in-progress"),
        Situation::Completed => ("completed", "border-situation-completed"),
        Situation::Aborted => ("aborted", "border-situation-aborted"),
        Situation::Skipped => ("skipped", "border-situation-skipped"),
    }
}

/// Names the predecessors a blocked procedure waits on.
pub(super) fn situation_label(situation: &Situation, parent: Option<&TemplateNode>) -> String {
    match situation {
        Situation::Blocked(blockers) => {
            let names = blockers
                .iter()
                .map(|blocker| {
                    match blocker {
                        Blocker::Parent => "its parent".to_owned(),
                        Blocker::Predecessor(predecessor) => {
                            parent
                                .and_then(|template| {
                                    template
                                        .task_graph()
                                        .steps()
                                        .iter()
                                        .find(|node| node.step().key() == *predecessor)
                                })
                                .expect("a predecessor belongs to the parent template")
                                .step()
                                .get_column::<procedure_template_steps::name>()
                        }
                    }
                })
                .collect::<Vec<_>>()
                .join(" and ");
            format!("waiting on {names}")
        }
        situation => situation.to_string(),
    }
}
