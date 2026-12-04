//! The ELK graph of a template, and the layout ELK answers for it.
//!
//! A template is one frame node whose ports are its slots, holding a node per
//! step. A step node is a card of fixed size, with a port at the row of each
//! child slot a binding joins to a slot of the template. ELK computes every
//! position and Leptos draws the result, so geometry lives in [`GraphLayout`]
//! alone.

use std::collections::{BTreeMap, BTreeSet};

use aps::{
    aps_resources::{ProcedureTemplateKey, ProcedureTemplateSlotKey},
    procedure_template_slots,
};
use diesel_builders::GetColumnExt;
use procedure_template_visitor::{ProcedureTemplateGraph, StepNode};
use serde_json::{Value, json};

use crate::run::keys;

/// The width of a step card.
pub const CARD_WIDTH: f64 = 288.0;
/// The height of a step card's header without a line of setpoints.
const HEADER: f64 = 76.0;
/// The height of a header line of `text-sm`.
const HEADER_LINE: f64 = 20.0;
/// The height of one slot row of a step card.
pub const CARD_ROW: f64 = 44.0;
/// The space between a frame's border and its steps.
const FRAME_PADDING: f64 = 24.0;
/// The diameter of a frame port's circle, which sits across the border so
/// its label stays clear of it.
const PORT_SIZE: f64 = 12.0;
/// The height of a frame port's label.
const LABEL_HEIGHT: f64 = 16.0;
/// The widest a frame port's label is laid out, its text cut beyond.
const LABEL_MAX_WIDTH: f64 = 160.0;

/// Which way a graph's layers follow each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Layers left to right, for tablets and desktops.
    Right,
    /// Steps top to bottom one per row, in the order of their positions, for
    /// a phone column, where two cards do not fit side by side below 640 px.
    Down,
}

impl Direction {
    /// The direction for a viewport `width` CSS px wide, top to bottom below
    /// Tailwind's `sm` breakpoint of 640 px.
    #[must_use]
    pub fn for_width(width: f64) -> Self {
        if width < 640.0 { Self::Down } else { Self::Right }
    }

    /// The value of ELK's `elk.direction`.
    fn elk(self) -> &'static str {
        match self {
            Self::Right => "RIGHT",
            Self::Down => "DOWN",
        }
    }

    /// The side of the frame carrying a template slot of `role`. Produced
    /// slots sit where the layers end. Left to right, intermediate slots run
    /// along the bottom and the others enter on the left. Top to bottom, every
    /// other slot enters along the top, which keeps the phone column narrow.
    fn frame_side(self, role: &str) -> &'static str {
        match (self, role) {
            (Self::Right, "produced") => "EAST",
            (Self::Right, "intermediate") | (Self::Down, "produced") => "SOUTH",
            (Self::Right, _) => "WEST",
            (Self::Down, _) => "NORTH",
        }
    }
}

/// Why a template graph has no layout.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LayoutError {
    /// The page has not loaded `elk.bundled.js`.
    #[error("the page has not loaded elk.bundled.js, which lays out the graph")]
    MissingEngine,
    /// ELK did not answer within its bound.
    #[error("the layout engine did not answer within {0} seconds")]
    Timeout(u64),
    /// ELK refused the graph.
    #[error("the layout engine refused the graph: {0}")]
    Engine(String),
    /// The answer is not a layout of the request.
    #[error("the layout engine answered something other than this graph: {0}")]
    Answer(String),
}

/// The ELK graph of one template, laid out in one direction.
#[derive(Clone, Debug)]
pub struct GraphRequest {
    /// The id of the root node, which ELK's answer quotes.
    id: String,
    /// The ELK JSON graph.
    graph: Value,
}

