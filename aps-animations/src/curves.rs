//! The curves of progress the motions share, each named after the way a thing
//! moves on it.

use core::fmt;

use svgoat::Easing;

/// A cubic Bézier curve of progress, by the coordinates of its two control
/// points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Curve(f32, f32, f32, f32);

impl Curve {
    /// The curve as the easing of a key.
    #[must_use]
    pub const fn easing(self) -> Easing {
        Easing::CubicBezier(self.0, self.1, self.2, self.3)
    }
}

/// Writes the curve the way the `easing` parameter of a step reads it.
impl fmt::Display for Curve {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(first_x, first_y, second_x, second_y) = self;
        write!(formatter, "bezier({first_x},{first_y},{second_x},{second_y})")
    }
}

/// A thing carried from one place to another, which speeds up and slows down
/// alike.
pub const GLIDE: Curve = Curve(0.65, 0.0, 0.35, 1.0);

/// A thing that leaves fast and lands softly.
pub const ARRIVE: Curve = Curve(0.22, 1.0, 0.36, 1.0);

/// A thing that swings and comes back.
pub const SWAY: Curve = Curve(0.37, 0.0, 0.63, 1.0);

/// A thing that falls.
pub const GRAVITY: Curve = Curve(0.333, 0.0, 0.667, 0.333);
