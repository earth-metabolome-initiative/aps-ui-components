//! Which UI stands for which steps of a template. A UI registers a
//! [`Pattern`], a small DAG of [`Element`]s, and [`dispatch`] gives it the
//! steps of every whole match of that DAG in the template's step DAG, a
//! labelled subgraph isomorphism searched with VF2. Overlapping matches are
//! settled greedily in step order, the larger match first and, of two equal
//! ones, the later registration, so an application overrides the defaults it
//! registered before its own UIs.

use std::collections::{BTreeMap, BTreeSet};

use aps::{
    TableNameAncestor, aps_resources::ProcedureTemplateKey, procedure_templates,
    table_name_ancestors,
};
use diesel_builders::GetColumnExt;
use geometric_traits::{
    impls::{CSR2D, SortedVec, SquareCSR2D},
    prelude::*,
    traits::{EdgesBuilder, VocabularyBuilder},
};
use procedure_template_visitor::{ProcedureTemplateGraph, StepNode, TaskGraph, TemplateNode};

/// One element of a [`Pattern`]. It matches a step whose template is of its
/// kind, the typed table the template extends, or of a kind extending that
/// one, and only the pinned template when one is pinned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    /// The `table_name_id` the step's template is of or extends.
    kind: String,
    /// The one template the step must run.
    pinned: Option<ProcedureTemplateKey>,
}

impl Element {
    /// The element matching any step whose template is of `kind` or of a
    /// kind extending it.
    #[must_use]
    pub fn kind(kind: impl Into<String>) -> Self {
        Self { kind: kind.into(), pinned: None }
    }

    /// The element matching only steps running `template`.
    #[must_use]
    pub fn pinned(self, template: ProcedureTemplateKey) -> Self {
        Self { pinned: Some(template), ..self }
    }

    /// Whether a step running `template` matches the element.
    fn matches(&self, kinds: &KindHierarchy, template: &TemplateNode) -> bool {
        let template = template.template();
        self.pinned.is_none_or(|pinned| pinned == template.key())
            && kinds.extends(
                template.get_column_ref::<procedure_templates::table_name_id>(),
                &self.kind,
            )
    }
}

/// Why [`Pattern::new`] refuses a pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PatternError {
    /// The pattern has no element.
    #[error("a pattern needs at least one element")]
    Empty,
    /// An edge names an element the pattern does not have.
    #[error("the pattern has no element {index}")]
    NoSuchElement {
        /// The index the edge names.
        index: usize,
    },
    /// The edges form a cycle, which no step DAG holds.
    #[error("the edges of the pattern form a cycle")]
    Cycle,
}

/// A DAG of [`Element`]s, each edge from a step to a step waiting on it.
#[derive(Debug, Clone)]
pub struct Pattern {
    /// The elements, by index.
    elements: Vec<Element>,
    /// The edges between the indices of `elements`.
    graph: DiGraph<usize>,
}

impl Pattern {
    /// The pattern of `elements` whose edges join the elements at the two
    /// indices of each of `edges`, the first preceding the second.
    ///
    /// # Errors
    ///
    /// Returns [`PatternError`] for a pattern without elements, an edge to
    /// an index beyond them, and edges forming a cycle.
    pub fn new(
        elements: Vec<Element>,
        mut edges: Vec<(usize, usize)>,
    ) -> Result<Self, PatternError> {
        if elements.is_empty() {
            return Err(PatternError::Empty);
        }
        if let Some(index) =
            edges.iter().flat_map(|&(from, to)| [from, to]).find(|&index| index >= elements.len())
        {
            return Err(PatternError::NoSuchElement { index });
        }
        edges.sort_unstable();
        edges.dedup();
        if has_cycle(elements.len(), &edges) {
            return Err(PatternError::Cycle);
        }
        let graph = digraph(elements.len(), edges);
        Ok(Self { elements, graph })
    }
}

/// Whether `edges` over `nodes` nodes form a cycle, a self loop included.
fn has_cycle(nodes: usize, edges: &[(usize, usize)]) -> bool {
    let mut incoming = vec![0_usize; nodes];
    for &(_, to) in edges {
        incoming[to] += 1;
    }
    let mut free: Vec<usize> = (0..nodes).filter(|&node| incoming[node] == 0).collect();
    let mut removed = 0;
    while let Some(node) = free.pop() {
        removed += 1;
        for &(_, to) in edges.iter().filter(|&&(from, _)| from == node) {
            incoming[to] -= 1;
            if incoming[to] == 0 {
                free.push(to);
            }
        }
    }
    removed < nodes
}

/// The directed graph of `nodes` nodes and the sorted, distinct `edges`
/// between them.
fn digraph(nodes: usize, edges: Vec<(usize, usize)>) -> DiGraph<usize> {
    let vocabulary: SortedVec<usize> = GenericVocabularyBuilder::default()
        .expected_number_of_symbols(nodes)
        .symbols((0..nodes).enumerate())
        .build()
        .expect("the nodes are the indices in order");
    let edges: SquareCSR2D<CSR2D<usize, usize, usize>> = DiEdgesBuilder::default()
        .expected_number_of_edges(edges.len())
        .expected_shape(nodes)
        .edges(edges.into_iter())
        .build()
        .expect("the edges are sorted, distinct and within the nodes");
    DiGraph::from((vocabulary, edges))
}

