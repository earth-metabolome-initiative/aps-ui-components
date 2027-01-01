//! The colors of the roles the scenes paint.

use std::{collections::BTreeMap, sync::LazyLock};

use svgoat::{Theme, ThemeSpec, color::Color, theme::Role};

/// The least CIEDE2000 difference between two roles, under every vision
/// `svgoat` simulates.
const MIN_DELTA_E: f64 = 8.0;

/// The roles in the light scheme of the app.
const ROLES: [(&str, [u8; 3]); 10] = [
    ("ink", [0x0F, 0x17, 0x2B]),
    ("paper", [0xFF, 0xFF, 0xFF]),
    ("sample", [0x00, 0x99, 0x66]),
    ("accent", [0x00, 0x84, 0xD1]),
    ("second", [0x6E, 0x37, 0xD2]),
    ("third", [0x00, 0x6A, 0x7D]),
    ("bloom", [0xEB, 0xB5, 0x00]),
    ("berry", [0xA6, 0x00, 0x4C]),
    ("bark", [0xA8, 0x6A, 0x2C]),
    ("record", [0xFB, 0x4C, 0x62]),
];

/// The theme of [`ROLES`].
static THEME: LazyLock<Theme> = LazyLock::new(|| {
    let roles = ROLES.into_iter().map(|(name, [r, g, b])| {
        (name.to_owned(), Role { color: Color { r, g, b }, pattern: None })
    });
    let spec = ThemeSpec { min_delta_e: MIN_DELTA_E, roles: roles.collect::<BTreeMap<_, _>>() };
    Theme::new(spec).expect("The roles are apart under every vision.")
});

/// Returns the colors a scene is composed with, those of the light scheme.
///
/// A rendered scene paints each role with the custom property `--svgoat-ROLE`
/// of the page and falls back to these, so a page recolors it by defining them.
#[must_use]
pub fn theme() -> &'static Theme {
    &THEME
}
