//! The scene of the tube and scan.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{ARRIVE, CAP_AWAY, CAP_OVER, CAP_TWIST, FRAME, GLIDE, TUBE_MOUTH, scanner::Framing};

/// Units from where the packet waits above the tube down to where it rests in
/// it.
const FALL: f64 = 160.0;

/// Composes the scene of the tube and scan. The camera opens on the packet
/// above the tube and travels down with it, the packet drops in, the cap
/// swings over the mouth and is screwed on, the scanner reads the code and the
/// check confirms it.
///
/// The registry holds the standard animations of `svgoat` and the drawings
/// `tube`, `packet`, `vented-cap`, `scan-bracket`, `scan-line` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn tube_scan(registry: &Registry, theme: &Theme) -> Result<Built<StandardScene>, BuildError> {
    let framing = Framing::WHOLE;
    let scene = SceneBuilder::new("tube-scan", FRAME, Duration::from_millis(5220), registry, theme)
        .seam(Duration::ZERO, Duration::from_millis(200))
        .camera("packet", 1.0)
        .instance_spec(
            InstanceSpec::new("tube", "tube", TUBE_MOUTH).role("second").strokes_follow_size(),
        )
        .instance_spec(
            InstanceSpec::new("packet", "packet", [0.0, -FALL]).inside("tube").role("accent"),
        )
        .instance_spec(
            InstanceSpec::new("cap", "vented-cap", TUBE_MOUTH)
                .role("second")
                .strokes_follow_size()
                .pose(PartState {
                    translate_x: CAP_AWAY.0[0],
                    translate_y: CAP_AWAY.0[1],
                    rotate: CAP_AWAY.1,
                    ..PartState::default()
                }),
        );
    let scene = framing
        .placed(scene)
        .step(
            "drop-in",
            &["packet", "tube"],
            0.5,
            1.65,
            Params::new().with("fall", FALL).with("part", "body"),
        )
        .step("camera", &["tube"], 0.75, 1.35, Params::new().with("easing", GLIDE))
        .step("fade", &["cap"], 1.6, 1.7, Params::new().with("to", 1.0).with("easing", "linear"))
        .step(
            "tween",
            &["cap"],
            1.7,
            2.1,
            Params::new()
                .with("translate", [CAP_OVER[0] - CAP_AWAY.0[0], 0.0])
                .with("easing", GLIDE),
        )
        .step(
            "tween",
            &["cap"],
            1.7,
            2.1,
            Params::new()
                .with("translate", [0.0, CAP_OVER[1] - CAP_AWAY.0[1]])
                .with("easing", ARRIVE),
        )
        .step(
            "tween",
            &["cap"],
            2.1,
            2.35,
            Params::new().with("rotate", -CAP_AWAY.1).with("easing", GLIDE),
        )
        .step("cap-on", &["cap"], 2.1, 2.8, Params::new().with("turns", CAP_TWIST));
    framing.confirms(scene).build()
}
