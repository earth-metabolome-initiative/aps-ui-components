//! The playlists of the scenes, each scene entered from the one before it.

use core::time::Duration;
use std::sync::Arc;

use svgoat::{
    BuildError, Built, CameraMove, Diagnostic, Dissolve, Easing, Fade, FadeOut, MoveFade,
    MoveFadeOut, Reframe, Registry, Scene, Sequence, SequenceBuilder, StandardScene, Theme,
    sequence::STATE_TOLERANCE, state::CameraState,
};

use crate::{
    curves::{GLIDE, SWAY},
    displays::Displays,
    scenes::{self, Sample},
};

/// What composes a scene.
type Compose<'a> = &'a dyn Fn(&Registry, &Theme) -> Result<Built<StandardScene>, BuildError>;

/// Time the things a scene leaves behind take to fade before the next scene
/// is entered.
const CLEARING: Duration = Duration::from_millis(200);
/// Time the camera takes to travel between two scenes that stand apart.
const TRAVEL: Duration = Duration::from_millis(700);
/// Time of the switch into a scene that shares the frame of the scene before.
const SHARED: Duration = Duration::from_millis(200);
/// Time of the switch into a scene entered on the frame it opens on.
const HELD: Duration = Duration::from_millis(100);

/// Returns the framing of a camera on (`x`, `y`) at the size `zoom`.
const fn framing(x: f64, y: f64, zoom: f64) -> CameraState {
    CameraState { x, y, zoom }
}

/// Returns the names `instances` as a fade names them.
fn named(instances: &[&str]) -> Vec<String> {
    instances.iter().map(|&instance| instance.to_owned()).collect()
}

/// Returns the fade that takes `instances` of a scene away before the next
/// scene is entered.
fn cleared(instances: &[&str]) -> FadeOut {
    FadeOut { instances: named(instances), fade: Fade { duration: CLEARING, easing: SWAY } }
}

/// Returns a fade on the curve `easing` between `start` and `end`
/// milliseconds into the camera move of a join.
const fn span(start: u64, end: u64, easing: Easing) -> MoveFade {
    MoveFade { start: Duration::from_millis(start), end: Duration::from_millis(end), easing }
}

/// Returns the join in which the next scene fades in between `shows.0` and
/// `shows.1` milliseconds into the camera move, on the curve `easing`, and
/// `leaving` of the scene before fade out between `leaves.0` and `leaves.1`.
fn dissolved(shows: (u64, u64), leaving: &[&str], leaves: (u64, u64), easing: &Easing) -> Dissolve {
    Dissolve {
        fade_in: Some(span(shows.0, shows.1, easing.clone())),
        fade_out: vec![MoveFadeOut {
            instances: named(leaving),
            fade: span(leaves.0, leaves.1, easing.clone()),
        }],
    }
}

/// Returns the join into a scene entered on `opens`, the frame it opens on,
/// once the check of the scene before it is gone.
fn entered_on(opens: CameraState) -> Reframe {
    Reframe {
        to: None,
        from: Some(opens),
        camera: CameraMove::new(HELD),
        fade_out: Some(cleared(&["check"])),
        dissolve: Dissolve::default(),
    }
}

/// Returns `builder` with `scene` entered on the frame it opens on. The
/// check `leaves`, the scene before it, ends with is gone first, and a scene
/// that follows one with no check is cut to.
fn held(builder: SequenceBuilder, leaves: &dyn Scene, scene: Arc<dyn Scene>) -> SequenceBuilder {
    if !leaves.exit_state().instances.contains_key("check") {
        return builder.cut(scene);
    }
    let view = scene.view_box();
    let opens = scene.entry_state().camera.unwrap_or(CameraState {
        x: view.x + view.width / 2.0,
        y: view.y + view.height / 2.0,
        zoom: 1.0,
    });
    builder.reframe(scene, entered_on(opens))
}

