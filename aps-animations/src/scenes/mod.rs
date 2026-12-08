//! The scenes of the procedures, each composed from the drawings and the
//! animations of a registry.

mod blade_clean;
mod box_freeze;
mod box_preserve;
mod box_retrieve;
mod cold;
mod detail_photo;
mod dry_ice;
mod ecosystem_photo;
mod freezer;
mod label_photo;
mod leaf_cut;
mod leaf_wrap;
mod photograph;
mod plant;
mod sample_photo;
mod scanner;
mod tube_retrieve;
mod tube_scan;

use svgoat::Rect;

pub use self::{
    blade_clean::blade_clean,
    box_freeze::box_freeze,
    box_preserve::box_preserve,
    box_retrieve::box_retrieve,
    detail_photo::{
        detail_photo_flower, detail_photo_herbivory, detail_photo_leaf, detail_photo_refuge,
    },
    ecosystem_photo::ecosystem_photo,
    label_photo::label_photo,
    leaf_cut::leaf_cut_scalpel,
    leaf_wrap::leaf_wrap,
    sample_photo::{labelled_sample_photo, sample_photo},
    tube_retrieve::tube_retrieve,
    tube_scan::tube_scan,
};

/// The frame of every scene.
const FRAME: Rect = Rect::new(0.0, 0.0, 240.0, 240.0);

/// The curve of a thing that leaves fast and lands softly, the way the `easing`
/// parameter of a step reads it.
const ARRIVE: &str = "bezier(0.22,1,0.36,1)";

/// The curve of a thing carried from one place to another, which speeds up and
/// slows down alike, the way the `easing` parameter of a step reads it.
const GLIDE: &str = "bezier(0.65,0,0.35,1)";

/// The curve of a thing that swings and comes back, the way the `easing`
/// parameter of a step reads it.
const SWAY: &str = "bezier(0.37,0,0.63,1)";

/// The curve of a thing that falls, the way the `easing` parameter of a step
/// reads it.
const GRAVITY: &str = "bezier(0.333,0,0.667,0.333)";
