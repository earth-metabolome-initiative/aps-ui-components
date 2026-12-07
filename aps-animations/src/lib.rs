#![doc = include_str!("../README.md")]

mod curves;
pub mod habitat;
pub mod scenes;

use svgoat::Registry;

/// Registers the animations of the crate, which are the life of [`habitat`].
pub fn register(registry: &mut Registry) {
    habitat::register(registry);
}