/// Returns `builder` with what of `sample` goes into the grinding vial and the
/// balls that follow it, each scene from `composed`, and the scene of the
/// balls. An insect goes in whole. Of the parts of a plant a fraction does,
/// and the rest returns to its tube.
fn portioned(
    builder: SequenceBuilder,
    mut composed: impl FnMut(Compose<'_>) -> Result<Arc<dyn Scene>, BuildError>,
    sample: Sample,
) -> Result<(SequenceBuilder, Arc<dyn Scene>), BuildError> {
    let builder = match sample {
        Sample::Insect => {
            builder
                .reframe(composed(&scenes::insect_place)?, entered_on(framing(120.0, 120.0, 1.0)))
        }
        Sample::Filter => {
            builder
                .reframe(
                    composed(&scenes::fraction_weigh)?,
                    Reframe {
                        to: Some(framing(120.0, 120.0, 1.0)),
                        from: None,
                        camera: CameraMove::new(SHARED),
                        fade_out: Some(cleared(&["check"])),
                        dissolve: dissolved(
                            (0, 100),
                            &["balance", "level", "packet", "pan", "wave"],
                            (100, 200),
                            &Easing::Linear,
                        ),
                    },
                )
                .reframe(composed(&scenes::packet_return)?, entered_on(framing(120.0, 120.0, 1.0)))
        }
    };
    let leaves = composed(&|registry, theme| scenes::balls_drop(registry, theme, sample))?;
    let joins = match sample {
        Sample::Insect => entered_on(framing(120.0, 120.0, 1.0)),
        Sample::Filter => {
            Reframe {
                to: Some(framing(120.0, 120.0, 1.0)),
                from: None,
                camera: CameraMove { duration: TRAVEL, easing: GLIDE },
                fade_out: Some(cleared(&["check"])),
                dissolve: dissolved(
                    (500, 600),
                    &["balance", "between", "level", "pan", "rack", "wave"],
                    (600, 700),
                    &Easing::Linear,
                ),
            }
        }
    };
    Ok((builder.reframe(Arc::clone(&leaves), joins), leaves))
}

/// Composes the playlist of the lab procedure of `sample`, from the box taken
/// out of the freezer to the box of the extract put in the deep freezer and the
/// beads of the grind washed into the jar of clean beads, the displays of the
/// instruments reading `displays`.
///
/// The camera travels from the box beside the freezer to the box close, from
/// the tube close to the tube beside the freeze dryer and from the capped
/// tube back to the vial on the balance, while the scene it leaves dissolves
/// into the next. The packet unfolds in the frame the scene before ends on,
/// which dissolves into it. Every other scene is entered on the frame it
/// opens on. The check of a scene fades before the next scene is entered. An
/// insect goes into the vial whole, so nothing of it returns to its tube.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings its scenes name.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, the
/// theme a role, or a join names what the scene before it does not end with.
pub fn freezer_to_balance(
    registry: &Registry,
    theme: &Theme,
    sample: Sample,
    displays: Displays,
) -> Result<Built<Sequence>, BuildError> {
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut composed = |compose: Compose<'_>| -> Result<Arc<dyn Scene>, BuildError> {
        let built = compose(registry, theme)?;
        diagnostics.extend(built.diagnostics);
        Ok(Arc::new(built.output))
    };
    let mut builder = SequenceBuilder::new("freezer-to-balance")
        .tolerance(STATE_TOLERANCE)
        .scene(composed(&|registry, theme| {
            scenes::box_retrieve(registry, theme, sample, displays)
        })?)
        .reframe(
            composed(&|registry, theme| scenes::tube_retrieve(registry, theme, sample))?,
            Reframe {
                to: Some(framing(203.376, 59.332, 2.399_808)),
                from: None,
                camera: CameraMove { duration: TRAVEL, easing: GLIDE },
                fade_out: Some(cleared(&["check"])),
                dissolve: dissolved((350, 360), &["freezer", "box", "door"], (500, 700), &SWAY),
            },
        )
        .reframe(
            composed(&|registry, theme| scenes::tube_dry(registry, theme, sample, displays))?,
            Reframe {
                to: Some(framing(32.0, 95.28, 1.0)),
                from: None,
                camera: CameraMove { duration: TRAVEL, easing: GLIDE },
                fade_out: Some(cleared(&["check", "box", "plate", "lid"])),
                dissolve: dissolved((300, 500), &["tube"], (500, 700), &SWAY),
            },
        )
        .reframe(
            composed(&|registry, theme| scenes::tube_dried(registry, theme, sample, displays))?,
            entered_on(framing(120.0, 120.0, 1.0)),
        )
        .reframe(
            composed(&|registry, theme| scenes::packet_weigh(registry, theme, sample))?,
            entered_on(framing(320.0, 120.0, 1.0)),
        );
    let (portions, mut leaves) = portioned(builder, &mut composed, sample)?;
    builder = portions;
    let frozen =
        |registry: &Registry, theme: &Theme| scenes::vial_box_freeze(registry, theme, displays);
    let later: [Compose<'_>; 10] = [
        &|registry, theme| scenes::vial_clamp(registry, theme, sample),
        &|registry, theme| scenes::vial_grind(registry, theme, sample),
        &|registry, theme| scenes::ethanol_dose(registry, theme, sample),
        &|registry, theme| scenes::wet_grind(registry, theme, sample),
        &|registry, theme| scenes::centrifuge_spin(registry, theme, sample),
        &|registry, theme| scenes::extract_take(registry, theme, sample),
        &|registry, theme| scenes::extract_weigh(registry, theme, sample),
        &|registry, theme| scenes::extract_store(registry, theme, sample),
        &frozen,
        &|registry, theme| scenes::beads_wash(registry, theme, sample),
    ];
    for compose in later {
        let scene = composed(compose)?;
        builder = held(builder, leaves.as_ref(), Arc::clone(&scene));
        leaves = scene;
    }
    let mut played = builder.build()?;
    diagnostics.append(&mut played.diagnostics);
    played.diagnostics = diagnostics;
    Ok(played)
}
