//! Where the tabs of a run lie in lanes, and which phase lies beside another.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    overview::{Lane, OverviewStep, Row},
    swipe::{Neighbours, Way},
};

/// A tab, a step or a folded procedure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab<Key> {
    /// The step.
    pub key: Key,
    /// Its lane.
    pub lane: Lane,
    /// How many columns lie on its left.
    pub column: u16,
}

/// A line between two tabs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link<Key> {
    /// The tab on its left.
    pub from: Key,
    /// The tab on its right.
    pub to: Key,
    /// Whether it leads into a branch of a choice still to be made.
    pub choice: bool,
}

/// The outline around the steps of an unfolded procedure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outline {
    /// Its first column.
    pub first: u16,
    /// Its last column.
    pub last: u16,
    /// Its upper lane.
    pub top: Lane,
    /// Its lower lane.
    pub bottom: Lane,
    /// How many outlines lie around it.
    pub depth: u16,
}

/// What the tabs draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lanes<Key> {
    /// How many columns there are.
    pub columns: u16,
    /// The tabs, in reading order.
    pub tabs: Vec<Tab<Key>>,
    /// The lines between them.
    pub links: Vec<Link<Key>>,
    /// The outlines, each before those inside it.
    pub outlines: Vec<Outline>,
}

/// The tabs through which an unfolded procedure is entered or left.
fn ends(
    at: usize,
    inside: &BTreeMap<usize, Vec<usize>>,
    outer: &impl Fn(usize) -> bool,
) -> Vec<usize> {
    inside.get(&at).map_or_else(
        || vec![at],
        |steps| {
            steps
                .iter()
                .filter(|&&step| outer(step))
                .flat_map(|&step| ends(step, inside, outer))
                .collect()
        },
    )
}

/// Lays out `steps`, showing those in a procedure in its place where
/// `unfolded` says so.
pub fn lay_out<Key: Clone + Ord>(
    steps: &[OverviewStep<Key>],
    unfolded: impl Fn(&Key) -> bool,
) -> Lanes<Key> {
    let index: BTreeMap<&Key, usize> =
        steps.iter().enumerate().map(|(index, step)| (&step.key, index)).collect();
    let parents: Vec<Option<usize>> = steps
        .iter()
        .map(|step| step.parent.as_ref().and_then(|parent| index.get(parent).copied()))
        .collect();
    let procedures: BTreeSet<usize> = parents.iter().flatten().copied().collect();

    // The steps in each unfolded procedure that shows.
    let mut inside: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    // The lane and first column of each step that shows.
    let mut places: Vec<Option<(Lane, u16)>> = vec![None; steps.len()];
    let mut last: BTreeMap<Option<usize>, usize> = BTreeMap::new();
    let mut outlines: BTreeMap<usize, Outline> = BTreeMap::new();
    let mut tabs = Vec::new();
    let mut columns = 0;
    for (at, step) in steps.iter().enumerate() {
        let parent = parents[at];
        let around = match parent {
            None => Lane::Main,
            Some(parent) => {
                let (Some((lane, _)), Some(steps)) = (places[parent], inside.get_mut(&parent))
                else {
                    continue;
                };
                steps.push(at);
                lane
            }
        };
        let lane = if around == Lane::Side { Lane::Side } else { step.lane };
        let column = last
            .get(&parent)
            .filter(|&&before| !step.after.contains(&steps[before].key))
            .and_then(|&before| places[before])
            .filter(|&(before, _)| step.row == Row::Shared && before != lane)
            .map_or(columns, |(_, column)| column);
        places[at] = Some((lane, column));
        last.insert(parent, at);
        if procedures.contains(&at) && unfolded(&step.key) {
            inside.insert(at, Vec::new());
            let depth = parent
                .and_then(|parent| outlines.get(&parent))
                .map_or(0, |outline| outline.depth + 1);
            outlines.insert(
                at,
                Outline { first: column, last: column, top: lane, bottom: lane, depth },
            );
            continue;
        }
        columns = columns.max(column + 1);
        tabs.push(Tab { key: step.key.clone(), lane, column });
        let mut around = parent;
        while let Some(at) = around {
            if let Some(outline) = outlines.get_mut(&at) {
                outline.first = outline.first.min(column);
                outline.last = outline.last.max(column);
                if lane == Lane::Side {
                    outline.bottom = Lane::Side;
                }
            }
            around = parents[at];
        }
    }

    let before: Vec<Vec<usize>> = steps
        .iter()
        .enumerate()
        .map(|(at, step)| {
            step.after
                .iter()
                .filter_map(|key| index.get(key).copied())
                .filter(|&before| parents[before] == parents[at] && places[before].is_some())
                .collect()
        })
        .collect();
    let followed: BTreeSet<usize> = before.iter().flatten().copied().collect();
    let mut links = Vec::new();
    for (at, step) in steps.iter().enumerate().filter(|&(at, _)| places[at].is_some()) {
        for &before_ in &before[at] {
            for from in ends(before_, &inside, &|step| !followed.contains(&step)) {
                for to in ends(at, &inside, &|step| before[step].is_empty()) {
                    links.push(Link {
                        from: steps[from].key.clone(),
                        to: steps[to].key.clone(),
                        choice: step.choice || steps[to].choice,
                    });
                }
            }
        }
    }
    Lanes { columns, tabs, links, outlines: outlines.into_values().collect() }
}

