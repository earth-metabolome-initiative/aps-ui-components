//! Motions over several roles. Each states the poses of its targets outright,
//! at beats counted in seconds from the two ends of its step, and one beat of
//! each stretches with the step.

use svgoat::{
    AnimError, Animation, AnimationContext, ParamKind, ParamSpec, ParamValue, Params, Point,
    Registry, Requirements, TargetPath, TargetReq,
    timeline::{Key, Prop},
};

use crate::curves::{ARRIVE, GLIDE, GRAVITY, SWAY};

/// Seconds a thing takes to pop.
const POP: f64 = 0.32;
/// Seconds into a pop at which the thing is largest.
const SWELL: f64 = 0.18;
/// Size of a thing at the height of its pop.
const OVERSHOOT: f64 = 1.18;
/// Seconds a container takes to give under a load and to come back.
const GIVE: f64 = 0.4;
/// Seconds into its give at which a container is lowest.
const SINK: f64 = 0.08;
/// Units a container gives by.
const DEPTH: f64 = 3.0;
/// Seconds a load takes to tip, and then to level.
const TIP: f64 = 0.25;
/// Units a load tips across and lifts by, and degrees it turns by.
const TIPPED: (f64, f64, f64) = (-6.0, -5.0, -8.0);
/// Seconds a lid takes to show before it leaves.
const REVEAL: f64 = 0.1;
/// Seconds a lid hovers above its seat.
const HOVER: f64 = 0.1;
/// Seconds a lid takes to come down onto its seat.
const LOWER: f64 = 0.2;
/// Units outside its place a bracket starts from, along both axes.
const OPEN: f64 = 3.0;
/// Seconds after the brackets at which the line of a scanner pops.
const LINE_IN: f64 = 0.25;
/// Seconds after the brackets at which the line starts down the code.
const SWEEP_IN: f64 = 0.6;
/// Seconds before the end of the step at which the line has crossed the code.
const SWEEP_OUT: f64 = 0.35;
/// Seconds the line takes to go.
const LINE_OUT: f64 = 0.15;
/// Seconds the brackets take to go.
const BRACKETS_OUT: f64 = 0.25;
/// Seconds two instants may differ by and still count as one.
const SAME_INSTANT: f64 = 1e-9;

/// Adds the motions of this crate to a registry, under the names the scenes
/// call them by.
pub fn register(registry: &mut Registry) {
    registry
        .register_animation("pop", Pop)
        .register_animation("drop-in", DropIn)
        .register_animation("seat", Seat)
        .register_animation("read-code", ReadCode);
}

/// Returns the keys of the size of a thing that is nothing until `start`,
/// swells past its size and settles at it.
fn popped(start: f64) -> Vec<Key> {
    vec![
        Key::new(start, 0.0).eased(ARRIVE.easing()),
        Key::new(start + SWELL, OVERSHOOT).eased(SWAY.easing()),
        Key::new(start + POP, 1.0),
    ]
}

/// Returns the keys of the size of a thing that pops at `start` and shrinks to
/// nothing from `leaves` to `gone`.
fn shown(start: f64, leaves: f64, gone: f64) -> Vec<Key> {
    let mut keys = popped(start);
    keys.extend([Key::new(leaves, 1.0).eased(GLIDE.easing()), Key::new(gone, 0.0)]);
    keys
}

/// Returns the keys of the drop of a thing that gives under what lands on it at
/// `landing` and comes back.
fn given(landing: f64) -> [Key; 3] {
    [
        Key::new(landing, 0.0).eased(ARRIVE.easing()),
        Key::new(landing + SINK, DEPTH).eased(SWAY.easing()),
        Key::new(landing + GIVE, 0.0),
    ]
}

/// States the size of a target along both axes.
fn size(context: &mut AnimationContext<'_>, path: &TargetPath, keys: &[Key]) {
    for prop in [Prop::ScaleX, Prop::ScaleY] {
        context.animate(path.clone(), prop, keys.to_vec());
    }
}

