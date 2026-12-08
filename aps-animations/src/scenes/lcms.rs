//! What the scenes of the LC-MS system share, the chromatograph beside the
//! mass spectrometer, the solvent bottles on it, the vials its sampler holds
//! and the arm over them.

use svgoat::{InstanceSpec, Params, SceneBuilder, state::PartState};

use super::{
    GLIDE,
    record::{Holder, Seat},
};

/// Where the chromatograph stands beside the mass spectrometer.
const CHROMATOGRAPH: [f64; 2] = [16.0, 58.0];
/// Where the mass spectrometer stands.
const SPECTROMETER: [f64; 2] = [122.0, 120.0];
/// Units further right the chromatograph stands alone, which leaves room for
/// its open door.
const ROOM: f64 = 40.0;
/// Units from a column of the holder to the next, and from a row to the next,
/// as the sampler shows it.
const PITCH: [f64; 2] = [6.0, 5.2];
/// Units the needle slides out of its shaft into a vial.
const REACH: f64 = 9.0;
/// Units the inside of a solvent bottle is deep.
const DEEP: f64 = 19.0;
/// Units of solvent in each bottle on the chromatograph, from the left.
const SOLVENTS: [f64; 4] = [9.0, 13.0, 6.0, 11.0];

/// Returns the chromatograph `chromatograph` at `place` with the vials of
/// `held` in its sampler, each in the colour of what it holds, and its arm at
/// rest over the first place.
fn stocked(place: [f64; 2], held: &Holder) -> InstanceSpec {
    Seat::every().fold(
        InstanceSpec::new("chromatograph", "liquid-chromatograph-rows", place),
        |chromatograph, seat| {
            let vial = format!("vial-{}", seat.name());
            match held.at(seat) {
                Some(content) => chromatograph.part_role(vial, content.role()),
                None => {
                    chromatograph.part(vial, PartState { opacity: 0.0, ..PartState::default() })
                }
            }
        },
    )
}

/// Returns the chromatograph `chromatograph` where it stands beside the mass
/// spectrometer, with the vials of `held` in its sampler.
pub(super) fn chromatograph(held: &Holder) -> InstanceSpec {
    stocked(CHROMATOGRAPH, held)
}

/// Returns the chromatograph `chromatograph` where it stands alone, with the
/// vials of `held` in its sampler.
pub(super) fn alone(held: &Holder) -> InstanceSpec {
    stocked([CHROMATOGRAPH[0] + ROOM, CHROMATOGRAPH[1]], held)
}

/// Adds `chromatograph` and the solvent bottles `bottle-1` to `bottle-4` that
/// stand on it and go where it goes, each with its solvent.
pub(super) fn stood(scene: SceneBuilder<'_>, chromatograph: InstanceSpec) -> SceneBuilder<'_> {
    SOLVENTS.into_iter().zip(1..).fold(
        scene.instance_spec(chromatograph),
        |scene, (solvent, number): (f64, u8)| {
            let bottle = format!("bottle-{number}");
            scene.instance_spec(
                InstanceSpec::new(bottle.clone(), "solvent-bottle", [0.0; 2])
                    .attach("chromatograph", bottle)
                    .part("liquid", PartState { scale_y: solvent / DEEP, ..PartState::default() }),
            )
        },
    )
}

/// Adds `chromatograph` under its solvent bottles and the mass spectrometer
/// `spectrometer` beside it.
pub(super) fn paired(scene: SceneBuilder<'_>, chromatograph: InstanceSpec) -> SceneBuilder<'_> {
    stood(scene, chromatograph).instance("spectrometer", "mass-spectrometer", SPECTROMETER)
}

/// Adds the steps that take the arm of `chromatograph` from over `from` to
/// over `to` between the seconds `span.0` and `span.1`. The bar comes down or
/// goes up to the row and the arm slides along it to the column.
pub(super) fn reaches(
    scene: SceneBuilder<'_>,
    span: (f64, f64),
    from: Seat,
    to: Seat,
) -> SceneBuilder<'_> {
    let ([across, down], [left, top]) = (to.stands([0.0; 2], PITCH), from.stands([0.0; 2], PITCH));
    [("bar", [0.0, down - top]), ("arm", [across - left, 0.0])].into_iter().fold(
        scene,
        |scene, (part, way)| {
            scene.step(
                "tween",
                &["chromatograph"],
                span.0,
                span.1,
                Params::new().with("part", part).with("translate", way).with("easing", GLIDE),
            )
        },
    )
}

/// Adds the steps by which the needle of `chromatograph` slides out of its
/// shaft into the vial under it between the seconds `dips.0` and `dips.1`,
/// and back between the seconds `leaves.0` and `leaves.1`.
pub(super) fn dips(
    scene: SceneBuilder<'_>,
    dips: (f64, f64),
    leaves: (f64, f64),
) -> SceneBuilder<'_> {
    [(dips, REACH), (leaves, -REACH)].into_iter().fold(scene, |scene, (span, way)| {
        scene.step(
            "tween",
            &["chromatograph"],
            span.0,
            span.1,
            Params::new()
                .with("part", "needle")
                .with("translate", [0.0, way])
                .with("easing", GLIDE),
        )
    })
}
