//! Leptos components over APS procedure templates and their runs.

mod binding_view;
mod marker;
mod run_launcher;
mod run_view;
mod situation;
mod slot_list;
mod step_panel;
mod template_graph;

pub use binding_view::BindingView;
pub use marker::{
    ANIMALS, EDITOR_COLOURS, Editor, EditorColour, EditorMarker, Icon, Marker, TOOLS,
};
pub use run_launcher::{Launch, RunLauncher};
pub use run_view::{Layout, Matched, MatchedUi, Placed, RunView, layer_rows};
pub use slot_list::{SlotList, count_label};
pub use step_panel::{AssetChoice, EditClaim, StepIntent, StepPanel};
pub use template_graph::{
    CARD_ROW, CARD_WIDTH, Direction, ELK_SCRIPT, GraphLayout, GraphRequest, LayoutError, Point,
    Rect, StepPath, Tap, TemplateGraph, TemplateGraphView, Unfolding, card_height, header_height,
    layers,
};
