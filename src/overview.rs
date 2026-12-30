//! Where the steps of a run and the lines between them lie in its overview.

use std::collections::BTreeMap;

use crate::components::{Editor, Progress};

/// The lane of a step among those of its procedure.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Lane {
    /// The lane on the left.
    #[default]
    Main,
    /// The lane on the right.
    Side,
}

/// The row of a step.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Row {
    /// A row of its own.
    #[default]
    Own,
    /// The row of the step before it, which lies on the other branch of a
    /// choice.
    Shared,
    /// The row of the step before it, which is done at the same time.
    Together,
}

/// A step of a run, or a procedure when other steps name it as `parent`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverviewStep<Key> {
    /// What tells it from the others.
    pub key: Key,
    /// Its name.
    pub name: String,
    /// The procedure it is a step of, listed before it.
    pub parent: Option<Key>,
    /// The steps of the same procedure it follows.
    pub after: Vec<Key>,
    /// Its lane.
    pub lane: Lane,
    /// Its row.
    pub row: Row,
    /// Whether it starts a branch of a choice still to be made.
    pub choice: bool,
    /// Whether it can be skipped.
    pub optional: bool,
    /// Its samples, for a procedure those of the steps in it.
    pub progress: Progress,
    /// Who works there, each with their name. Those in a procedure are named
    /// on its steps.
    pub people: Vec<(Editor, String)>,
}

/// A place in the overview.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// The lane.
    pub lane: Lane,
    /// How many procedures of its lane it lies in.
    pub depth: u16,
    /// How many rows lie above it, whose middle is at a half.
    pub y: f64,
}

/// A step in the overview.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed<Key> {
    /// The step.
    pub key: Key,
    /// Its place.
    pub spot: Spot,
}

/// A line of the overview. It runs down from `from`, crosses at `turn` to the
/// column of `to`, and runs down again.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    /// Its upper end.
    pub from: Spot,
    /// How many rows lie above its crossing.
    pub turn: f64,
    /// Its lower end. It lies at `turn` when the line runs into the crossing
    /// of the procedure around.
    pub to: Spot,
    /// Whether it leads into a branch of a choice still to be made.
    pub choice: bool,
}

/// What the overview draws.
#[derive(Debug, Clone, PartialEq)]
pub struct Overview<Key> {
    /// How many rows it has.
    pub rows: u16,
    /// The steps that show, in reading order.
    pub steps: Vec<Placed<Key>>,
    /// The lines between them.
    pub lines: Vec<Line>,
    /// The rows of steps done at the same time.
    pub together: Vec<u16>,
}

/// How far a line leaving a procedure runs into the line of the procedure.
const MERGE: f64 = 0.25;

/// The middle of `row`.
fn middle(row: u16) -> f64 {
    f64::from(row) + 0.5
}

/// Lays out `steps`, showing those in a procedure where `unfolded` says so.
pub fn lay_out<Key: Clone + Ord>(
    steps: &[OverviewStep<Key>],
    unfolded: impl Fn(&Key) -> bool,
) -> Overview<Key> {
    let index: BTreeMap<&Key, usize> =
        steps.iter().enumerate().map(|(index, step)| (&step.key, index)).collect();
    let parents: Vec<Option<usize>> = steps
        .iter()
        .map(|step| step.parent.as_ref().and_then(|parent| index.get(parent).copied()))
        .collect();

    let mut spots: Vec<Option<(Spot, u16)>> = vec![None; steps.len()];
    // The row below the last one that shows a step or one in it.
    let mut ends = vec![0_u16; steps.len()];
    let mut last: BTreeMap<Option<usize>, usize> = BTreeMap::new();
    let mut together = Vec::new();
    let mut rows = 0;
    for (at, step) in steps.iter().enumerate() {
        let parent = parents[at];
        let (around, depth) = match parent {
            None => (Lane::Main, 0),
            Some(parent) => {
                match spots[parent] {
                    Some((spot, _)) if unfolded(&steps[parent].key) => (spot.lane, spot.depth + 1),
                    _ => continue,
                }
            }
        };
        // A procedure on the side lane has no room for a lane beside it.
        let (lane, depth) = match (around, step.lane) {
            (Lane::Main, Lane::Side) => (Lane::Side, 0),
            (around, _) => (around, depth),
        };
        let shared = last
            .get(&parent)
            .and_then(|&before| spots[before])
            .filter(|(before, _)| step.row != Row::Own && before.lane != lane)
            .map(|(_, row)| row);
        let row = shared.unwrap_or(rows);
        if shared.is_some() && step.row == Row::Together {
            together.push(row);
        }
        rows = rows.max(row + 1);
        spots[at] = Some((Spot { lane, depth, y: middle(row) }, row));
        last.insert(parent, at);
        let mut around = Some(at);
        while let Some(inside) = around {
            ends[inside] = ends[inside].max(row + 1);
            around = parents[inside];
        }
    }

    // The steps each step follows, and whether another follows it.
    let before: Vec<Vec<usize>> = steps
        .iter()
        .enumerate()
        .map(|(at, step)| {
            step.after
                .iter()
                .filter_map(|key| index.get(key).copied())
                .filter(|&before| parents[before] == parents[at])
                .collect()
        })
        .collect();
    let mut followed = vec![false; steps.len()];
    for &at in before.iter().flatten() {
        followed[at] = true;
    }
    let mut lines = Vec::new();
    for (at, step) in steps.iter().enumerate() {
        let Some((to, _)) = spots[at] else { continue };
        for &before in &before[at] {
            if let Some((from, _)) = spots[before] {
                lines.push(Line { from, turn: to.y - 0.5, to, choice: step.choice });
            }
        }
        let Some((parent, (around, _))) =
            parents[at].and_then(|parent| Some((parent, spots[parent]?)))
        else {
            continue;
        };
        if before[at].is_empty() {
            lines.push(Line { from: around, turn: around.y + 0.5, to, choice: step.choice });
        }
        let leads = std::iter::successors(Some(parent), |&inside| parents[inside])
            .any(|inside| followed[inside]);
        if !followed[at] && leads {
            let turn = f64::from(ends[parent]);
            let y = if followed[parent] { turn + MERGE } else { turn };
            lines.push(Line { from: to, turn, to: Spot { y, ..around }, choice: false });
        }
    }
    Overview {
        rows,
        steps: steps
            .iter()
            .zip(spots)
            .filter_map(|(step, spot)| Some(Placed { key: step.key.clone(), spot: spot?.0 }))
            .collect(),
        lines,
        together,
    }
}