impl GraphRequest {
    /// The ELK graph of the template `template` of `graph`, laid out in
    /// `direction`, under the request id `id` its answer must quote.
    #[must_use]
    pub fn new(
        graph: &ProcedureTemplateGraph,
        template: ProcedureTemplateKey,
        direction: Direction,
        id: String,
    ) -> Self {
        let node = graph.template(template);
        let ports = node
            .slots()
            .iter()
            .map(|slot| {
                let name = slot.get_column::<procedure_template_slots::name>();
                let width = label_width(&name);
                json!({
                    "id": slot_id(slot.key()),
                    "width": PORT_SIZE,
                    "height": PORT_SIZE,
                    "layoutOptions": {
                        "elk.port.side": direction.frame_side(slot.get_column_ref::<procedure_template_slots::role_id>()),
                        "elk.port.borderOffset": -PORT_SIZE / 2.0,
                    },
                    "labels": [{ "text": name, "width": width, "height": LABEL_HEIGHT }],
                })
            })
            .collect::<Vec<_>>();
        let steps = node.task_graph().steps();
        let children = steps.iter().map(|step| step_node(graph, step)).collect::<Vec<_>>();
        let mut edges = Vec::new();
        for step in steps {
            let child = graph.child_of(step);
            for binding in step.bindings() {
                let child_slot = keys::child_slot(binding);
                let parent_slot = keys::parent_slot(binding);
                let port = port_id(step, child_slot);
                let produced = child.slot(child_slot).is_some_and(|slot| {
                    slot.get_column_ref::<procedure_template_slots::role_id>() == "produced"
                });
                let (source, target) = if produced {
                    (port, slot_id(parent_slot))
                } else {
                    (slot_id(parent_slot), port)
                };
                edges.push(json!({
                    "id": binding_id(step, child_slot),
                    "sources": [source],
                    "targets": [target],
                }));
            }
            for successor in node.task_graph().successors(step) {
                edges.push(json!({
                    "id": order_id(step, successor),
                    "sources": [step_id(step)],
                    "targets": [step_id(successor)],
                }));
            }
        }
        if direction == Direction::Down {
            for pair in steps.windows(2) {
                edges.push(json!({
                    "id": format!("chain:{}:{}", pair[0].step().key().id, pair[1].step().key().id),
                    "sources": [step_id(&pair[0])],
                    "targets": [step_id(&pair[1])],
                }));
            }
        }
        let placement = match direction {
            Direction::Right => "BRANDES_KOEPF",
            Direction::Down => "SIMPLE",
        };
        let frame = json!({
            "id": FRAME,
            "layoutOptions": {
                "elk.portConstraints": "FIXED_SIDE",
                "elk.portLabels.placement": "INSIDE",
                "elk.padding": format!("[top={FRAME_PADDING},left={FRAME_PADDING},bottom={FRAME_PADDING},right={FRAME_PADDING}]"),
                "elk.spacing.portPort": 24,
                "elk.spacing.nodeNode": 24,
                "elk.spacing.edgeEdge": 6,
                "elk.spacing.edgeNode": 10,
                "elk.layered.spacing.nodeNodeBetweenLayers": 48,
                "elk.layered.spacing.edgeEdgeBetweenLayers": 6,
                "elk.layered.spacing.edgeNodeBetweenLayers": 10,
                "elk.layered.nodePlacement.strategy": placement,
            },
            "ports": ports,
            "children": children,
            "edges": edges,
        });
        let graph = json!({
            "id": id,
            "layoutOptions": {
                "elk.algorithm": "layered",
                "elk.direction": direction.elk(),
                "elk.hierarchyHandling": "INCLUDE_CHILDREN",
                "elk.edgeRouting": "ORTHOGONAL",
                "elk.json.shapeCoords": "ROOT",
                "elk.json.edgeCoords": "ROOT",
                "elk.padding": "[top=0,left=0,bottom=0,right=0]",
                "elk.layered.considerModelOrder.strategy": "NODES_AND_EDGES",
            },
            "children": [frame],
        });
        Self { id, graph }
    }

    /// The graph as the JSON text ELK's `layout` reads.
    #[must_use]
    pub fn json(&self) -> String {
        self.graph.to_string()
    }

    /// The layout in `answer`, the JSON text of the graph ELK's `layout`
    /// resolved for this request.
    ///
    /// # Errors
    ///
    /// [`LayoutError::Answer`] when `answer` is not JSON, quotes another
    /// request id, lacks a node, port or edge of the request, or routes an
    /// edge through no section.
    pub fn layout(&self, answer: &str) -> Result<GraphLayout, LayoutError> {
        let answer: Value =
            serde_json::from_str(answer).map_err(|error| LayoutError::Answer(error.to_string()))?;
        let quoted = answer["id"].as_str().unwrap_or_default();
        if quoted != self.id {
            return Err(LayoutError::Answer(format!(
                "it answers request {quoted:?}, this graph is request {:?}",
                self.id
            )));
        }
        let mut layout = GraphLayout {
            width: number(&answer, "width")?,
            height: number(&answer, "height")?,
            ..GraphLayout::default()
        };
        layout.collect(&answer)?;
        let mut requested = BTreeSet::new();
        element_ids(&self.graph, &mut requested);
        requested.remove(self.id.as_str());
        if let Some(missing) = requested.into_iter().find(|id| !layout.has(id)) {
            return Err(LayoutError::Answer(format!("it lacks {missing}")));
        }
        Ok(layout)
    }
}

/// A point of a layout, in CSS px from the graph's top left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    /// Distance from the left edge.
    pub x: f64,
    /// Distance from the top edge.
    pub y: f64,
}

/// A rectangle of a layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    /// The top left corner.
    pub corner: Point,
    /// The width.
    pub width: f64,
    /// The height.
    pub height: f64,
}

