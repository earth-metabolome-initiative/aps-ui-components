//! The drawings of containers. A container model is a row any laboratory may
//! add, so the application picks the drawing of each model it knows and every
//! other one shows a general container.

use leptos::prelude::*;

/// Any container.
const CONTAINER: &str = include_str!("../../icons/containers/container.svg");
/// A conical tube with a screw cap.
pub const TUBE: &str = include_str!("../../icons/containers/tube.svg");
/// A small vial with a snap lid.
pub const VIAL: &str = include_str!("../../icons/containers/vial.svg");
/// A bottle.
pub const BOTTLE: &str = include_str!("../../icons/containers/bottle.svg");
/// A bag or a packet.
pub const BAG: &str = include_str!("../../icons/containers/bag.svg");
/// A paper filter.
pub const FILTER: &str = include_str!("../../icons/containers/filter.svg");
/// A box.
pub const BOX: &str = include_str!("../../icons/containers/box.svg");
/// A rack of tubes.
pub const RACK: &str = include_str!("../../icons/containers/rack.svg");
/// A plate of wells.
pub const PLATE: &str = include_str!("../../icons/containers/plate.svg");

/// The drawing of a container, filling the element around it.
#[component]
#[expect(clippy::must_use_candidate, reason = "`component` drops `must_use`")]
pub fn ContainerIcon(
    /// The drawing of its model as an SVG, one of `container_icon` or one of
    /// the application. Without it a general container shows.
    #[prop(into)]
    icon: Signal<Option<&'static str>>,
) -> impl IntoView {
    view! { <span class="inline-flex size-full" inner_html=move || icon.get().unwrap_or(CONTAINER)></span> }
}
