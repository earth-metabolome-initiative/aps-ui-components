//! The scenes of the procedures, each composed from the drawings and the
//! animations of a registry.

mod detail_photo;
mod ecosystem_photo;
mod photograph;
mod plant;
mod sample_photo;
mod tube_scan;

use svgoat::Rect;

pub use self::{
    detail_photo::detail_photo_flower,
    ecosystem_photo::ecosystem_photo,
    sample_photo::{labelled_sample_photo, sample_photo},
    tube_scan::tube_scan,
};

/// The frame of every scene.
const FRAME: Rect = Rect::new(0.0, 0.0, 240.0, 240.0);
