//! What the scenes of the cold box share, the give of a thing that is struck,
//! the snowflakes and the check.

use svgoat::{InstanceSpec, Params, SceneBuilder};

use super::{ARRIVE, SWAY, after};

/// Seconds a thing takes to give under what strikes it, and to be back.
const GIVING: (f64, f64) = (0.08, 0.4);
/// Second at which the first snowflake appears, seconds from a snowflake to
/// the next and seconds a snowflake drifts for.
const COLD: (f64, f64, f64) = (4.0, 0.15, 1.15);
/// Where the check stands, and its scale.
const CHECK: ([f64; 2], f64) = ([214.0, 40.0], 0.75);
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (4.5, 4.82);

/// A snowflake, by how it drifts.
struct Flake {
    /// Its name in the scene.
    id: &'static str,
    /// Offset it sways to first, and the degrees it is turned by there.
    via: ([f64; 2], f64),
    /// Offset it ends at, and the degrees it is turned by there.
    to: ([f64; 2], f64),
}

/// The snowflakes in the order they appear.
const FLAKES: [Flake; 3] = [
    Flake { id: "flake-0", via: ([3.0, 5.0], 14.0), to: ([-2.0, 11.0], 30.0) },
    Flake { id: "flake-1", via: ([-3.0, 4.0], -12.0), to: ([2.0, 10.0], -28.0) },
    Flake { id: "flake-2", via: ([2.0, 5.0], 12.0), to: ([0.0, 10.0], 26.0) },
];

/// Adds the steps by which each of `things` gives by the offset `by` under
/// what strikes it at the second `struck`, and comes back.
pub(super) fn jolted<'a>(
    mut scene: SceneBuilder<'a>,
    things: &[&str],
    struck: f64,
    by: [f64; 2],
) -> SceneBuilder<'a> {
    for &thing in things {
        scene = jolted_part(scene, thing, "", struck, by);
    }
    scene
}

/// Adds the steps by which the part `part` of `thing`, the whole of it when
/// `part` is empty, gives by the offset `by` under what strikes it at the
/// second `struck`, and comes back.
pub(super) fn jolted_part<'a>(
    scene: SceneBuilder<'a>,
    thing: &str,
    part: &str,
    struck: f64,
    by: [f64; 2],
) -> SceneBuilder<'a> {
    let (given, back) = (struck + GIVING.0, struck + GIVING.1);
    scene
        .step(
            "tween",
            &[thing],
            struck,
            given,
            Params::new().with("part", part).with("translate", by).with("easing", ARRIVE),
        )
        .step(
            "tween",
            &[thing],
            given,
            back,
            Params::new()
                .with("part", part)
                .with("translate", by.map(|offset| -offset))
                .with("easing", SWAY),
        )
}

/// Adds the snowflakes at `places` and the check over what the scene holds.
pub(super) fn flurried(mut scene: SceneBuilder<'_>, places: [[f64; 2]; 3]) -> SceneBuilder<'_> {
    for (flake, place) in FLAKES.iter().zip(places) {
        scene = scene.instance(flake.id, "snowflake", place);
    }
    scene.instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1))
}

/// Adds the steps the scene ends in. The snowflakes appear one after the other
/// and drift down, and the check confirms.
pub(super) fn chilled(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    chilled_after(scene, 0.0)
}

/// Adds the steps of [`chilled`], each `later` seconds after it has them.
pub(super) fn chilled_after(mut scene: SceneBuilder<'_>, later: f64) -> SceneBuilder<'_> {
    let mut start = after(COLD.0, later);
    for Flake { id, via: (via, swirl), to: (to, turn) } in FLAKES {
        scene = scene.step(
            "drift",
            &[id],
            start,
            start + COLD.2,
            Params::new().with("via", via).with("to", to).with("swirl", swirl).with("turn", turn),
        );
        start += COLD.1;
    }
    scene.step(
        "pop",
        &["check"],
        after(CONFIRMING.0, later),
        after(CONFIRMING.1, later),
        Params::new(),
    )
}