impl Rect {
    /// Whether `self` and `other` share any area.
    #[must_use]
    pub fn overlaps(&self, other: &Self) -> bool {
        self.corner.x < other.corner.x + other.width
            && other.corner.x < self.corner.x + self.width
            && self.corner.y < other.corner.y + other.height
            && other.corner.y < self.corner.y + self.height
    }

    /// Whether `other` lies wholly inside `self`.
    #[must_use]
    pub fn contains(&self, other: &Self) -> bool {
        other.corner.x >= self.corner.x
            && other.corner.y >= self.corner.y
            && other.corner.x + other.width <= self.corner.x + self.width
            && other.corner.y + other.height <= self.corner.y + self.height
    }
}

/// Where ELK placed the elements of a [`GraphRequest`], keyed by their ELK
/// ids.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphLayout {
    /// The width of the whole graph.
    pub width: f64,
    /// The height of the whole graph.
    pub height: f64,
    /// The frame and the step nodes.
    nodes: BTreeMap<String, Rect>,
    /// The frame's and the steps' ports.
    ports: BTreeMap<String, Point>,
    /// The labels of the frame's ports, by port id.
    labels: BTreeMap<String, Rect>,
    /// The points of every edge, from its source to its target.
    edges: BTreeMap<String, Vec<Point>>,
}

impl GraphLayout {
    /// The rectangle of the template's frame.
    #[must_use]
    pub fn frame(&self) -> Option<Rect> {
        self.nodes.get(FRAME).copied()
    }

    /// The rectangle of the card of `step`.
    #[must_use]
    pub fn step(&self, step: &StepNode) -> Option<Rect> {
        self.nodes.get(&step_id(step)).copied()
    }

    /// The point where the template slot `slot` sits on the frame.
    #[must_use]
    pub fn slot(&self, slot: ProcedureTemplateSlotKey) -> Option<Point> {
        self.ports.get(&slot_id(slot)).copied()
    }

    /// The rectangle of the name of the template slot `slot`.
    #[must_use]
    pub fn slot_label(&self, slot: ProcedureTemplateSlotKey) -> Option<Rect> {
        self.labels.get(&slot_id(slot)).copied()
    }

    /// The point where the child slot `slot` of `step` sits on its card.
    #[must_use]
    pub fn port(&self, step: &StepNode, slot: ProcedureTemplateSlotKey) -> Option<Point> {
        self.ports.get(&port_id(step, slot)).copied()
    }

    /// The points of the edge binding the child slot `slot` of `step`.
    #[must_use]
    pub fn binding(&self, step: &StepNode, slot: ProcedureTemplateSlotKey) -> Option<&[Point]> {
        self.edges.get(&binding_id(step, slot)).map(Vec::as_slice)
    }

    /// The points of the edge ordering `successor` after `predecessor`.
    #[must_use]
    pub fn order(&self, predecessor: &StepNode, successor: &StepNode) -> Option<&[Point]> {
        self.edges.get(&order_id(predecessor, successor)).map(Vec::as_slice)
    }

    /// Whether the layout places the element with ELK id `id`.
    fn has(&self, id: &str) -> bool {
        self.nodes.contains_key(id) || self.ports.contains_key(id) || self.edges.contains_key(id)
    }

    /// Collects the nodes, ports, labels and edges of the answered `node` and
    /// of every node inside it.
    fn collect(&mut self, node: &Value) -> Result<(), LayoutError> {
        for port in array(node, "ports") {
            let id = text(port, "id")?;
            let placed = rect(port)?;
            let middle = Point {
                x: placed.corner.x + placed.width / 2.0,
                y: placed.corner.y + placed.height / 2.0,
            };
            self.ports.insert(id.to_owned(), middle);
            if let Some(label) = array(port, "labels").next() {
                self.labels.insert(id.to_owned(), rect(label)?);
            }
        }
        for edge in array(node, "edges") {
            let mut points = Vec::new();
            for section in array(edge, "sections") {
                points.push(point(&section["startPoint"])?);
                for bend in array(section, "bendPoints") {
                    points.push(point(bend)?);
                }
                points.push(point(&section["endPoint"])?);
            }
            let id = text(edge, "id")?;
            if points.is_empty() {
                return Err(LayoutError::Answer(format!("{id} lacks its route")));
            }
            self.edges.insert(id.to_owned(), points);
        }
        for child in array(node, "children") {
            self.nodes.insert(text(child, "id")?.to_owned(), rect(child)?);
            self.collect(child)?;
        }
        Ok(())
    }
}

/// The ELK id of the template's frame.
const FRAME: &str = "frame";