/// The step a tap on the tab `key` opens. In a folded procedure it is the
/// first one where a sample waits, or else its first one.
pub fn entrance<Key: Clone + Ord>(steps: &[OverviewStep<Key>], key: &Key) -> Key {
    let procedures: BTreeSet<&Key> = steps.iter().filter_map(|step| step.parent.as_ref()).collect();
    let mut inside = BTreeSet::from([key]);
    let mut first = None;
    for step in steps {
        if !step.parent.as_ref().is_some_and(|parent| inside.contains(parent)) {
            continue;
        }
        if procedures.contains(&step.key) {
            inside.insert(&step.key);
        } else if step.progress.waiting > 0 {
            return step.key.clone();
        } else {
            first = first.or(Some(&step.key));
        }
    }
    first.unwrap_or(key).clone()
}

/// The steps a swipe opens from another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beside<Key> {
    /// The step on the left.
    pub previous: Option<Key>,
    /// The step on the right.
    pub next: Option<Key>,
    /// The step in the lane above.
    pub above: Option<Key>,
    /// The step in the lane below.
    pub below: Option<Key>,
}

impl<Key> Beside<Key> {
    /// The step lying `way`.
    pub fn step(&self, way: Way) -> Option<&Key> {
        match way {
            Way::Previous => self.previous.as_ref(),
            Way::Next => self.next.as_ref(),
            Way::Above => self.above.as_ref(),
            Way::Below => self.below.as_ref(),
        }
    }

    /// The ways a step lies.
    pub fn neighbours(&self) -> Neighbours {
        Neighbours {
            previous: self.previous.is_some(),
            next: self.next.is_some(),
            above: self.above.is_some(),
            below: self.below.is_some(),
        }
    }
}

/// The steps beside `open`, those of its own lane first, into and out of
/// procedures.
pub fn beside<Key: Clone + Ord>(steps: &[OverviewStep<Key>], open: &Key) -> Beside<Key> {
    let Lanes { tabs, links, .. } = lay_out(steps, |_| true);
    let mut beside = Beside { previous: None, next: None, above: None, below: None };
    let Some(here) = tabs.iter().find(|tab| tab.key == *open) else { return beside };
    let lane = |key: &Key| tabs.iter().find(|tab| tab.key == *key).map(|tab| tab.lane);
    let nearest = |keys: Vec<&Key>| {
        keys.iter()
            .find(|key| lane(key) == Some(here.lane))
            .or(keys.first())
            .map(|&key| key.clone())
    };
    beside.previous =
        nearest(links.iter().filter(|link| link.to == *open).map(|link| &link.from).collect());
    beside.next =
        nearest(links.iter().filter(|link| link.from == *open).map(|link| &link.to).collect());
    let across = tabs
        .iter()
        .find(|tab| tab.column == here.column && tab.lane != here.lane)
        .map(|tab| tab.key.clone());
    match here.lane {
        Lane::Main => beside.below = across,
        Lane::Side => beside.above = across,
    }
    beside
}
