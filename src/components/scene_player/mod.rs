//! An animated scene of a procedure.

use std::sync::atomic::{AtomicUsize, Ordering};

use leptos::{html, logging, prelude::*, wasm_bindgen::JsCast, web_sys::SvgsvgElement};

use crate::scenes::Shown;

/// The players made, which numbers the names each puts in the page.
static PLAYERS: AtomicUsize = AtomicUsize::new(0);

/// A scene playing in a loop, filling the width of the element around it. A
/// tap pauses it and another resumes it. The icon of the step shows in place of
/// a scene that cannot be shown, and the log says why. It also shows while the
/// scene is being made, with words that say so.
///
/// The scene stands still where the system asks for reduced motion.
#[component]
pub fn ScenePlayer(
    /// The scene, as [`Scenes`](crate::scenes::Scenes) returns it.
    #[prop(into)]
    scene: Signal<Shown>,
    /// What the scene shows, for a screen reader.
    #[prop(into)]
    name: Signal<String>,
    /// The icon of the kind of the step.
    #[prop(into)]
    icon: ViewFn,
) -> impl IntoView {
    // The names in an SVG hold for the whole page, so those of two players
    // showing one scene have to differ.
    let prefix = format!("scene{}-", PLAYERS.fetch_add(1, Ordering::Relaxed));
    let paused = RwSignal::new(false);
    let drawing = NodeRef::<html::Span>::new();

    Effect::new(move || {
        if let Err(error) = scene.get()
            && !error.is_pending()
        {
            logging::error!("{} shows its icon, {error}", name.get_untracked());
        }
    });
    // The style sheet stops what moves by CSS. Lines that change their shape
    // move by SMIL, which only the SVG element stops.
    Effect::new(move || {
        scene.track();
        let paused = paused.get();
        let svg = drawing.get().and_then(|drawing| drawing.query_selector("svg").ok().flatten());
        let Some(svg) = svg.and_then(|svg| svg.dyn_into::<SvgsvgElement>().ok()) else {
            return;
        };
        if paused {
            svg.pause_animations();
        } else {
            svg.unpause_animations();
        }
    });

    move || {
        let svg = match scene.get() {
            Ok(scene) => scene.with_prefix(&prefix),
            Err(error) => {
                let words = error.is_pending().then(|| {
                    view! { <p class="text-sm text-muted">"Preparing the animation"</p> }
                });
                return view! {
                    <div class="flex aspect-square w-full flex-col items-center justify-center gap-2">
                        <div role="img" aria-label=name class="flex">{icon.run()}</div>
                        {words}
                    </div>
                }
                .into_any();
            }
        };
        view! {
            <button
                type="button"
                class="scene relative block w-full"
                class:scene-paused=paused
                aria-label=move || {
                    format!("{} the animation, {}", if paused.get() { "Resume" } else { "Pause" }, name.get())
                }
                on:click=move |_| paused.update(|paused| *paused = !*paused)
            >
                <span node_ref=drawing aria-hidden="true" class="block [&_svg]:block [&_svg]:w-full" inner_html=svg></span>
                <Show when=move || paused.get()>
                    <span aria-hidden="true" class="absolute bottom-2 left-2 inline-flex size-10 items-center justify-center rounded-full border border-border bg-surface text-text">
                        <svg viewBox="0 0 24 24" class="size-6" fill="currentColor"><path d="M8 5v14l11-7z" /></svg>
                    </span>
                </Show>
            </button>
        }
        .into_any()
    }
}
