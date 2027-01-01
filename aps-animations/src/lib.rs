#![doc = include_str!("../README.md")]

mod curves;
pub mod displays;
mod drawings;
pub mod habitat;
pub mod models;
pub mod motions;
mod orbit;
pub mod playlists;
pub mod scenes;
mod theme;

use svgoat::Registry;
pub use theme::theme;

/// Registers the animations of the crate, the life of [`habitat`], the
/// [`motions`] the scenes share and the camera that goes round a plant, and
/// the drawings of the scenes that stand for no asset of the procedure, such
/// as the check and a grain of powder.
pub fn register(registry: &mut Registry) {
    habitat::register(registry);
    motions::register(registry);
    orbit::register(registry);
    drawings::register(registry);
}
