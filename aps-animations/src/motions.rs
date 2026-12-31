//! Motions the scenes share. Each states the sizes of its targets outright and
//! their offsets from where they stand, and its beats lie a fixed number of
//! seconds from the two ends of its step, what lies between them taking
//! whatever the step leaves.

use svgoat::{
    AnimError, Animation, AnimationContext, ParamKind, ParamSpec, ParamValue, Params, Point,
    Registry, Requirements, TargetPath, TargetReq,
    timeline::{Key, Prop},
};

use crate::curves::{ARRIVE, GATHER, GLIDE, GRAVITY, SPEND, SWAY, SWITCH};

/// Registers `unfold`, `drift`, `seep`, `count`, `give`, `weigh`, `hop`,
/// `flip`, `snip`, `gouge`, `whirl`, `twirl`, `shimmer`, `tremble` and `walk`.
pub fn register(registry: &mut Registry) {
    registry
        .register_animation("unfold", Unfold)
        .register_animation("drift", Drift)
        .register_animation("seep", Seep)
        .register_animation("count", Count)
        .register_animation("give", Give)
        .register_animation("weigh", Weigh)
        .register_animation("hop", Hop)
        .register_animation("flip", Flip)
        .register_animation("snip", Snip)
        .register_animation("gouge", Gouge)
        .register_animation("whirl", Whirl)
        .register_animation("twirl", Twirl)
        .register_animation("shimmer", Shimmer)
        .register_animation("tremble", Tremble)
        .register_animation("walk", Walk);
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
/// Seconds scissors and a gouge take to reach what they cut.
const APPROACH: f64 = 0.65;
/// Seconds scissors take to poise.
const POISE: f64 = 0.2;
/// Seconds scissors take to go onto what they cut.
const SET: f64 = 0.17;
/// Seconds the blades of scissors take to shut.
const SNAP: f64 = 0.12;
/// Seconds scissors stay shut on what they cut.
const HOLD: f64 = 0.1;
/// Seconds scissors take to draw off.
const DRAW_OFF: f64 = 0.25;
/// Seconds a gouge takes to set its edge on what it cuts.
const EDGE_SET: f64 = 0.2;
/// Seconds a gouge takes to push through what it cuts.
const PUSH: f64 = 0.29;
/// Seconds a gouge runs on for after its cut.
const RUN_ON: f64 = 0.16;
/// Share of its step a rotor takes to gather its speed, and to lose it.
const SPIN_UP: f64 = 0.2;
/// Seconds the ripples of a shimmer take to rise from the flat surface, and to
/// sink back into it.
const STIR: f64 = 0.2;
/// Seconds two ripples of a shimmer take to give way to each other.
const FLICKER: f64 = 0.01;

/// Pairs of legs of an insect.
const PAIRS: usize = 3;

/// Seconds from the start of a `gouge` step to the start of its push.
pub const GOUGE_SET: f64 = APPROACH + EDGE_SET;
/// Seconds from the start of a `gouge` step to the end of its cut.
pub const GOUGE_CUT: f64 = GOUGE_SET + PUSH;

/// Seconds from the start of a `snip` step to the end of its cut.
pub const SNIP_CUT: f64 = APPROACH + POISE + SET + SNAP;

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
            ParamSpec::new("via", ParamKind::Offset, None, "Offset a thing sways to first."),
            ParamSpec::new("to", ParamKind::Offset, None, "Offset a thing ends at."),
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
            ParamSpec::new("via", ParamKind::Offset, None, "Offset a drop goes to first."),
            ParamSpec::new("to", ParamKind::Offset, None, "Offset a drop ends at."),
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
/// that offset and turns by `turn` degrees over the whole step. The fall
/// stretches with the step.
pub struct Hop;

impl Animation for Hop {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::at_least(vec![TargetReq::new("thing")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new("rise", ParamKind::Number, None, "Units a thing rises by."),
            ParamSpec::new("to", ParamKind::Offset, None, "Offset a thing ends at."),
            ParamSpec::new(
                "turn",
                ParamKind::Number,
                Some(0.0.into()),
                "Degrees a thing turns by.",
            ),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        longer_than(context, TOSS)?;
        let (rise, to) = (stated(context, "rise")?, offset(context, "to")?);
        let turn = context.number("turn", 0.0);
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
            context.change(
                TargetPath::Root(index),
                Prop::Rotate,
                vec![Key::new(start, 0.0).eased(SWAY), Key::new(end, turn)],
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

/// Cuts with scissors, the one target, whose blades are its parts `upper`
/// and `lower`, each turning about the pivot and the lower one the other way.
/// The scissors go from where they wait by the offset `reach`, turning by
/// `lean` degrees, in 0.65 s, while each blade opens by `gape` degrees. They
/// poise by the offset `poise`, turning by `tilt` degrees, in 0.2 s, while
/// each blade opens by `wide` degrees more, and go onto what they cut by the
/// offset `bite`, turning by `dig` degrees, in 0.17 s. The blades shut by
/// `shut` degrees in 0.12 s, the way a thing falls, which ends the cut
/// [`SNIP_CUT`] seconds into the step. After 0.1 s the scissors draw off by
/// the offset `lift`, turning by `roll` degrees, in 0.25 s, while each blade
/// springs open by `spring` degrees, and they go back to where they waited,
/// their blades as open as at the start, by the end of the step. The way
/// back stretches with the step.
pub struct Snip;

impl Animation for Snip {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("scissors").part("upper").part("lower")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        let offsets = [
            ("reach", "Offset the scissors go by to what they cut."),
            ("poise", "Offset the scissors poise by."),
            ("bite", "Offset the scissors go onto what they cut by."),
            ("lift", "Offset the scissors draw off by."),
        ];
        let turns = [
            ("lean", "Degrees the scissors turn by on their way."),
            ("tilt", "Degrees the scissors turn by as they poise."),
            ("dig", "Degrees the scissors turn by as they go onto what they cut."),
            ("roll", "Degrees the scissors turn by as they draw off."),
        ];
        let blades = [
            ("gape", "Degrees each blade opens by on the way."),
            ("wide", "Degrees each blade opens further by as the scissors poise."),
            ("shut", "Degrees each blade shuts by in the cut."),
            ("spring", "Degrees each blade springs open by as the scissors draw off."),
        ];
        let points = offsets
            .into_iter()
            .map(|(name, told)| ParamSpec::new(name, ParamKind::Offset, None, told));
        let leans = turns
            .into_iter()
            .map(|(name, told)| ParamSpec::new(name, ParamKind::Number, Some(0.0.into()), told));
        let opens = blades
            .into_iter()
            .map(|(name, told)| ParamSpec::new(name, ParamKind::Number, None, told));
        points.chain(leans).chain(opens).collect()
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        longer_than(context, SNIP_CUT + HOLD + DRAW_OFF)?;
        let [reach, poise, bite, lift] = [
            offset(context, "reach")?,
            offset(context, "poise")?,
            offset(context, "bite")?,
            offset(context, "lift")?,
        ];
        let turns = [
            context.number("lean", 0.0),
            context.number("tilt", 0.0),
            context.number("dig", 0.0),
            context.number("roll", 0.0),
        ];
        let [gape, wide, shut, spring] = [
            stated(context, "gape")?,
            stated(context, "wide")?,
            stated(context, "shut")?,
            stated(context, "spring")?,
        ];
        let (start, end) = (context.start(), context.end());
        let (met, poised, set) =
            (start + APPROACH, start + APPROACH + POISE, start + SNIP_CUT - SNAP);
        let (cut, held) = (start + SNIP_CUT, start + SNIP_CUT + HOLD);
        let off = held + DRAW_OFF;
        for (prop, [reached, poising, biting, lifted]) in [
            (Prop::TranslateX, [reach.x, poise.x, bite.x, lift.x]),
            (Prop::TranslateY, [reach.y, poise.y, bite.y, lift.y]),
            (Prop::Rotate, turns),
        ] {
            let bitten = reached + poising + biting;
            context.change(
                TargetPath::Root(0),
                prop,
                vec![
                    Key::new(start, 0.0).eased(ARRIVE),
                    Key::new(met, reached).eased(SWAY),
                    Key::new(poised, reached + poising).eased(GLIDE),
                    Key::new(set, bitten),
                    Key::new(held, bitten).eased(SWAY),
                    Key::new(off, bitten + lifted).eased(GLIDE),
                    Key::new(end, 0.0),
                ],
            );
        }
        for (blade, way) in [("upper", 1.0), ("lower", -1.0)] {
            let (open, closed) = (way * (gape + wide), way * (gape + wide - shut));
            context.change(
                TargetPath::Part(0, blade.to_owned()),
                Prop::Rotate,
                vec![
                    Key::new(start, 0.0).eased(GLIDE),
                    Key::new(met, way * gape).eased(SWAY),
                    Key::new(poised, open),
                    Key::new(set, open).eased(GRAVITY),
                    Key::new(cut, closed),
                    Key::new(held, closed).eased(ARRIVE),
                    Key::new(off, closed + way * spring).eased(GLIDE),
                    Key::new(end, 0.0),
                ],
            );
        }
        Ok(())
    }
}

/// Cuts with a gouge, the one target, which pushes its edge under what it
/// cuts off. The gouge goes from where it waits by the offset `reach`,
/// turning by `lean` degrees, in 0.65 s, and sets its edge on what it cuts
/// by the offset `set`, turning by `dig` degrees, in 0.2 s, which ends
/// [`GOUGE_SET`] seconds into the step. It pushes through by the offset
/// `push` in 0.29 s, the way a thing falls, which ends the cut
/// [`GOUGE_CUT`] seconds into the step. It runs on by the offset `run` in
/// 0.16 s and goes back to where it waited by the end of the step. The way
/// back stretches with the step.
pub struct Gouge;

impl Animation for Gouge {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("gouge")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        let offsets = [
            ("reach", "Offset the gouge goes by to what it cuts."),
            ("set", "Offset the gouge sets its edge on what it cuts by."),
            ("push", "Offset the gouge pushes through what it cuts by."),
            ("run", "Offset the gouge runs on by after the cut."),
        ];
        let turns = [
            ("lean", "Degrees the gouge turns by on its way."),
            ("dig", "Degrees the gouge turns by as it sets its edge."),
        ];
        let points = offsets
            .into_iter()
            .map(|(name, told)| ParamSpec::new(name, ParamKind::Offset, None, told));
        let leans = turns
            .into_iter()
            .map(|(name, told)| ParamSpec::new(name, ParamKind::Number, Some(0.0.into()), told));
        points.chain(leans).collect()
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        longer_than(context, GOUGE_CUT + RUN_ON)?;
        let [reach, set, push, run] = [
            offset(context, "reach")?,
            offset(context, "set")?,
            offset(context, "push")?,
            offset(context, "run")?,
        ];
        let (lean, dig) = (context.number("lean", 0.0), context.number("dig", 0.0));
        let (start, end) = (context.start(), context.end());
        let (met, edged, cut) = (start + APPROACH, start + GOUGE_SET, start + GOUGE_CUT);
        for (prop, [reached, setting, pushed, ran]) in [
            (Prop::TranslateX, [reach.x, set.x, push.x, run.x]),
            (Prop::TranslateY, [reach.y, set.y, push.y, run.y]),
            (Prop::Rotate, [lean, dig, 0.0, 0.0]),
        ] {
            let through = reached + setting + pushed;
            context.change(
                TargetPath::Root(0),
                prop,
                vec![
                    Key::new(start, 0.0).eased(ARRIVE),
                    Key::new(met, reached).eased(SWAY),
                    Key::new(edged, reached + setting).eased(GRAVITY),
                    Key::new(cut, through).eased(ARRIVE),
                    Key::new(cut + RUN_ON, through + ran).eased(GLIDE),
                    Key::new(end, 0.0),
                ],
            );
        }
        Ok(())
    }
}

/// Whirls the part `rotor` of its one target about its upright axis, the way
/// the rotor of a centrifuge drawn in section turns. Nothing the rotor draws
/// moves or dims, and the liquid of every vessel it carries is thrown away
/// from the axis. The rotor makes `turns` turns. It gathers its speed over
/// the first fifth of the step, keeps it, and loses it over the last fifth.
pub struct Whirl;

impl Animation for Whirl {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("rotor")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![ParamSpec::new("turns", ParamKind::Number, None, "Turns the rotor makes.")]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let turned = turning(context)?;
        context.whirl(TargetPath::Part(0, "rotor".into()), turned);
        Ok(())
    }
}

/// Twirls the part `rotor` of its one target about its pivot, the way the
/// rotor of a centrifuge seen from above turns, with whatever rides it. The
/// rotor makes `turns` turns at the pace of [`Whirl`], and nothing dims.
pub struct Twirl;

impl Animation for Twirl {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("rotor")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![ParamSpec::new("turns", ParamKind::Number, None, "Turns the rotor makes.")]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let turned = turning(context)?;
        context.set(TargetPath::Part(0, "rotor".into()), Prop::Rotate, turned);
        Ok(())
    }
}

/// Returns the keys of the degrees a rotor has turned by over the step of
/// `context`, in which it makes `turns` turns. It gathers its speed over the
/// first fifth of the step, keeps it, and loses it over the last fifth.
fn turning(context: &mut AnimationContext<'_>) -> Result<Vec<Key>, AnimError> {
    let angle = stated(context, "turns")? * 360.0;
    let gathered = SPIN_UP / (2.0 - 2.0 * SPIN_UP);
    Ok(vec![
        Key::new(context.start(), 0.0).eased(GATHER),
        Key::new(context.at(SPIN_UP), angle * gathered),
        Key::new(context.at(1.0 - SPIN_UP), angle * (1.0 - gathered)).eased(SPEND),
        Key::new(context.end(), angle),
    ])
}

/// Lets the surface of a liquid shimmer, the way the bath of an ultrasonic
/// cleaner does while it runs. Its two targets are the ripples of the
/// surface, each crest of the second where the first has a trough, each
/// pivoting on the flat surface. The first rises from that surface over the
/// first 0.2 s of the step. Every `swap` seconds from then the ripple that
/// shows gives way to the other in 0.01 s, and the one that shows when no
/// swap is left sinks back into the surface over the last 0.2 s.
pub struct Shimmer;

impl Animation for Shimmer {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("first"), TargetReq::new("second")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![ParamSpec::new(
            "swap",
            ParamKind::Number,
            None,
            "Seconds between two swaps of the ripples.",
        )]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let swap = stated(context, "swap")?;
        if swap < FLICKER {
            return Err(AnimError(format!("swaps every {swap} s, under {FLICKER} s")));
        }
        long_enough(context, 2.0 * STIR + swap)?;
        let (start, end) = (context.start(), context.end());
        let mut shown = [vec![Key::new(start, 1.0)], vec![Key::new(start, 0.0)]];
        let mut showing = 0;
        let mut swapped = start + STIR + swap;
        while swapped < end - STIR {
            for (index, keys) in shown.iter_mut().enumerate() {
                let before = if index == showing { 1.0 } else { 0.0 };
                keys.push(Key::new(swapped - FLICKER, before));
                keys.push(Key::new(swapped, 1.0 - before));
            }
            showing = 1 - showing;
            swapped += swap;
        }
        let mut heights = [vec![Key::new(start, 0.0), Key::new(start + STIR, 1.0)], Vec::new()];
        if showing == 1 {
            heights[1].push(Key::new(end - STIR, 1.0));
        } else {
            heights[0].push(Key::new(end - STIR, 1.0));
        }
        heights[showing].push(Key::new(end, 0.0));
        for (index, (opacity, height)) in shown.into_iter().zip(heights).enumerate() {
            context.set(TargetPath::Root(index), Prop::Opacity, opacity);
            context.set(TargetPath::Root(index), Prop::ScaleY, height);
        }
        Ok(())
    }
}

