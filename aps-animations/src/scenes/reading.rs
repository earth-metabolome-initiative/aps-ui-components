//! The readings on the displays of the instruments, cut sign by sign.

use core::fmt::Display;

use svgoat::{InstanceSpec, SceneBuilder};

use super::Stage;

/// The drawing that holds the signs of a reading, placed and grown about its
/// origin.
const HOLDER: &str = "reading";

/// Returns the drawing of `sign`.
fn drawing(sign: char) -> String {
    match sign {
        '−' => "sign-minus".to_owned(),
        '°' => "sign-degree".to_owned(),
        other => format!("sign-{other}"),
    }
}

/// Adds the reading `id` of `shown`, its top left corner at `anchor` of the
/// instance `on`, which grows about its middle. Each sign is an instance
/// `{id}-{index}` and starts where the sign before it says the next one does.
/// A sign the stage lacks takes no room, and the build names it.
pub(super) fn read_out<'a>(
    scene: SceneBuilder<'a>,
    id: &str,
    shown: impl Display,
    (on, anchor): (&str, &str),
    stage: Stage<'_>,
) -> SceneBuilder<'a> {
    let signs: Vec<(String, f64, [f64; 2])> = shown
        .to_string()
        .chars()
        .map(|sign| {
            let name = drawing(sign);
            let (advance, size) = stage.registry.asset(&name).map_or((0.0, [0.0, 0.0]), |asset| {
                let info = asset.info();
                let next = info.anchors.get("next").map_or(info.view_box.width, |next| next.x);
                (next, [info.view_box.width, info.view_box.height])
            });
            (name, advance, size)
        })
        .collect();
    let mut left = 0.0;
    let lefts: Vec<f64> = signs
        .iter()
        .map(|(_, advance, _)| {
            let starts = left;
            left += advance;
            starts
        })
        .collect();
    let width = signs.last().map_or(0.0, |(_, advance, [wide, _])| left - advance + wide);
    let height = signs.iter().map(|(.., [_, tall])| *tall).fold(0.0, f64::max);
    let middle = [width / 2.0, height / 2.0];
    let mut scene = scene.instance_spec(InstanceSpec::scene(id, HOLDER, middle).attach(on, anchor));
    for (index, ((name, ..), left)) in signs.into_iter().zip(lefts).enumerate() {
        scene = scene.instance_spec(
            InstanceSpec::scene(format!("{id}-{index}"), name, [left - middle[0], -middle[1]])
                .attach(id, "origin"),
        );
    }
    scene
}
