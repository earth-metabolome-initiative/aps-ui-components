//! Motions the scenes share. Each states the sizes of its targets outright and
//! their offsets from where they stand, and its beats lie a fixed number of
//! seconds from the two ends of its step, what lies between them taking
//! whatever the step leaves.

use svgoat::{
    AnimError, Animation, AnimationContext, ParamKind, ParamSpec, ParamValue, Params, Point,
    Registry, Requirements, TargetPath, TargetReq,
    timeline::{Key, Prop},
};

use crate::curves::{ARRIVE, GLIDE, GRAVITY, SWAY, SWITCH};

/// Registers `unfold`, `drift`, `seep`, `count`, `give`, `weigh`, `hop` and
/// `flip`.
pub fn register(registry: &mut Registry) {
    registry
        .register_animation("unfold", Unfold)
        .register_animation("drift", Drift)
        .register_animation("seep", Seep)
        .register_animation("count", Count)
        .register_animation("give", Give)
        .register_animation("weigh", Weigh)
        .register_animation("hop", Hop)
        .register_animation("flip", Flip);
}

/// Seconds a part takes to open past its size.
const SWELL: f64 = 0.16;
/// Size down of a part at the height of its opening.
const OVERSHOOT: f64 = 1.07;
/// Seconds under which two instants are one.
const SAME_INSTANT: f64 = 1e-9;
/// Seconds a thing that drifts takes to grow to its size.
const BLOOM: f64 = 0.5;
/// Seconds a thing that drifts takes to sway to its first offset.
const LEG: f64 = 0.6;
/// Seconds a drop that seeps takes to grow to its size.
const BEAD: f64 = 0.12;
/// Seconds a drop that seeps takes to reach its first offset.
const REACH: f64 = 0.3;
/// Seconds a drop that seeps takes to shrink to nothing.
const SINK: f64 = 0.04;
/// Seconds a reading takes to show, and to go.
const SWAP: f64 = 0.04;
/// Seconds a pan takes to give under what lands on it.
const GIVE: f64 = 0.08;
/// Seconds after a thing lands on it at which a pan has come back the most.
const RECOIL: f64 = 0.3;
/// Height of the line that swings on a display as its pan has come back the
/// most, against its drawing.
const EBB: f64 = 3.0 / 7.0;
/// Seconds a thing that hops takes to reach its height.
const TOSS: f64 = 0.12;
/// Seconds a thing that flips takes to thin to a line, and to swell from it.
const EDGE: f64 = 0.15;

/// Refuses a step that leaves no time after its `beats` seconds.
fn longer_than(context: &AnimationContext<'_>, beats: f64) -> Result<(), AnimError> {
    if context.length() < beats + SAME_INSTANT {
        return Err(AnimError(format!("needs a step longer than {beats:.2} s")));
    }
    Ok(())
}

/// Refuses a step shorter than `beats` seconds.
fn long_enough(context: &AnimationContext<'_>, beats: f64) -> Result<(), AnimError> {
    if context.length() + SAME_INSTANT < beats {
        return Err(AnimError(format!("needs a step of at least {beats:.2} s")));
    }
    Ok(())
}

/// The offset `name`, which a step must give.
fn offset(context: &AnimationContext<'_>, name: &str) -> Result<Point, AnimError> {
    context.point(name).ok_or_else(|| AnimError(format!("needs the point `{name}`")))
}

/// The offsets `via` and `to`, which a step must give.
fn way(context: &AnimationContext<'_>) -> Result<[Point; 2], AnimError> {
    Ok([offset(context, "via")?, offset(context, "to")?])
}

/// The number `name`, which a step must give.
fn stated(context: &mut AnimationContext<'_>, name: &str) -> Result<f64, AnimError> {
    if context.param(name).is_none() {
        return Err(AnimError(format!("needs the number `{name}`")));
    }
    Ok(context.number(name, 0.0))
}

/// Unfolds a thing from flat, the whole of it or its part `part`. It lies shut
/// on the line across its pivot until the step, opens past its size down in
/// 0.16 s and settles at it, and the settling stretches with the step.
/// Meanwhile it goes up from where it stands, in step with its size, to
/// `rises` units up once it is open, the way a thing does that lies shut on a
/// fold that far under where it comes to lie.
pub struct Unfold;

