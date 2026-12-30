//! A camera that goes once round a plant, and the plant as the ellipses that
//! are computed from what the camera filmed. The plant stays in the middle and
//! turns, and what stands around it passes behind it one way and before it the
//! other.

use core::f64::consts::TAU;
use std::collections::BTreeMap;

use svgoat::{
    AnimError, Animation, AnimationContext, ParamKind, ParamSpec, Params, Point, Registry,
    Requirements, TargetPath, TargetReq,
    timeline::{Key, Prop},
};

use crate::curves::{ARRIVE, SWITCH};

/// Registers `orbit-subject`, `orbit-directions`, `orbit-pass` and
/// `orbit-cloud`.
pub fn register(registry: &mut Registry) {
    registry
        .register_animation("orbit-subject", Subject)
        .register_animation("orbit-directions", Directions)
        .register_animation("orbit-pass", Pass)
        .register_animation("orbit-cloud", Cloud);
}

/// Directions the camera films the plant from.
pub const DIRECTIONS: u32 = 12;
/// Share of its size a direction is marked at before the camera films from it.
const AHEAD: f64 = 1.6 / 3.6;
/// Seconds a mark takes to its whole size.
const MARKED: f64 = 0.2;
/// Instants a second at which a turn is keyed.
const RATE: f64 = 30.0;
/// Share of the way round that the camera makes at one speed.
const STEADY: f64 = 0.65;
/// How near the camera is to the ring, as the share by which a thing abreast of
/// the plant grows once it stands before it.
const NEARNESS: f64 = 0.42;
/// Share of the reach of the ring that the camera sees to each side.
const WIDTH: f64 = 0.8;
/// Share of the step in which the ellipses of the cloud appear.
const APPEARING: f64 = 0.44;
/// Share of the appearing that one sheaf takes.
const GROWING: f64 = 0.16;
/// Share of the step after which the cloud turns.
const TURNING: f64 = 0.05;
/// Share by which each sheaf of the cloud appears after the one before it,
/// counted round, which spreads the first ones over the whole plant.
const SPREAD: f64 = 0.618_03;

/// Returns the share of the way round the plant that the camera made at the
/// share `progress` of its time, slower at its start and its end.
fn round(progress: f64) -> f64 {
    STEADY * progress + (1.0 - STEADY) * smooth(progress)
}

/// Returns the progress of a thing that starts and ends at rest.
fn smooth(progress: f64) -> f64 {
    progress * progress * (3.0 - 2.0 * progress)
}

/// Returns the instants between `start` and `end` at which a turn is keyed,
/// each with its share of the way.
fn instants(start: f64, end: f64) -> impl Iterator<Item = (f64, f64)> {
    let count = ((end - start) * RATE).ceil().max(1.0);
    core::iter::successors(Some(0.0), move |step| (*step < count).then_some(step + 1.0))
        .map(move |step| (start + (end - start) * step / count, step / count))
}

/// Turns the plant before a camera that goes once round it. The leaves turn
/// about the stem, which stays as it is.
struct Subject;

/// The parts of the plant that turn about its stem.
const TURNED: [&str; 2] = ["left", "stalk"];

impl Animation for Subject {
    fn requirements(&self, _: &Params) -> Requirements {
        let subject = TURNED.into_iter().fold(TargetReq::new("subject"), TargetReq::part);
        Requirements::at_least(vec![subject])
    }

    fn params(&self) -> Vec<ParamSpec> {
        Vec::new()
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let keys: Vec<Key> = instants(context.start(), context.end())
            .map(|(instant, share)| Key::new(instant, (TAU * round(share)).cos()))
            .collect();
        for subject in 0..context.targets().len() {
            for part in TURNED {
                let path = TargetPath::Part(subject, part.to_owned());
                context.change(path, Prop::ScaleX, keys.clone());
            }
        }
        Ok(())
    }
}

/// Marks each of the directions as a camera that goes once round films from it.
struct Directions;

/// Returns the part that marks the direction `index`.
fn direction(index: u32) -> String {
    format!("direction-{index}")
}

impl Animation for Directions {
    fn requirements(&self, _: &Params) -> Requirements {
        let marks =
            (0..DIRECTIONS).map(direction).fold(TargetReq::new("directions"), TargetReq::part);
        Requirements::exactly(vec![marks])
    }

    fn params(&self) -> Vec<ParamSpec> {
        Vec::new()
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let (start, end) = (context.start(), context.end());
        for index in 0..DIRECTIONS {
            let faced = (f64::from(index) + 0.5) / f64::from(DIRECTIONS);
            let filmed = instants(start, end)
                .find(|(_, share)| round(*share) >= faced)
                .map_or(end, |(instant, _)| instant);
            let keys = vec![Key::new(filmed, AHEAD).eased(ARRIVE), Key::new(filmed + MARKED, 1.0)];
            for property in [Prop::ScaleX, Prop::ScaleY] {
                let path = TargetPath::Part(0, direction(index));
                context.change(path, property, keys.clone());
            }
        }
        Ok(())
    }
}

