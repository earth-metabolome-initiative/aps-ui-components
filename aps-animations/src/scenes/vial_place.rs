//! The scene of a vial set in the holder.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
};

use super::{
    ARRIVE, FRAME, GLIDE, GRAVITY, SWAY,
    record::{Cell, Content, Holder, Seat, VialBox},
    scanner::{self, Scanner},
    sized,
};

/// Where the open vial box stands, two frames to the left of the holder.
const BOX: [f64; 2] = [-520.0, 0.0];
/// Where the holder stands.
const HOLDER: [f64; 2] = [0.0, 18.0];
/// Where a vial lies in the first cell of the box, seen from above.
const CELL: [f64; 2] = [BOX[0] + 39.0, BOX[1] + 40.0];
/// Where the middle of the cap of the vial stands a frame to the left of the
/// holder, seen from its side.
const SHOWN: [f64; 2] = [-140.0, 54.0];
/// The first place of the holder.
const GIVEN: [f64; 2] = [HOLDER[0] + 39.0, HOLDER[1] + 65.0];
/// Units from a vial to the next, across and down, in the box and in the
/// holder seen from above.
const PITCH: [f64; 2] = [22.0, 22.0];
/// The scanner of a tube on the code of the vial seen from its side.
const SCANNER: Scanner = scanner::TUBE.shifted([-260.0, 52.0]);
/// The size of the vial seen from above once out of its cell, against its
/// size in it.
const LIFTED: f64 = 1.5;
/// The size of the vial seen from above as near as it shows from its side,
/// against its size in its cell.
const NEAR: f64 = 5.0;
/// The size of the mark at the height of its beat, against its drawing.
const BEAT: f64 = 1.3;
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 24.0], 0.75);

/// A vial on its way from its cell of the vial box to its place of the
/// holder.
#[derive(Clone, Copy, Debug)]
pub struct Carried {
    /// The cell the vial leaves.
    pub from: Cell,
    /// The place the vial is given.
    pub to: Seat,
    /// What the vial holds.
    pub content: Content,
}

/// Adds the step that carries the vial seen from above from `way[0]` to
/// `way[1]` between the seconds `span.0` and `span.1`, while it goes from the
/// size `sizes[0]` to the size `sizes[1]`.
fn carried(
    scene: SceneBuilder<'_>,
    span: (f64, f64),
    way: [[f64; 2]; 2],
    sizes: [f64; 2],
) -> SceneBuilder<'_> {
    let [from, to] = way;
    let grows = sizes[1] / sizes[0];
    scene.step(
        "tween",
        &["cap"],
        span.0,
        span.1,
        Params::new()
            .with("translate", [to[0] - from[0], to[1] - from[1]])
            .with("scale", [grows, grows])
            .with("easing", GLIDE),
    )
}

/// Composes the scene of a vial set in the holder. The camera opens on the
/// vial box seen from above, with the vials of `boxed` in their cells. The
/// vial of `vial` lifts out of its cell and comes near while the camera
/// travels with it, and flips from its cap to its side. The scanner reads its
/// code. The vial flips back to its cap, the camera travels on to the holder
/// with the vials of `held`, where a mark shows the place the vial is given,
/// and the vial follows, comes down into that place and the check confirms.
///
/// `boxed` holds the vials that stay in the box and `held` the vials set in
/// the holder before this one. A vial shows as `boxed-` or `held-` and the
/// name of its place.
///
/// The registry holds the standard animations of `svgoat`, the animation
/// `flip` of the crate and the drawings `vial-box-empty`, `vial-holder`,
/// `place-mark`, `aliquot-vial`, `vial-top`, `scan-bracket`, `scan-line` and
/// `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn vial_place(
    registry: &Registry,
    theme: &Theme,
    boxed: &VialBox,
    held: &Holder,
    vial: Carried,
) -> Result<Built<StandardScene>, BuildError> {
    let (cell, given) = (vial.from.stands(CELL, PITCH), vial.to.stands(GIVEN, PITCH));
    let role = vial.content.role();
    let scene =
        SceneBuilder::new("vial-place", FRAME, Duration::from_millis(6250), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .camera("box", 1.0)
            .instance("box", "vial-box-empty", BOX);
    let scene = boxed.vials().fold(scene, |scene, (place, content)| {
        scene.instance_spec(
            InstanceSpec::new(
                format!("boxed-{}", place.name()),
                "vial-top",
                place.stands(CELL, PITCH),
            )
            .role(content.role()),
        )
    });
    let scene = held.vials().fold(
        scene.instance("holder", "vial-holder", HOLDER),
        |scene, (place, content)| {
            scene.instance_spec(
                InstanceSpec::new(
                    format!("held-{}", place.name()),
                    "vial-top",
                    place.stands(GIVEN, PITCH),
                )
                .role(content.role()),
            )
        },
    );
    let scene = scene
        .instance_spec(InstanceSpec::new("mark", "place-mark", given).role(role))
        .instance_spec(
            InstanceSpec::new("vial", "aliquot-vial", SHOWN)
                .role(role)
                .part_role("extract", vial.content.held()),
        );
    let scene = SCANNER
        .placed(scene)
        .instance_spec(InstanceSpec::new("cap", "vial-top", cell).role(role))
        .instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1));
    let scene = sized(scene, "cap", (0.4, 0.65), [1.0, LIFTED], ARRIVE).step(
        "camera",
        &["vial"],
        0.7,
        1.4,
        Params::new().with("easing", GLIDE),
    );
    let scene = carried(scene, (0.7, 1.4), [cell, SHOWN], [LIFTED, NEAR]).step(
        "flip",
        &["cap", "vial"],
        1.45,
        1.75,
        Params::new(),
    );
    let scene = SCANNER
        .reads(scene, 1.8, 3.25)
        .step("flip", &["vial", "cap"], 3.3, 3.6, Params::new())
        .step("camera", &["holder"], 3.65, 4.35, Params::new().with("easing", GLIDE))
        .step("pop", &["mark"], 3.95, 4.27, Params::new());
    let scene = sized(scene, "mark", (4.27, 4.45), [1.0, BEAT], SWAY);
    let scene = sized(scene, "mark", (4.45, 4.65), [BEAT, 1.0], SWAY);
    let scene = carried(scene, (4.0, 4.85), [SHOWN, given], [NEAR, LIFTED]);
    sized(scene, "cap", (4.9, 5.15), [LIFTED, 1.0], GRAVITY)
        .step("pop", &["check"], 5.25, 5.57, Params::new())
        .build()
}