impl Animation for Unfold {
    fn requirements(&self, params: &Params) -> Requirements {
        let subject = TargetReq::new("subject");
        Requirements::exactly(vec![match params.get("part") {
            Some(ParamValue::Text(part)) if !part.is_empty() => subject.part(part.as_str()),
            _ => subject,
        }])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new(
                "part",
                ParamKind::Text,
                Some("".into()),
                "Part that unfolds about its pivot, the whole thing when empty.",
            ),
            ParamSpec::new(
                "rises",
                ParamKind::Number,
                Some(0.0.into()),
                "Units up a thing is at once it is open.",
            ),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        longer_than(context, SWELL)?;
        let rises = context.number("rises", 0.0);
        let (start, end) = (context.start(), context.end());
        let subject = match context.text("part", "") {
            "" => TargetPath::Root(0),
            part => TargetPath::Part(0, part.to_owned()),
        };
        let opening = |open: f64| {
            vec![
                Key::new(start, 0.0).eased(ARRIVE),
                Key::new(start + SWELL, open * OVERSHOOT).eased(SWAY),
                Key::new(end, open),
            ]
        };
        context.set(subject.clone(), Prop::ScaleY, opening(1.0));
        if rises.abs() > f64::EPSILON {
            context.change(subject, Prop::TranslateY, opening(-rises));
        }
        Ok(())
    }
}

/// Lets things appear and drift, the way a snowflake comes down. Each target
/// is hidden until the step and grows to its size in 0.5 s. Meanwhile it sways
/// to the offset `via` in 0.6 s, turning by `swirl` degrees, and from there to
/// the offset `to`, which it reaches turned by `turn` degrees at the end of the
/// step. The second sway stretches with the step.
pub struct Drift;

