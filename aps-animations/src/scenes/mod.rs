//! The scenes of the procedures, each composed from the drawings and the
//! animations of a stage.

mod balance;
mod balls_drop;
mod beads_sonicate;
mod beads_wash;
mod blade_clean;
mod box_freeze;
mod box_preserve;
mod box_retrieve;
mod centrifuge_spin;
mod cold;
mod cut;
mod detail_photo;
mod dosed;
mod dry_ice;
mod dryer;
mod ecosystem_photo;
mod ethanol_dose;
mod extract_store;
mod extract_take;
mod extract_weigh;
mod filter;
mod fraction_weigh;
mod freezer;
mod ground;
mod holder_dock;
mod housing;
mod insect_catch;
mod insect_place;
mod label_photo;
mod lcms;
mod leaf_wrap;
mod packet_return;
mod packet_weigh;
mod photograph;
mod plant;
mod reading;
mod record;
mod sample;
mod sample_photo;
mod scanner;
mod sequence_start;
mod splat;
mod stage;
mod system_scan;
mod tube_dried;
mod tube_dry;
mod tube_retrieve;
mod tube_scan;
mod vial;
mod vial_clamp;
mod vial_grind;
mod vial_place;
mod video;
mod wet_grind;

use svgoat::{InstanceSpec, Light, Params, Rect, SceneBuilder};

pub use self::{
    balls_drop::balls_drop,
    beads_sonicate::beads_sonicate,
    beads_wash::beads_wash,
    blade_clean::blade_clean,
    box_freeze::{box_freeze, vial_box_freeze},
    box_preserve::box_preserve,
    box_retrieve::{box_retrieve, vial_box_retrieve},
    centrifuge_spin::centrifuge_spin,
    cut::{
        bark_cut_gouge, flower_cut_scalpel, fruit_cut_scalpel, fruit_cut_scissors,
        leaf_cut_scalpel, leaf_cut_scissors, root_cut_scalpel, root_cut_scissors,
    },
    detail_photo::{
        detail_photo_flower, detail_photo_herbivory, detail_photo_leaf, detail_photo_refuge,
    },
    ecosystem_photo::ecosystem_photo,
    ethanol_dose::ethanol_dose,
    extract_store::extract_store,
    extract_take::extract_take,
    extract_weigh::extract_weigh,
    fraction_weigh::fraction_weigh,
    holder_dock::holder_dock,
    insect_catch::insect_catch,
    insect_place::insect_place,
    label_photo::label_photo,
    leaf_wrap::leaf_wrap,
    packet_return::packet_return,
    packet_weigh::packet_weigh,
    record::{Cell, Content, Holder, Place, Places, Seat, Solvents, VialBox},
    sample::Sample,
    sample_photo::{labelled_sample_photo, sample_photo},
    sequence_start::{Polarity, sequence_start},
    splat::splat_recording,
    stage::Stage,
    system_scan::system_scan,
    tube_dried::tube_dried,
    tube_dry::tube_dry,
    tube_retrieve::tube_retrieve,
    tube_scan::tube_scan,
    vial_clamp::vial_clamp,
    vial_grind::vial_grind,
    vial_place::{Carried, vial_place},
    video::{sample_video, site_video},
    wet_grind::wet_grind,
};

/// The frame of every scene.
const FRAME: Rect = Rect::new(0.0, 0.0, 240.0, 240.0);

/// The size against its drawing of a tube that stands beside what it goes in.
const TUBE_SHARE: f64 = 0.48;

/// Where the mouth of a tube stands in the frame that shows the tube whole.
const TUBE_MOUTH: [f64; 2] = [120.0, 58.0];

/// Offset from its seat on a tube at which a cap is outside the frame, and the
/// degrees it is turned by there.
const CAP_AWAY: ([f64; 2], f64) = ([95.0, -135.0], -14.0);

/// Offset from its seat on a tube at which a cap hovers.
const CAP_OVER: [f64; 2] = [7.0, -18.0];

/// Turns a cap makes on the thread of a tube, the way from one rib to the
/// second next, which leaves the ribs where they are drawn and slow enough
/// to follow.
const CAP_TWIST: f64 = 0.2;

/// Units a thing held from above draws back by and degrees it tilts by before
/// it is carried.
const DRAW_BACK: (f64, f64) = (4.0, 3.0);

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

/// Returns the daylight of the lab, which comes from the upper left and
/// which the glint of a steel ball faces however the ball rolls.
fn daylight() -> Light {
    Light::distant("daylight", [-3.0, -4.0])
}

/// Returns the second `beat` seconds after `start`, to the thousandth of a
/// second the way a scene file writes it.
fn after(start: f64, beat: f64) -> f64 {
    ((start + beat) * 1000.0).round() / 1000.0
}

/// Adds the step that takes `thing` from the size `sizes[0]` to the size
/// `sizes[1]` between the seconds `span.0` and `span.1`.
fn sized<'a>(
    scene: SceneBuilder<'a>,
    thing: &str,
    span: (f64, f64),
    sizes: [f64; 2],
    easing: &str,
) -> SceneBuilder<'a> {
    let grows = sizes[1] / sizes[0];
    scene.step(
        "tween",
        &[thing],
        span.0,
        span.1,
        Params::new().with("scale", [grows, grows]).with("easing", easing),
    )
}

/// Returns the capped tube `tube` with `sample` in it as the state `holds` of
/// its drawing shows it, at [`TUBE_SHARE`] of its
/// drawing and its middle at `place`, its lines as thin as it is shown small.
fn loaded_tube(sample: Sample, holds: &str, place: [f64; 2]) -> InstanceSpec {
    InstanceSpec::redraw(
        "tube",
        stage::fitted(
            &["container", sample.key()],
            "loaded-tube",
            &["tube", sample.fits()],
            "The tube and what it holds are one drawing.",
        ),
        place,
    )
    .scale(TUBE_SHARE)
    .strokes_follow_size()
    .role("second")
    .state(holds)
    .part_role("packet", "accent")
    .part_role("insect", "ink")
    .part_role("dried-insect", "ink")
}
