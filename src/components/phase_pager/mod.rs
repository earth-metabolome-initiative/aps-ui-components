//! The page of the open phase, which a swipe or an arrow key changes.

use std::time::Duration;

use leptos::{
    ev,
    html::Div,
    prelude::*,
    wasm_bindgen::JsCast,
    web_sys::{Element, EventTarget, HtmlElement},
};

use crate::swipe::{Lift, Neighbours, Swipe, Way};

/// What keeps the fingers and arrow keys it receives.
const FIELDS: &str = "input, textarea, select, [contenteditable]:not([contenteditable='false'])";

/// Whether `target` lies in a field.
fn in_field(target: Option<EventTarget>) -> bool {
    target
        .and_then(|target| target.dyn_into::<Element>().ok())
        .is_some_and(|element| element.closest(FIELDS).ok().flatten().is_some())
}

/// Places `page` at `offset` pixels at once.
fn place(page: &HtmlElement, (x, y): (f64, f64)) {
    let style = page.style();
    // Setting a known property to a valid value never fails.
    let _ = style.set_property("transition", "none");
    let _ = style.set_property("transform", &format!("translate({x}px, {y}px)"));
}

/// Glides `page` from `offset` pixels to its place.
fn glide(page: &HtmlElement, offset: (f64, f64)) {
    place(page, offset);
    // Reading the width makes the browser apply the offset first.
    let _ = page.offset_width();
    let style = page.style();
    let _ = style.remove_property("transition");
    let _ = style.remove_property("transform");
}

/// The page and the finger on it.
#[derive(Clone, Copy)]
struct Grip {
    /// The page a finger drags.
    page: NodeRef<Div>,
    /// The ways a phase lies from the open one.
    neighbours: Signal<Neighbours>,
    /// The situation of the finger.
    swipe: StoredValue<Swipe>,
    /// Whether the click to come ends a swipe.
    slid: StoredValue<bool>,
}

impl Grip {
    /// Follows the finger of `event`.
    fn press(self, event: &ev::PointerEvent) {
        if event.button() == 0 && !in_field(event.target()) {
            self.swipe.update_value(|swipe| {
                swipe.press(
                    event.pointer_id(),
                    f64::from(event.client_x()),
                    f64::from(event.client_y()),
                );
            });
        }
    }

    /// Moves the page with the finger of `event`.
    fn drag(self, event: &ev::PointerEvent) {
        let before = self.swipe.get_value();
        let mut after = before;
        after.drag(
            event.pointer_id(),
            f64::from(event.client_x()),
            f64::from(event.client_y()),
            self.neighbours.get_untracked(),
        );
        if after == before {
            return;
        }
        self.swipe.set_value(after);
        let Some(page) = self.page.get_untracked() else { return };
        if matches!(before, Swipe::Pressed { .. }) {
            self.slid.set_value(true);
            // The finger may have left already, and its lift then arrives
            // without the capture.
            let _ = page.set_pointer_capture(event.pointer_id());
        }
        place(&page, after.offset());
    }

    /// Lifts the finger of `event`. Gives the way of the phase it opens and
    /// where it left the page.
    fn lift(self, event: &ev::PointerEvent) -> Option<(Way, (f64, f64))> {
        let page = self.page.get_untracked()?;
        let mut swipe = self.swipe.get_value();
        let offset = swipe.offset();
        let width = f64::from(page.offset_width());
        let lift = swipe.lift(event.pointer_id(), width, self.neighbours.get_untracked());
        self.swipe.set_value(swipe);
        let opened = match lift {
            Lift::Ignored | Lift::Tap => return None,
            Lift::Back => {
                glide(&page, offset);
                None
            }
            Lift::Open(way) => Some((way, offset)),
        };
        // The browser sends the click of this finger before any timer.
        set_timeout(move || self.slid.set_value(false), Duration::ZERO);
        opened
    }

