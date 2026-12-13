#![doc = include_str!("../README.md")]

mod curves;
pub mod displays;
pub mod habitat;
pub mod motions;
pub mod playlists;
pub mod scenes;

use svgoat::Registry;

/// Registers the animations of the crate, the life of [`habitat`] and the
/// [`motions`] the scenes share.
pub fn register(registry: &mut Registry) {
    habitat::register(registry);
    motions::register(registry);
}
