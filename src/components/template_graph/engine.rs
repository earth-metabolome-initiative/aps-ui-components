//! ELK running in the page: the `ELK` constructor `elk.bundled.js` defines,
//! which the host loads beside the wasm.
//! Outside a browser there is no engine, so a layout stays pending.

use super::elk::{GraphLayout, GraphRequest, LayoutError};

/// How long ELK may take to lay out one graph.
#[cfg_attr(not(target_arch = "wasm32"), expect(dead_code, reason = "only the browser runs ELK"))]
const LAYOUT_WITHIN_SECONDS: u64 = 10;

/// The layout ELK answers for `request`, within [`LAYOUT_WITHIN_SECONDS`].
///
/// # Errors
///
/// [`LayoutError::MissingEngine`] when the page lacks `elk.bundled.js`,
/// [`LayoutError::Timeout`] past the bound, and the errors of ELK and of
/// [`GraphRequest::layout`].
#[cfg(target_arch = "wasm32")]
pub(super) async fn layout(request: GraphRequest) -> Result<GraphLayout, LayoutError> {
    use js_sys::{JSON, Promise, Reflect};
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};
    use wasm_bindgen_futures::JsFuture;

    let constructor = Reflect::get(&js_sys::global(), &JsValue::from_str("ELK"))
        .ok()
        .and_then(|value| value.dyn_into::<js_sys::Function>().ok())
        .ok_or(LayoutError::MissingEngine)?;
    let engine = Reflect::construct(&constructor, &js_sys::Array::new())
        .map_err(|error| LayoutError::Engine(describe(&error)))?;
    let graph =
        JSON::parse(&request.json()).map_err(|error| LayoutError::Engine(describe(&error)))?;
    let method = Reflect::get(&engine, &JsValue::from_str("layout"))
        .ok()
        .and_then(|value| value.dyn_into::<js_sys::Function>().ok())
        .ok_or(LayoutError::MissingEngine)?;
    let answer: Promise = method
        .call1(&engine, &graph)
        .and_then(JsCast::dyn_into)
        .map_err(|error| LayoutError::Engine(describe(&error)))?;
    let window = web_sys::window().ok_or(LayoutError::MissingEngine)?;
    let mut timer = None;
    let deadline = Promise::new(&mut |_, reject| {
        let expired = Closure::once_into_js(move || {
            reject.call1(&JsValue::NULL, &JsValue::from_str(TIMEOUT)).ok();
        });
        timer = window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                expired.unchecked_ref(),
                i32::try_from(LAYOUT_WITHIN_SECONDS * 1000).unwrap_or(i32::MAX),
            )
            .ok();
    });
    let race = Promise::race(&js_sys::Array::of2(&answer, &deadline));
    let settled = JsFuture::from(race).await;
    if let Some(timer) = timer {
        window.clear_timeout_with_handle(timer);
    }
    let laid_out = settled.map_err(|error| {
        if error.as_string().as_deref() == Some(TIMEOUT) {
            LayoutError::Timeout(LAYOUT_WITHIN_SECONDS)
        } else {
            LayoutError::Engine(describe(&error))
        }
    })?;
    let text = JSON::stringify(&laid_out)
        .map_err(|error| LayoutError::Answer(describe(&error)))?
        .as_string()
        .unwrap_or_default();
    request.layout(&text)
}

/// The rejection reason of the timer racing ELK.
#[cfg(target_arch = "wasm32")]
const TIMEOUT: &str = "template graph layout timed out";

/// The message of a JavaScript error or value.
#[cfg(target_arch = "wasm32")]
fn describe(error: &wasm_bindgen::JsValue) -> String {
    js_sys::Reflect::get(error, &wasm_bindgen::JsValue::from_str("message"))
        .ok()
        .and_then(|message| message.as_string())
        .or_else(|| error.as_string())
        .unwrap_or_else(|| format!("{error:?}"))
}

/// Outside a browser no engine runs, so the layout never resolves and the
/// graph shows its pending state, as server rendering does.
#[cfg(not(target_arch = "wasm32"))]
pub(super) async fn layout(request: GraphRequest) -> Result<GraphLayout, LayoutError> {
    let _ = request;
    std::future::pending().await
}

/// The width of the browser's viewport in CSS px, none outside a browser.
#[must_use]
pub(super) fn viewport_width() -> Option<f64> {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|window| window.inner_width().ok())
            .and_then(|width| width.as_f64())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// Keeps `width` at the viewport's width as the browser window resizes,
/// until the reactive owner calling it is cleaned up.
pub(super) fn watch_viewport(width: leptos::prelude::RwSignal<Option<f64>>) {
    #[cfg(target_arch = "wasm32")]
    {
        use leptos::prelude::{Set, on_cleanup, window_event_listener};
        let listener =
            window_event_listener(leptos::ev::resize, move |_| width.set(viewport_width()));
        on_cleanup(move || listener.remove());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = width;
    }
}