    /// Forgets the finger of `event`, which the browser took for itself.
    fn cancel(self, event: &ev::PointerEvent) {
        let before = self.swipe.get_value();
        self.swipe.update_value(|swipe| swipe.cancel(event.pointer_id()));
        if matches!(before, Swipe::Sliding { .. }) && self.swipe.get_value() == Swipe::Idle {
            self.slid.set_value(false);
            if let Some(page) = self.page.get_untracked() {
                glide(&page, before.offset());
            }
        }
    }

    /// Keeps the click that ends a swipe from what lies under it.
    fn click(self, event: &ev::MouseEvent) {
        if self.slid.get_value() {
            event.prevent_default();
            event.stop_propagation();
        }
    }
}

/// Shows the children as the page of the open `phase`. A finger drags it and
/// opens the phase lying that way, as the arrow keys do.
#[component]
pub fn PhasePager<Phase>(
    /// What tells the open phase from the others.
    phase: Signal<Phase>,
    /// The ways a phase lies from the open one.
    #[prop(into)]
    neighbours: Signal<Neighbours>,
    /// Called to open the phase lying that way.
    #[prop(into)]
    on_open: Callback<Way>,
    /// The page.
    children: Children,
) -> impl IntoView
where
    Phase: Clone + PartialEq + Send + Sync + 'static,
{
    let page = NodeRef::<Div>::new();
    let shown = StoredValue::new(phase.get_untracked());
    let grip = Grip {
        page,
        neighbours,
        swipe: StoredValue::new(Swipe::Idle),
        slid: StoredValue::new(false),
    };

    // Opens the phase lying `way`, its page gliding in after the one that
    // left at `offset`.
    let open = move |way: Way, offset: (f64, f64)| {
        on_open.run(way);
        let Some(page) = page.get_untracked() else { return };
        let now = phase.get_untracked();
        if shown.with_value(|shown| *shown == now) {
            return glide(&page, offset);
        }
        shown.set_value(now);
        let (width, height) = (f64::from(page.offset_width()), f64::from(page.offset_height()));
        let (x, y) = offset;
        glide(
            &page,
            match way {
                Way::Previous => (x - width, 0.0),
                Way::Next => (x + width, 0.0),
                Way::Above => (0.0, y - height),
                Way::Below => (0.0, y + height),
            },
        );
    };

    Effect::new(move |_| {
        let now = phase.get();
        if shown.with_value(|shown| *shown != now) {
            shown.set_value(now);
            grip.swipe.set_value(Swipe::Idle);
            if let Some(page) = page.get_untracked() {
                place(&page, (0.0, 0.0));
            }
        }
    });

    Effect::new(move |_| {
        let listener = window_event_listener(ev::keydown, move |event| {
            let modified =
                event.ctrl_key() || event.alt_key() || event.meta_key() || event.shift_key();
            if modified || event.default_prevented() || in_field(event.target()) {
                return;
            }
            if let Some(way) = grip.swipe.get_value().key(&event.key(), neighbours.get_untracked())
            {
                event.prevent_default();
                open(way, (0.0, 0.0));
            }
        });
        on_cleanup(move || listener.remove());
    });

    // The browser keeps scrolling the page where no lane lies above or below.
    let touch = move || {
        let Neighbours { above, below, .. } = neighbours.get();
        if above || below { "none" } else { "pan-y" }
    };

    view! {
        <div class="overflow-hidden">
            <div
                node_ref=page
                class="transition-transform duration-300 motion-reduce:transition-none"
                style:touch-action=touch
                on:pointerdown=move |event| grip.press(&event)
                on:pointermove=move |event| grip.drag(&event)
                on:pointerup=move |event| {
                    if let Some((way, offset)) = grip.lift(&event) {
                        open(way, offset);
                    }
                }
                on:pointercancel=move |event| grip.cancel(&event)
                on:click:capture=move |event| grip.click(&event)
            >
                {children()}
            </div>
        </div>
    }
}
