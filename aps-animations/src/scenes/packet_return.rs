//! The scene of the rest of the dried sample taken back into its tube.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{
    CAP_AWAY, CAP_TWIST, DRAW_BACK, FRAME, GLIDE, SWAY,
    balance::{self, BESIDE, CHECK, LEAN, LOADED, TUBE},
    filter::{self, FOLDS, PACKET, UNFOLDS},
    packet_weigh::{CLEAR, UNSCREWED},
    vial::{self, PIECES},
};

/// How far down the mouth of the filter stands once the packet rests in the
/// tube, as deep as the packet that `packet-weigh` takes out of it.
const SUNK: f64 = 110.825;
/// The curve of a thing that leaves softly and comes fast, `ARRIVE` played
/// backwards, the way the `easing` parameter of a step reads it.
const DEPART: &str = "bezier(0.64,0,0.78,0)";
/// Seconds between which the camera closes in on the open filter.
const CLOSING: (f64, f64) = (0.4, 1.4);
/// Seconds at which the folds of the filter start.
const FOLDING: [f64; 4] = [1.5, 1.95, 2.4, 2.85];
/// Seconds between which the packet draws back and tilts.
const DRAWING: (f64, f64) = (3.45, 3.6);
/// Seconds between which the camera goes back to the tube.
const RETURNING: (f64, f64) = (3.45, 4.15);
/// Seconds between which the packet rises until its foot clears the mouth.
const RISING: (f64, f64) = (3.6, 4.1);
/// Seconds between which the packet travels over the mouth of the tube.
const CROSSING: (f64, f64) = (3.85, 4.5);
/// Seconds between which the packet goes down into the tube.
const SINKING: (f64, f64) = (4.55, 5.0);
/// Seconds at which the cap starts back, has come down to over its seat,
/// stands upright over it and sits on it.
const CAPPING: [f64; 4] = [4.55, 4.75, 4.9, 5.6];
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (5.7, 6.02);

/// Adds the balance with its loaded pan, the open tube, the open filter with
/// the rest of the dried sample, the vial in its rack with the pieces of the
/// fraction, the cap outside the frame where `packet-weigh` sends it and the
/// check, in the order `fraction-weigh` ends with them.
fn staged(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let (away, turned) = CAP_AWAY;
    let scene = balance::level(scene, LOADED).instance_spec(balance::tube()).instance_spec(
        InstanceSpec::new("filter", "folding-filter", UNFOLDS).scale(PACKET).role("accent"),
    );
    let mut scene = vial::hanging(filter::rested(scene), "grinding-vial");
    for piece in &PIECES {
        scene = scene.instance_spec(piece.lying());
    }
    scene
        .instance_spec(balance::cap().pose(PartState {
            translate_x: away[0],
            translate_y: away[1],
            rotate: turned,
            ..PartState::default()
        }))
        .instance_spec(
            InstanceSpec::new("check", "check", [CHECK.0[0] + BESIDE, CHECK.0[1]]).scale(CHECK.1),
        )
}

/// Adds the steps by which the camera closes in on the open filter beside the
/// tube and the filter folds up with the rest into the packet, the wrap of
/// `leaf-wrap`.
fn folded(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let mut scene = scene.step(
        "camera",
        &["between"],
        CLOSING.0,
        CLOSING.1,
        Params::new().with("zoom", 1.0 / PACKET).with("easing", GLIDE),
    );
    for ((shutting, opening), start) in FOLDS.into_iter().zip(FOLDING) {
        scene = filter::folded(scene, shutting, opening, start);
    }
    scene
}

/// Adds the step by which the filter moves as `params` state between the
/// seconds `start` and `end`.
fn carried(scene: SceneBuilder<'_>, (start, end): (f64, f64), params: Params) -> SceneBuilder<'_> {
    scene.step("tween", &["filter"], start, end, params)
}

/// Adds the steps by which the packet draws back and tilts, rises until its
/// foot clears the mouth of the tube and travels over it, leaning into the
/// way, while the camera goes back to the tube. The tube takes the packet
/// in, and it goes down to where it rests.
fn returned(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let (back, tilt) = DRAW_BACK;
    let leans = f64::midpoint(CROSSING.0, CROSSING.1);
    let scene = carried(
        scene,
        DRAWING,
        Params::new().with("translate", [-back, 0.0]).with("rotate", -tilt).with("easing", SWAY),
    )
    .step(
        "camera",
        &["tube"],
        RETURNING.0,
        RETURNING.1,
        Params::new().with("zoom", 1.0).with("easing", GLIDE),
    );
    let scene = carried(
        scene,
        RISING,
        Params::new().with("translate", [0.0, SUNK - CLEAR - UNFOLDS[1]]).with("easing", GLIDE),
    );
    let scene = carried(
        scene,
        CROSSING,
        Params::new().with("translate", [TUBE[0] - UNFOLDS[0] + back, 0.0]).with("easing", GLIDE),
    );
    let scene = carried(
        scene,
        (CROSSING.0, leans),
        Params::new().with("rotate", tilt + LEAN).with("easing", SWAY),
    );
    let scene = carried(
        scene,
        (leans, CROSSING.1),
        Params::new().with("rotate", -LEAN).with("easing", SWAY),
    )
    .step("contain", &["filter", "tube"], CROSSING.1, CROSSING.1, Params::new());
    carried(scene, SINKING, Params::new().with("translate", [0.0, CLEAR]).with("easing", GLIDE))
}

/// Adds the steps by which the cap comes back the way `packet-weigh` sends
/// it away. It comes down to over its seat while it goes back over the tube
/// and turns upright, and `cap-on` screws it on.
fn capped(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [comes, over, upright, seated] = CAPPING;
    let (away, turned) = CAP_AWAY;
    scene
        .step(
            "tween",
            &["cap"],
            comes,
            over,
            Params::new().with("translate", [0.0, -away[1] - UNSCREWED]).with("easing", DEPART),
        )
        .step(
            "tween",
            &["cap"],
            comes,
            upright,
            Params::new()
                .with("translate", [-away[0], 0.0])
                .with("rotate", -turned)
                .with("easing", GLIDE),
        )
        .step("cap-on", &["cap"], upright, seated, Params::new().with("turns", CAP_TWIST))
}

/// Composes the scene of the rest of the dried sample taken back into its
/// tube. The camera opens on the balance as `fraction-weigh` ends and goes
/// back to the open filter beside the tube, where the filter folds up with
/// the rest into the packet. The packet rises clear of the tube and goes down
/// into it while the camera goes back to the tube. The vented cap comes back
/// the way it went and is screwed on, and the check confirms.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `balance-pan`, `balance`,
/// `balance-level`, `balance-wave`, `pan-rack`, `grinding-vial`,
/// `sample-piece-0`, `sample-piece-1`, `sample-piece-2`, `tube`,
/// `folding-filter`, `frame`, `vented-cap` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn packet_return(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    let scene =
        SceneBuilder::new("packet-return", FRAME, Duration::from_millis(6520), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200))
            .camera("balance", 1.0);
    capped(returned(folded(staged(scene))))
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