impl Animation for Drift {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::at_least(vec![TargetReq::new("flake")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new("via", ParamKind::Point, None, "Offset a thing sways to first."),
            ParamSpec::new("to", ParamKind::Point, None, "Offset a thing ends at."),
            ParamSpec::new(
                "swirl",
                ParamKind::Number,
                Some(0.0.into()),
                "Degrees a thing is turned by at `via`.",
            ),
            ParamSpec::new(
                "turn",
                ParamKind::Number,
                Some(0.0.into()),
                "Degrees a thing is turned by at `to`.",
            ),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        longer_than(context, LEG)?;
        let [via, to] = way(context)?;
        let (swirl, turn) = (context.number("swirl", 0.0), context.number("turn", 0.0));
        let (start, end) = (context.start(), context.end());
        for index in 0..context.targets().len() {
            let flake = TargetPath::Root(index);
            for prop in [Prop::ScaleX, Prop::ScaleY] {
                context.set(
                    flake.clone(),
                    prop,
                    vec![Key::new(start, 0.0).eased(ARRIVE), Key::new(start + BLOOM, 1.0)],
                );
            }
            for (prop, midway, last) in [
                (Prop::TranslateX, via.x, to.x),
                (Prop::TranslateY, via.y, to.y),
                (Prop::Rotate, swirl, turn),
            ] {
                context.change(
                    flake.clone(),
                    prop,
                    vec![
                        Key::new(start, 0.0).eased(SWAY),
                        Key::new(start + LEG, midway).eased(SWAY),
                        Key::new(end, last),
                    ],
                );
            }
        }
        Ok(())
    }
}

/// Lets drops seep out of a thing and run down it. Each target is hidden until
/// the step and grows to its size in 0.12 s. Meanwhile it goes to the offset
/// `via` in 0.3 s, the way a thing lands, and from there to the offset `to`
/// the way a thing falls, which it reaches at the end of the step. It shrinks
/// to nothing in the last 0.04 s. The way from `via` to `to` stretches with
/// the step.
pub struct Seep;

impl Animation for Seep {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::at_least(vec![TargetReq::new("drop")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new("via", ParamKind::Point, None, "Offset a drop goes to first."),
            ParamSpec::new("to", ParamKind::Point, None, "Offset a drop ends at."),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        longer_than(context, REACH + SINK)?;
        let [via, to] = way(context)?;
        let (start, end) = (context.start(), context.end());
        for index in 0..context.targets().len() {
            let bead = TargetPath::Root(index);
            for prop in [Prop::ScaleX, Prop::ScaleY] {
                context.set(
                    bead.clone(),
                    prop,
                    vec![
                        Key::new(start, 0.0).eased(ARRIVE),
                        Key::new(start + BEAD, 1.0),
                        Key::new(end - SINK, 1.0).eased(GLIDE),
                        Key::new(end, 0.0),
                    ],
                );
            }
            for (prop, midway, last) in
                [(Prop::TranslateX, via.x, to.x), (Prop::TranslateY, via.y, to.y)]
            {
                context.change(
                    bead.clone(),
                    prop,
                    vec![
                        Key::new(start, 0.0).eased(ARRIVE),
                        Key::new(start + REACH, midway).eased(GRAVITY),
                        Key::new(end, last),
                    ],
                );
            }
        }
        Ok(())
    }
}

/// Counts through the readings of a display. Each target is hidden until its
/// turn. The first shows at the start of the step and the last by its end,
/// each growing to its size in 0.04 s once the one before it has shrunk to
/// nothing in as long, and the last stays. The readings before it stay as long
/// as one another, and that time stretches with the step.
pub struct Count;

impl Animation for Count {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::at_least(vec![TargetReq::new("first"), TargetReq::new("reading")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        Vec::new()
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let swaps = u32::try_from(context.targets().len() - 1)
            .map_err(|_| AnimError("needs fewer readings".to_owned()))?;
        longer_than(context, SWAP * (1.0 + 2.0 * f64::from(swaps)))?;
        let pace = (context.length() - SWAP) / f64::from(swaps);
        let start = context.start();
        for (index, turn) in (0..=swaps).enumerate() {
            let shows = start + pace * f64::from(turn);
            let mut keys = vec![Key::new(shows, 0.0), Key::new(shows + SWAP, 1.0)];
            if turn < swaps {
                keys.extend([Key::new(shows + pace - SWAP, 1.0), Key::new(shows + pace, 0.0)]);
            }
            for prop in [Prop::ScaleX, Prop::ScaleY] {
                context.set(TargetPath::Root(index), prop, keys.clone());
            }
        }
        Ok(())
    }
}

/// The parameters `gives`, `back` and `rests` of a pan that gives.
fn depth_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new("gives", ParamKind::Number, None, "Units down the pan gives by."),
        ParamSpec::new(
            "back",
            ParamKind::Number,
            None,
            "Units down the pan is at once it has come back the most.",
        ),
        ParamSpec::new("rests", ParamKind::Number, None, "Units down the pan rests at."),
    ]
}

/// Refuses a step no longer than a pan takes to come back, and returns the
/// units down a pan is at before the step and at its three beats.
fn depths(context: &mut AnimationContext<'_>) -> Result<[f64; 4], AnimError> {
    longer_than(context, RECOIL)?;
    Ok([0.0, stated(context, "gives")?, stated(context, "back")?, stated(context, "rests")?])
}

/// The keys of a measure of a pan struck at the second `start`, which is
/// `before` until then, `given` 0.08 s later, `back` 0.3 s into the step and
/// `settled` at the second `end`.
fn struck(start: f64, end: f64, [before, given, back, settled]: [f64; 4]) -> Vec<Key> {
    vec![
        Key::new(start, before).eased(ARRIVE),
        Key::new(start + GIVE, given).eased(SWAY),
        Key::new(start + RECOIL, back).eased(SWAY),
        Key::new(end, settled),
    ]
}

/// Lets things give under what lands on them, the way the pan of a balance
/// does. Each target goes `gives` units down from where it stands in 0.08 s,
/// the way a thing lands, is `back` units down 0.3 s into the step and rests
/// `rests` units down by its end. That settling stretches with the step.
pub struct Give;

impl Animation for Give {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::at_least(vec![TargetReq::new("load")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        depth_params()
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let depths = depths(context)?;
        let (start, end) = (context.start(), context.end());
        for index in 0..context.targets().len() {
            context.change(TargetPath::Root(index), Prop::TranslateY, struck(start, end, depths));
        }
        Ok(())
    }
}

/// Weighs what lands on the pan of a balance. The targets are the level line
/// of the display, its line that swings, the pan and whatever the pan carries.
/// The pan and its load give the way `give` has them. The line that swings is
/// flat until the step. It swells to its height in 0.08 s while the level line
/// thins to nothing, and is at three sevenths of its height 0.3 s into the
/// step. By the end of the step it is flat and the level line is back.
pub struct Weigh;

impl Animation for Weigh {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::at_least(vec![
            TargetReq::new("level"),
            TargetReq::new("swing"),
            TargetReq::new("load"),
        ])
    }

