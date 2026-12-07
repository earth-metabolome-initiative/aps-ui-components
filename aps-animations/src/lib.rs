#![doc = include_str!("../README.md")]

mod curves;
pub mod habitat;
pub mod motions;
pub mod scenes;

use svgoat::Registry;

/// Registers the animations of the crate, the motions of [`motions`] and the
/// life of [`habitat`].
pub fn register(registry: &mut Registry) {
    motions::register(registry);
    habitat::register(registry);
}