/// Refuses a step shorter than the beats of the motion `name`.
fn long_enough(context: &AnimationContext<'_>, name: &str, beats: f64) -> Result<(), AnimError> {
    if context.length() + SAME_INSTANT < beats {
        return Err(AnimError(format!(
            "`{name}` needs a step of at least {beats} s, and this one lasts {} s",
            context.length()
        )));
    }
    Ok(())
}

/// Returns what a motion asks of a container, the part named by the parameter
/// `part` when it names one.
fn container(params: &Params) -> TargetReq {
    let container = TargetReq::new("container");
    match params.get("part") {
        Some(ParamValue::Text(part)) if !part.is_empty() => container.part(part.clone()),
        _ => container,
    }
}

/// Returns the path of what gives in the container at `index`, the part named
/// by the parameter `part` or the whole of it.
fn giving(context: &AnimationContext<'_>, index: usize) -> TargetPath {
    match context.text("part", "") {
        "" => TargetPath::Root(index),
        part => TargetPath::Part(index, part.to_owned()),
    }
}

/// Returns the declaration of the parameter `part` of a motion with a
/// container.
fn part() -> ParamSpec {
    ParamSpec::new(
        "part",
        ParamKind::Text,
        Some("".into()),
        "Part of the container that gives, the whole of it when empty.",
    )
}

/// Returns the point a required parameter gives.
fn required(context: &AnimationContext<'_>, name: &str) -> Result<Point, AnimError> {
    context.point(name).ok_or_else(|| AnimError(format!("needs the point `{name}`")))
}

/// Makes its targets appear, each from nothing to a little past its size before
/// it settles.
pub struct Pop;

impl Animation for Pop {
    fn requirements(&self, _params: &Params) -> Requirements {
        Requirements::at_least(vec![TargetReq::new("subject")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        Vec::new()
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        long_enough(context, "pop", POP)?;
        let keys = popped(context.start());
        for index in 0..context.targets().len() {
            size(context, &TargetPath::Root(index), &keys);
        }
        Ok(())
    }
}

/// Drops a load into a container. The load tips and lifts a little, falls by
/// `fall` while it levels, and the container gives under it. The fall stretches
/// with the step.
pub struct DropIn;

impl Animation for DropIn {
    fn requirements(&self, params: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("load"), container(params)])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new(
                "fall",
                ParamKind::Number,
                None,
                "Units from where the load waits down to where it rests.",
            ),
            part(),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        long_enough(context, "drop-in", 2.0 * TIP + GIVE)?;
        let fall = context.number("fall", 0.0);
        let (start, landed) = (context.start(), context.end() - GIVE);
        let (across, lift, turn) = TIPPED;
        let load = TargetPath::Root(0);
        for (prop, tipped) in [(Prop::TranslateX, across), (Prop::Rotate, turn)] {
            context.animate(
                load.clone(),
                prop,
                vec![
                    Key::new(start, 0.0).eased(SWAY.easing()),
                    Key::new(start + TIP, tipped).eased(SWAY.easing()),
                    Key::new(start + 2.0 * TIP, 0.0),
                ],
            );
        }
        context.animate(
            load,
            Prop::TranslateY,
            vec![
                Key::new(start, 0.0).eased(SWAY.easing()),
                Key::new(start + TIP, lift).eased(GRAVITY.easing()),
                Key::new(landed, fall),
            ],
        );
        let container = giving(context, 1);
        context.animate(container, Prop::TranslateY, given(landed).to_vec());
        Ok(())
    }
}

/// Seats a lid on a container. The lid waits hidden at `from`, turned by
/// `turn`, shows, swings to `hover`, comes down level onto its seat, and both
/// give. The lid stands on its seat in the scene, and `from` and `hover` are
/// offsets from it. The swing stretches with the step.
pub struct Seat;