    fn params(&self) -> Vec<ParamSpec> {
        depth_params()
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let depths = depths(context)?;
        let (start, end) = (context.start(), context.end());
        let level = struck(start, end, [1.0, 0.0, 0.0, 1.0]);
        context.change(TargetPath::Root(0), Prop::ScaleY, level);
        let swing = struck(start, end, [0.0, 1.0, EBB, 0.0]);
        context.set(TargetPath::Root(1), Prop::ScaleY, swing);
        for index in 2..context.targets().len() {
            context.change(TargetPath::Root(index), Prop::TranslateY, struck(start, end, depths));
        }
        Ok(())
    }
}

/// Lets things hop when something lands beside them. Each target rises `rise`
/// units from where it lies in 0.12 s, the way a thing lands, and falls to the
/// offset `to`, which it reaches at the end of the step. It slides across to
/// that offset over the whole step. The fall stretches with the step.
pub struct Hop;

impl Animation for Hop {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::at_least(vec![TargetReq::new("thing")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new("rise", ParamKind::Number, None, "Units a thing rises by."),
            ParamSpec::new("to", ParamKind::Point, None, "Offset a thing ends at."),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        longer_than(context, TOSS)?;
        let (rise, to) = (stated(context, "rise")?, offset(context, "to")?);
        let (start, end) = (context.start(), context.end());
        for index in 0..context.targets().len() {
            context.change(
                TargetPath::Root(index),
                Prop::TranslateX,
                vec![Key::new(start, 0.0).eased(SWAY), Key::new(end, to.x)],
            );
            context.change(
                TargetPath::Root(index),
                Prop::TranslateY,
                vec![
                    Key::new(start, 0.0).eased(ARRIVE),
                    Key::new(start + TOSS, -rise).eased(GRAVITY),
                    Key::new(end, to.y),
                ],
            );
        }
        Ok(())
    }
}

/// Flips a thing over from one of its sides to another, each side a thing of
/// its own at the one place. The first target thins to the line across where
/// it stands in 0.15 s, the way a thing is carried, and is unseen from then
/// on. The second is unseen until the last 0.15 s of the step, in which it
/// swells from that line to its size, the way a thing lands. A side keeps its
/// size while it is unseen, and a camera goes to it as to a side in sight.
/// The time between the two stretches with the step.
pub struct Flip;

impl Animation for Flip {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("going"), TargetReq::new("coming")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        Vec::new()
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        long_enough(context, 2.0 * EDGE)?;
        let (start, end) = (context.start(), context.end());
        let (thinned, swelling) = (start + EDGE, end - EDGE);
        let (going, coming) = (TargetPath::Root(0), TargetPath::Root(1));
        context.set(
            going.clone(),
            Prop::ScaleY,
            vec![
                Key::new(start, 1.0).eased(GLIDE),
                Key::new(thinned, 0.0).eased(SWITCH),
                Key::new(end, 1.0),
            ],
        );
        context.set(
            going,
            Prop::Opacity,
            vec![Key::new(start, 1.0).eased(SWITCH), Key::new(thinned, 0.0)],
        );
        context.set(
            coming.clone(),
            Prop::ScaleY,
            vec![
                Key::new(start, 1.0).eased(SWITCH),
                Key::new(swelling, 0.0).eased(ARRIVE),
                Key::new(end, 1.0),
            ],
        );
        context.set(
            coming,
            Prop::Opacity,
            vec![Key::new(start, 0.0).eased(SWITCH), Key::new(swelling, 1.0)],
        );
        Ok(())
    }
}