/// The kinds of APS and the kinds each extends, read from the rows of
/// `table_name_ancestors`.
#[derive(Debug, Clone, Default)]
pub struct KindHierarchy {
    /// The kinds each kind is or extends, by kind.
    ancestors: BTreeMap<String, BTreeSet<String>>,
}

impl KindHierarchy {
    /// The hierarchy `rows` describe.
    #[must_use]
    pub fn new(rows: &[TableNameAncestor]) -> Self {
        let mut ancestors: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for row in rows {
            ancestors
                .entry(row.get_column::<table_name_ancestors::descendant_table_name_id>())
                .or_default()
                .insert(row.get_column::<table_name_ancestors::ancestor_table_name_id>());
        }
        Self { ancestors }
    }

    /// Whether `kind` is `ancestor` or extends it.
    #[must_use]
    pub fn extends(&self, kind: &str, ancestor: &str) -> bool {
        self.ancestors.get(kind).is_some_and(|ancestors| ancestors.contains(ancestor))
    }
}

/// The UIs an application registered, each with the pattern of steps it
/// stands for, in registration order.
#[derive(Debug, Clone)]
pub struct Registry<Ui> {
    /// The patterns and their UIs, in registration order.
    entries: Vec<(Pattern, Ui)>,
}

impl<Ui> Default for Registry<Ui> {
    fn default() -> Self {
        Self { entries: Vec::new() }
    }
}

impl<Ui> Registry<Ui> {
    /// Registers `ui` for the steps matching `pattern`, above every UI
    /// registered before it with a match of the same size.
    pub fn register(&mut self, pattern: Pattern, ui: Ui) {
        self.entries.push((pattern, ui));
    }
}

/// What stands for some steps of a template.
pub enum Unit<'a, Ui> {
    /// A registered UI taking the steps of one whole match of its pattern,
    /// in the template's step order.
    Matched {
        /// The UI.
        ui: &'a Ui,
        /// The steps it takes.
        steps: Vec<&'a StepNode>,
    },
    /// A step no pattern took.
    Step(&'a StepNode),
}

/// The units standing for the steps of `template`, a template of `graph`,
/// ordered by their first step. Every whole match of a registered pattern
/// is a candidate, and the candidates are taken in the order of their first
/// step, the larger first and the later registration first, each only when
/// none of its steps is taken yet. A step no candidate took is a unit of its
/// own.
#[must_use]
pub fn dispatch<'a, Ui>(
    registry: &'a Registry<Ui>,
    kinds: &KindHierarchy,
    graph: &'a ProcedureTemplateGraph,
    template: &'a TemplateNode,
) -> Vec<Unit<'a, Ui>> {
    let steps = template.task_graph().steps();
    if steps.is_empty() {
        return Vec::new();
    }
    let target = step_dag(template.task_graph());
    let mut candidates: Vec<(usize, Vec<usize>)> = Vec::new();
    for (registration, (pattern, _)) in registry.entries.iter().enumerate() {
        if pattern.elements.len() > steps.len() {
            continue;
        }
        let mut found: BTreeSet<Vec<usize>> = BTreeSet::new();
        pattern
            .graph
            .vf2(&target)
            .with_mode(Vf2Mode::SubgraphIsomorphism)
            .with_node_match(|element: usize, step: usize| {
                pattern.elements[element].matches(kinds, graph.child_of(&steps[step]))
            })
            .for_each_mapping(|pairs| {
                let mut taken: Vec<usize> = pairs.iter().map(|&(_, step)| step).collect();
                taken.sort_unstable();
                found.insert(taken);
                true
            });
        candidates.extend(found.into_iter().map(|taken| (registration, taken)));
    }
    candidates.sort_by(|(left_registration, left), (right_registration, right)| {
        left[0]
            .cmp(&right[0])
            .then(right.len().cmp(&left.len()))
            .then(right_registration.cmp(left_registration))
    });
    let mut taken = vec![false; steps.len()];
    let mut units: Vec<(usize, Unit<'a, Ui>)> = Vec::new();
    for (registration, indices) in candidates {
        if indices.iter().any(|&index| taken[index]) {
            continue;
        }
        for &index in &indices {
            taken[index] = true;
        }
        units.push((
            indices[0],
            Unit::Matched {
                ui: &registry.entries[registration].1,
                steps: indices.iter().map(|&index| &steps[index]).collect(),
            },
        ));
    }
    units.extend(
        steps
            .iter()
            .enumerate()
            .filter(|&(index, _)| !taken[index])
            .map(|(index, step)| (index, Unit::Step(step))),
    );
    units.sort_by_key(|&(first, _)| first);
    units.into_iter().map(|(_, unit)| unit).collect()
}

/// The steps of `task_graph` as a directed graph over their indices, each
/// edge from a step to a step waiting on it.
fn step_dag(task_graph: &TaskGraph) -> DiGraph<usize> {
    let steps = task_graph.steps();
    let index: BTreeMap<_, usize> =
        steps.iter().enumerate().map(|(index, step)| (step.step().key(), index)).collect();
    let mut edges: Vec<(usize, usize)> = steps
        .iter()
        .enumerate()
        .flat_map(|(to, step)| {
            let index = &index;
            task_graph.predecessors(step).map(move |from| (index[&from.step().key()], to))
        })
        .collect();
    edges.sort_unstable();
    edges.dedup();
    digraph(steps.len(), edges)
}