/// Lets things tremble where they lie, the way beads do on the floor of the
/// bath of an ultrasonic cleaner while it runs. Every `beat` seconds each
/// target swings to `reach` units on one side of where it lies and then on
/// the other, every third swing lifting it half that far, and it comes back
/// to where it lies at the end of the step. Neighbouring targets swing to
/// opposite sides and lift on different swings.
pub struct Tremble;

impl Animation for Tremble {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::at_least(vec![TargetReq::new("thing")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new("reach", ParamKind::Number, None, "Units a thing swings by."),
            ParamSpec::new("beat", ParamKind::Number, None, "Seconds between two swings."),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let (reach, beat) = (stated(context, "reach")?, stated(context, "beat")?);
        if beat < FLICKER {
            return Err(AnimError(format!("swings every {beat} s, under {FLICKER} s")));
        }
        long_enough(context, 2.0 * beat)?;
        let (start, end) = (context.start(), context.end());
        for index in 0..context.targets().len() {
            let mut across = vec![Key::new(start, 0.0).eased(SWAY)];
            let mut down = vec![Key::new(start, 0.0).eased(SWAY)];
            let (mut swing, mut instant) = (index, start + beat);
            while instant < end - beat + SAME_INSTANT {
                across.push(
                    Key::new(instant, if swing % 2 == 0 { reach } else { -reach }).eased(SWAY),
                );
                down.push(
                    Key::new(instant, if swing % 3 == 0 { -reach / 2.0 } else { 0.0 }).eased(SWAY),
                );
                swing += 1;
                instant += beat;
            }
            across.push(Key::new(end, 0.0));
            down.push(Key::new(end, 0.0));
            context.change(TargetPath::Root(index), Prop::TranslateX, across);
            context.change(TargetPath::Root(index), Prop::TranslateY, down);
        }
        Ok(())
    }
}

/// Walks on the six legs of an insect drawn from above, its parts `leg-0` to
/// `leg-2` down its right side and `leg-3` to `leg-5` down its left. Each leg
/// swings about its hip by `swing` degrees to either side of where it is
/// drawn, `strides` times over the step. Three legs swing against the other
/// three, the middle one of a side with the outer two of the other. The
/// insect itself stays where it is.
pub struct Walk;

impl Animation for Walk {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("insect")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new(
                "strides",
                ParamKind::Number,
                None,
                "Times a leg swings there and back, rounded to a whole number.",
            ),
            ParamSpec::new("swing", ParamKind::Number, None, "Degrees a leg swings by."),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let (strides, swing) = (stated(context, "strides")?.round(), stated(context, "swing")?);
        if strides < 1.0 {
            return Err(AnimError("needs at least one stride".to_owned()));
        }
        let (start, end) = (context.start(), context.end());
        let quarter = context.length() / (4.0 * strides);
        for leg in 0..2 * PAIRS {
            let ahead = if leg % 2 == 0 { swing } else { -swing };
            let mut keys = vec![Key::new(start, 0.0).eased(SWAY)];
            let (mut instant, mut by) = (start + quarter, ahead);
            while instant < end {
                keys.push(Key::new(instant, by).eased(SWAY));
                instant += 2.0 * quarter;
                by = -by;
            }
            keys.push(Key::new(end, 0.0));
            context.change(TargetPath::Part(0, format!("leg-{leg}")), Prop::Rotate, keys);
        }
        Ok(())
    }
}
