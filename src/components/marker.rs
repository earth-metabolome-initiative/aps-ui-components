//! The marker showing who is editing a field. A user shows as a colour and an
//! animal in a round badge, an app as a colour and a tool in a triangular
//! badge, and an app acting for a user as both side by side. Each is hashed
//! from the random low 64 bits of the editor's uuid, since a `UUIDv7`'s high
//! bits are its timestamp, so no table stores it.

mod icons;

pub use icons::{ANIMALS, TOOLS};
use leptos::prelude::*;
use rosetta_uuid::Uuid;

/// A Font Awesome icon, its path drawn on a view box `width` wide and 512
/// high.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Icon {
    /// The icon's Font Awesome name.
    pub name: &'static str,
    /// The width of the icon's view box.
    pub width: u16,
    /// The icon's SVG path.
    pub path: &'static str,
}

/// A colour of the editor palette, the token `--color-editor-<name>` of
/// `style/theme.css`, which an application recolours by redefining it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditorColour {
    /// The colour's position in the palette, naming its theme token.
    pub name: &'static str,
    /// The Tailwind class filling a shape with the colour.
    pub fill: &'static str,
}

/// The editor palette, twelve tokens the theme fills by default with
/// Tailwind hues far enough apart to tell, shaded for light and dark schemes.
pub const EDITOR_COLOURS: [EditorColour; 12] = [
    EditorColour { name: "1", fill: "fill-editor-1" },
    EditorColour { name: "2", fill: "fill-editor-2" },
    EditorColour { name: "3", fill: "fill-editor-3" },
    EditorColour { name: "4", fill: "fill-editor-4" },
    EditorColour { name: "5", fill: "fill-editor-5" },
    EditorColour { name: "6", fill: "fill-editor-6" },
    EditorColour { name: "7", fill: "fill-editor-7" },
    EditorColour { name: "8", fill: "fill-editor-8" },
    EditorColour { name: "9", fill: "fill-editor-9" },
    EditorColour { name: "10", fill: "fill-editor-10" },
    EditorColour { name: "11", fill: "fill-editor-11" },
    EditorColour { name: "12", fill: "fill-editor-12" },
];

/// The colour and icon an editor shows as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Marker {
    /// The badge's colour.
    pub colour: EditorColour,
    /// The icon on the badge.
    pub icon: Icon,
}

impl Marker {
    /// The marker of the user `user`, an animal on a colour.
    #[must_use]
    pub fn user(user: Uuid) -> Self {
        Self::hashed(user, &ANIMALS)
    }

    /// The marker of the app `app`, a tool on a colour.
    #[must_use]
    pub fn app(app: Uuid) -> Self {
        Self::hashed(app, &TOOLS)
    }

    /// The colour and the member of `icons` the low 64 bits of `id` select.
    fn hashed(id: Uuid, icons: &[Icon]) -> Self {
        let (_, random) = id.as_u64_pair();
        let (colour, rest) = pick(random, &EDITOR_COLOURS);
        let (icon, _) = pick(rest, icons);
        Self { colour, icon }
    }
}

/// The member of `items` that `value` selects, and the part of `value` left
/// for further choices.
fn pick<T: Copy>(value: u64, items: &[T]) -> (T, u64) {
    let count = u64::try_from(items.len()).expect("a marker set has fewer than 2^64 members");
    let index = usize::try_from(value % count).expect("an index below a slice's length fits usize");
    (items[index], value / count)
}

/// Who edits a field, by the caller kind of their claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Editor {
    /// A user acting themselves, the `authenticated` caller.
    User(Uuid),
    /// An app acting for a user, the `delegated` caller.
    Delegated {
        /// The user the app acts for.
        user: Uuid,
        /// The acting app.
        app: Uuid,
    },
    /// An app acting on its own, the `bot` and `bot_installation` callers.
    App(Uuid),
}

/// The badges of `editor`, named `name` for assistive technology and as its
/// tooltip, since two editors may share a marker.
#[component]
pub fn EditorMarker(editor: Editor, name: String) -> impl IntoView {
    let badges = match editor {
        Editor::User(user) => vec![badge(Marker::user(user), Shape::Round)],
        Editor::Delegated { user, app } => {
            vec![badge(Marker::user(user), Shape::Round), badge(Marker::app(app), Shape::Triangle)]
        }
        Editor::App(app) => vec![badge(Marker::app(app), Shape::Triangle)],
    };
    view! {
        <span class="inline-flex gap-0.5" role="img" aria-label=name.clone() title=name>
            {badges}
        </span>
    }
}

/// The outline of a badge.
#[derive(Clone, Copy)]
enum Shape {
    /// A user's.
    Round,
    /// An app's.
    Triangle,
}

/// The badge of `marker` in `shape`, 24 units wide, the icon inscribed in the
/// shape.
fn badge(marker: Marker, shape: Shape) -> AnyView {
    let Marker { colour, icon } = marker;
    let view_box = format!("0 0 {} 512", icon.width);
    // The icon's square sits inside the circle, or inside the triangle's
    // inscribed circle, centred at (12, 15.3) with radius 6.7.
    let (outline, name, left, top, size) = match shape {
        Shape::Round => {
            (
                view! { <circle cx="12" cy="12" r="12" class=colour.fill /> }.into_any(),
                "round",
                5,
                5,
                14,
            )
        }
        Shape::Triangle => {
            (
                view! { <polygon points="12,1 23,22 1,22" class=colour.fill /> }.into_any(),
                "triangle",
                7,
                10,
                10,
            )
        }
    };
    view! {
        <svg
            class="size-6"
            viewBox="0 0 24 24"
            data-shape=name
            data-colour=colour.name
            data-icon=icon.name
        >
            {outline}
            <svg x=left y=top width=size height=size viewBox=view_box class="fill-surface">
                <path d=icon.path />
            </svg>
        </svg>
    }
    .into_any()
}
