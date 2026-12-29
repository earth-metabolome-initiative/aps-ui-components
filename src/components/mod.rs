//! Leptos components over APS procedure templates.

mod binding_view;
mod marker;
mod phase_pager;
mod phase_tab;
mod run_launcher;
mod sample_timer;
mod slot_list;
mod template_graph;

pub use binding_view::BindingView;
pub use marker::{
    ANIMALS, EDITOR_COLOURS, Editor, EditorColour, EditorMarker, Icon, Marker, TOOLS,
};
pub use phase_pager::PhasePager;
pub use phase_tab::{PhaseTab, Progress, ProgressRing};
pub use run_launcher::{Launch, RunLauncher};
pub use sample_timer::{SampleTime, SampleTimeKind, SampleTimer};
pub use slot_list::{SlotList, count_label};
pub use template_graph::{
    CARD_ROW, CARD_WIDTH, Direction, ELK_SCRIPT, GraphLayout, GraphRequest, LayoutError, Point,
    Rect, StepPath, Tap, TemplateGraph, TemplateGraphView, Unfolding, card_height, header_height,
    layers,
};