/// The ELK node of `step`, a card with a row per slot of its child template
/// and a port at the row of each bound one.
fn step_node(graph: &ProcedureTemplateGraph, step: &StepNode) -> Value {
    let child = graph.child_of(step);
    let fixes = super::setpoints(child, step).next().is_some();
    let slots = child.slots();
    let bound = step.bindings().iter().map(keys::child_slot).collect::<BTreeSet<_>>();
    let ports = slots
        .iter()
        .enumerate()
        .filter(|(_, slot)| bound.contains(&slot.key()))
        .map(|(row, slot)| {
            let produced = slot.get_column_ref::<procedure_template_slots::role_id>() == "produced";
            json!({
                "id": port_id(step, slot.key()),
                "x": if produced { CARD_WIDTH } else { 0.0 },
                "y": row_middle(fixes, row),
                "width": 0,
                "height": 0,
                "layoutOptions": { "elk.port.side": if produced { "EAST" } else { "WEST" } },
            })
        })
        .collect::<Vec<_>>();
    json!({
        "id": step_id(step),
        "width": CARD_WIDTH,
        "height": card_height(fixes, slots.len()),
        "layoutOptions": { "elk.portConstraints": "FIXED_POS" },
        "ports": ports,
    })
}

/// The height of a step card's header, which holds a line of setpoints when
/// `fixes`.
#[must_use]
pub fn header_height(fixes: bool) -> f64 {
    if fixes { HEADER + HEADER_LINE } else { HEADER }
}

/// The height of a card with `rows` slot rows, whose header holds a line of
/// setpoints when `fixes`.
#[must_use]
pub fn card_height(fixes: bool, rows: usize) -> f64 {
    header_height(fixes) + CARD_ROW * f64::from(u32::try_from(rows).unwrap_or(u32::MAX))
}

/// The distance from the top of a card, whose header holds a line of
/// setpoints when `fixes`, to the middle of its slot row `row`.
fn row_middle(fixes: bool, row: usize) -> f64 {
    card_height(fixes, row) + CARD_ROW / 2.0
}

/// The width a frame port's label `name` is laid out at, about seven px per
/// character of the 12 px label font and at most [`LABEL_MAX_WIDTH`].
fn label_width(name: &str) -> f64 {
    let characters = f64::from(u32::try_from(name.chars().count()).unwrap_or(u32::MAX));
    (characters * 7.0 + 8.0).min(LABEL_MAX_WIDTH)
}

/// The ELK id of the template slot `slot`.
fn slot_id(slot: ProcedureTemplateSlotKey) -> String {
    format!("slot:{}", slot.id)
}

/// The ELK id of `step`'s node.
fn step_id(step: &StepNode) -> String {
    format!("step:{}", step.step().key().id)
}

/// The ELK id of the port of the child slot `slot` on `step`'s node.
fn port_id(step: &StepNode, slot: ProcedureTemplateSlotKey) -> String {
    format!("port:{}:{}", step.step().key().id, slot.id)
}

/// The ELK id of the edge binding the child slot `slot` of `step`.
fn binding_id(step: &StepNode, slot: ProcedureTemplateSlotKey) -> String {
    format!("binding:{}:{}", step.step().key().id, slot.id)
}

/// The ELK id of the edge ordering `successor` after `predecessor`.
fn order_id(predecessor: &StepNode, successor: &StepNode) -> String {
    format!("order:{}:{}", predecessor.step().key().id, successor.step().key().id)
}

/// The ids of `node`, of its ports and edges, and of every node inside it.
fn element_ids<'value>(node: &'value Value, ids: &mut BTreeSet<&'value str>) {
    ids.extend(node["id"].as_str());
    for element in array(node, "ports").chain(array(node, "edges")) {
        ids.extend(element["id"].as_str());
    }
    for child in array(node, "children") {
        element_ids(child, ids);
    }
}

/// The elements of the array `key` of `value`, none when it has no such
/// array.
fn array<'value>(value: &'value Value, key: &str) -> impl Iterator<Item = &'value Value> {
    value[key].as_array().into_iter().flatten()
}

/// The text field `key` of `value`.
fn text<'value>(value: &'value Value, key: &str) -> Result<&'value str, LayoutError> {
    value[key].as_str().ok_or_else(|| LayoutError::Answer(format!("an element lacks its {key}")))
}

/// The number field `key` of `value`.
fn number(value: &Value, key: &str) -> Result<f64, LayoutError> {
    value[key].as_f64().ok_or_else(|| {
        LayoutError::Answer(format!(
            "{} lacks its {key}",
            value["id"].as_str().unwrap_or("a point")
        ))
    })
}

/// The position of `value`.
fn point(value: &Value) -> Result<Point, LayoutError> {
    Ok(Point { x: number(value, "x")?, y: number(value, "y")? })
}

/// The position and size of `value`.
fn rect(value: &Value) -> Result<Rect, LayoutError> {
    Ok(Rect {
        corner: point(value)?,
        width: number(value, "width")?,
        height: number(value, "height")?,
    })
}
