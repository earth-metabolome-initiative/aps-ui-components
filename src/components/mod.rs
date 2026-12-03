//! Leptos components over APS procedure templates and their runs.

mod binding_view;
mod marker;
mod run_view;
mod slot_list;
mod template_graph;

pub use binding_view::BindingView;
pub use marker::{
    ANIMALS, EDITOR_COLOURS, Editor, EditorColour, EditorMarker, Icon, Marker, TOOLS,
};
pub use run_view::{Layout, Matched, MatchedUi, Placed, RunView, layer_rows};
pub use slot_list::{SlotList, count_label};
pub use template_graph::{TemplateGraph, layers};