/// Carries a thing that stands on a ring round the plant past a camera that
/// goes once round it. The first target shows the thing while it passes behind
/// the plant and the second, which a scene may leave out, while it passes
/// before it.
struct Pass;

impl Animation for Pass {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("behind"), TargetReq::new("before")]).optional(1)
    }

    fn params(&self) -> Vec<ParamSpec> {
        let number = |name, doc| ParamSpec::new(name, ParamKind::Number, Some(0.0.into()), doc);
        vec![
            number("place", "Share of the way round the ring at which the thing stands."),
            number("reach", "Units from the plant to the ring."),
            number("sink", "Units by which a thing before the plant sinks as it grows twofold."),
            number("rise", "Units by which a thing behind the plant rises as it shrinks to none."),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let [place, reach, sink, rise] =
            ["place", "reach", "sink", "rise"].map(|name| context.number(name, 0.0));
        let passed: Vec<(f64, f64, f64)> = instants(context.start(), context.end())
            .map(|(instant, share)| {
                let (side, near) = (TAU * (place + round(share))).sin_cos();
                (instant, side, near)
            })
            .collect();
        for target in 0..context.targets().len() {
            let (behind, level) = if target == 0 { (true, rise) } else { (false, sink) };
            let here = |near: f64| (near < 0.0) == behind;
            let mut seen = Vec::new();
            for (index, &(instant, _, near)) in passed.iter().enumerate() {
                let shown = here(near);
                let turned =
                    index == 0 || index + 1 == passed.len() || here(passed[index - 1].2) != shown;
                if turned {
                    seen.push(Key::new(instant, f64::from(u8::from(shown))).eased(SWITCH));
                }
            }
            let beside = |index: usize| {
                let near = &passed[index.saturating_sub(1)..(index + 2).min(passed.len())];
                near.iter().any(|&(_, _, near)| here(near))
            };
            let mut keys: [Vec<Key>; 3] = Default::default();
            for (index, &(instant, side, near)) in passed.iter().enumerate() {
                if beside(index) {
                    let size = 1.0 / (1.0 - NEARNESS * near);
                    let values = [reach * WIDTH * side * size, level * (size - 1.0), size];
                    for (keys, value) in keys.iter_mut().zip(values) {
                        keys.push(Key::new(instant, value));
                    }
                }
            }
            let [across, down, size] = keys;
            for (property, keys) in [
                (Prop::Opacity, seen),
                (Prop::TranslateX, across),
                (Prop::TranslateY, down),
                (Prop::ScaleX, size.clone()),
                (Prop::ScaleY, size),
            ] {
                context.change(TargetPath::Root(target), property, keys);
            }
        }
        Ok(())
    }
}

/// Turns the plant into the ellipses it is rendered with, which appear all over
/// it, and turns them once about its axis. Every part `sheaf-N`, a few ellipses
/// that turn as one, has its middle at its pivot and stands at the point
/// `quarter-N` after a quarter of a turn about the point `axis`.
struct Cloud;

impl Animation for Cloud {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("cloud").part("sheaf-0").anchor("axis")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        Vec::new()
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let anchors = &context.target(0)?.asset.info().anchors;
        let axis = anchors["axis"].x;
        let turn: Vec<(f64, f64, f64)> = instants(context.at(TURNING), context.end())
            .map(|(instant, share)| {
                let (ahead, still) = (TAU * smooth(share)).sin_cos();
                (instant, still - 1.0, ahead)
            })
            .collect();
        for (index, (middle, quarter)) in (0_u32..).zip(sheaves(anchors)) {
            let path = TargetPath::Part(0, format!("sheaf-{index}"));
            let (still, ahead) = (middle.x - axis, quarter.x - axis);
            let shifted = turn
                .iter()
                .map(|&(instant, kept, gone)| Key::new(instant, still * kept + ahead * gone))
                .collect();
            context.change(path.clone(), Prop::TranslateX, shifted);
            let wait = (f64::from(index) * SPREAD).fract() * (1.0 - GROWING);
            let appears = [wait, wait + GROWING].map(|share| context.at(APPEARING * share));
            let shown = vec![Key::new(appears[0], 0.0), Key::new(appears[1], 1.0)];
            context.change(path, Prop::Opacity, shown);
        }
        Ok(())
    }
}

/// Returns the middle of every sheaf of a cloud in their order, each with
/// where it stands after a quarter of a turn.
fn sheaves(anchors: &BTreeMap<String, Point>) -> impl Iterator<Item = (Point, Point)> {
    (0_u32..).map_while(|index| {
        let middle = anchors.get(&format!("pivot-sheaf-{index}"))?;
        let quarter = anchors.get(&format!("quarter-{index}"))?;
        Some((*middle, *quarter))
    })
}
