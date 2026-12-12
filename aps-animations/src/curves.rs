//! The curves of progress the animations of the crate move on, each named
//! after the way a thing moves on it.

use svgoat::{Ease, Easing};

/// A thing that leaves fast and lands softly.
pub(crate) const ARRIVE: Easing = Easing::CubicBezier(0.22, 1.0, 0.36, 1.0);

/// A thing that swings and comes back.
pub(crate) const SWAY: Easing = Easing::CubicBezier(0.37, 0.0, 0.63, 1.0);

/// A thing that falls.
pub(crate) const GRAVITY: Easing = Easing::CubicBezier(0.333, 0.0, 0.667, 0.333);

/// A thing carried from one place to another, which speeds up and slows down
/// alike.
pub(crate) const GLIDE: Easing = Easing::CubicBezier(0.65, 0.0, 0.35, 1.0);

/// A thing that stays as it is and changes at once at the end.
pub(crate) const SWITCH: Easing = Easing::Steps(1);

/// A thing that gathers its speed from rest.
pub(crate) const GATHER: Easing = Easing::Quadratic(Ease::In);

/// A thing that loses its speed and comes to rest.
pub(crate) const SPEND: Easing = Easing::Quadratic(Ease::Out);