impl Animation for Seat {
    fn requirements(&self, params: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("lid"), container(params)])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new(
                "from",
                ParamKind::Point,
                None,
                "Offset from its seat at which the lid waits.",
            ),
            ParamSpec::new(
                "hover",
                ParamKind::Point,
                None,
                "Offset from its seat at which the lid hovers.",
            ),
            ParamSpec::new(
                "turn",
                ParamKind::Number,
                Some(ParamValue::Number(0.0)),
                "Degrees the lid is turned by until it comes down.",
            ),
            part(),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        long_enough(context, "seat", REVEAL + HOVER + LOWER + GIVE)?;
        let (from, hover) = (required(context, "from")?, required(context, "hover")?);
        let turn = context.number("turn", 0.0);
        let (start, seated) = (context.start(), context.end() - GIVE);
        let (leaves, lowers) = (start + REVEAL, seated - LOWER);
        let swung = lowers - HOVER;
        let lid = TargetPath::Root(0);
        context.animate(
            lid.clone(),
            Prop::Opacity,
            vec![Key::new(start, 0.0), Key::new(leaves, 1.0)],
        );
        context.animate(
            lid.clone(),
            Prop::TranslateX,
            vec![
                Key::new(leaves, from.x).eased(GLIDE.easing()),
                Key::new(swung, hover.x),
                Key::new(lowers, hover.x).eased(GLIDE.easing()),
                Key::new(seated, 0.0),
            ],
        );
        let mut down = vec![
            Key::new(leaves, from.y).eased(ARRIVE.easing()),
            Key::new(swung, hover.y),
            Key::new(lowers, hover.y).eased(GRAVITY.easing()),
        ];
        down.extend(given(seated));
        context.animate(lid.clone(), Prop::TranslateY, down);
        context.animate(
            lid,
            Prop::Rotate,
            vec![Key::new(lowers, turn).eased(GLIDE.easing()), Key::new(seated, 0.0)],
        );
        let container = giving(context, 1);
        context.animate(container, Prop::TranslateY, given(seated).to_vec());
        Ok(())
    }
}

/// Reads a code with a scanner. The brackets pop while each closes on its place
/// from a little outside it, turned to its corner. The line pops, goes down the
/// code by `travel` and goes, and the brackets go after it. The way down
/// stretches with the step.
pub struct ReadCode;

impl Animation for ReadCode {
    fn requirements(&self, _params: &Params) -> Requirements {
        Requirements::at_least(vec![TargetReq::new("line"), TargetReq::new("bracket")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![ParamSpec::new(
            "travel",
            ParamKind::Number,
            None,
            "Units the line goes down the code.",
        )]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        long_enough(context, "read-code", SWEEP_IN + SWEEP_OUT)?;
        let travel = context.number("travel", 0.0);
        let (start, end) = (context.start(), context.end());
        let crossed = end - SWEEP_OUT;
        let line = TargetPath::Root(0);
        size(context, &line, &shown(start + LINE_IN, crossed, crossed + LINE_OUT));
        context.animate(
            line,
            Prop::TranslateY,
            vec![Key::new(start + SWEEP_IN, 0.0).eased(GLIDE.easing()), Key::new(crossed, travel)],
        );
        let brackets = &context.targets()[1..];
        let places = || brackets.iter().map(|bracket| bracket.placement.at);
        let (left, right) = places()
            .fold((f64::MAX, f64::MIN), |(low, high), place| (low.min(place.x), high.max(place.x)));
        let (top, bottom) = places()
            .fold((f64::MAX, f64::MIN), |(low, high), place| (low.min(place.y), high.max(place.y)));
        let middle = Point::new(f64::midpoint(left, right), f64::midpoint(top, bottom));
        let sizes = shown(start, end - BRACKETS_OUT, end);
        for (offset, place) in places().enumerate() {
            let bracket = TargetPath::Root(offset + 1);
            let (east, south) = (place.x > middle.x, place.y > middle.y);
            let quarters = match (east, south) {
                (false, false) => 0.0,
                (true, false) => 1.0,
                (true, true) => 2.0,
                (false, true) => 3.0,
            };
            context.animate(bracket.clone(), Prop::Rotate, vec![Key::new(0.0, 90.0 * quarters)]);
            for (prop, outward) in [(Prop::TranslateX, east), (Prop::TranslateY, south)] {
                context.animate(
                    bracket.clone(),
                    prop,
                    vec![
                        Key::new(start, if outward { OPEN } else { -OPEN }).eased(ARRIVE.easing()),
                        Key::new(start + POP, 0.0),
                    ],
                );
            }
            size(context, &bracket, &sizes);
        }
        Ok(())
    }
}
