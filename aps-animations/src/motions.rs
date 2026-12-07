//! Motions the scenes share. Each states the poses of its targets outright, and
//! its beats lie a fixed number of seconds from the two ends of its step, one
//! stretch between them taking whatever the step leaves.

use svgoat::{
    AnimError, Animation, AnimationContext, ParamKind, ParamSpec, ParamValue, Params, Point,
    Registry, Requirements, TargetPath, TargetReq,
    timeline::{Key, Prop},
};

use crate::curves::{ARRIVE, GLIDE, GRAVITY, SWAY};

/// Registers `wet`, `fold`, `wipe`, `toss` and `twinkle`.
pub fn register(registry: &mut Registry) {
    registry
        .register_animation("wet", Wet)
        .register_animation("fold", Fold)
        .register_animation("wipe", Wipe)
        .register_animation("toss", Toss)
        .register_animation("twinkle", Twinkle);
}

/// Seconds a bottle takes to come over what it wets, and to leave it.
const REACH: f64 = 0.35;
/// Seconds a bottle waits before its first squeeze, and between two squeezes.
const PAUSE: f64 = 0.1;
/// Seconds a squeeze takes to close.
const PRESS: f64 = 0.08;
/// Seconds a squeezed bottle takes to fill out again.
const RELEASE: f64 = 0.22;
/// Size across of a bottle at the height of a squeeze.
const SQUEEZE: f64 = 0.88;
/// Seconds a drop takes to grow at the mouth of a bottle.
const BEAD: f64 = 0.1;
/// Seconds a drop takes to fall.
const FALL: f64 = 0.2;
/// Seconds a drop takes to soak into what it wets.
const SOAK: f64 = 0.08;
/// Seconds a thing takes to rise again from under a drop.
const RISE: f64 = 0.22;
/// Units a thing gives by under what comes onto it.
const GIVE: f64 = 2.0;
/// Strokes of a wipe.
const STROKES: f64 = 2.0;
/// Seconds a cloth takes to hop back to where its stroke starts.
const HOP: f64 = 0.3;
/// Units a cloth rises by as it hops back.
const LIFT: f64 = 30.0;
/// Seconds a wiped thing takes to come back after a stroke.
const RECOVER: f64 = 0.2;
/// Seconds a thing takes to draw back before it is thrown.
const WINDUP: f64 = 0.12;
/// Seconds a thing takes to pop.
const POP: f64 = 0.32;
/// Seconds into a pop at which the thing is largest.
const SWELL: f64 = 0.18;
/// Size of a thing at the height of its pop.
const OVERSHOOT: f64 = 1.18;
/// Seconds between the pops of two glints.
const STAGGER: f64 = 0.14;
/// Seconds a glint takes to dim and shine again.
const BLINK: f64 = 0.3;
/// Size of a glint when it is dimmest.
const DIM: f64 = 0.5;
/// Seconds under which two instants are one.
const SAME_INSTANT: f64 = 1e-9;

/// Refuses a step shorter than `beats` seconds.
fn long_enough(context: &AnimationContext<'_>, beats: f64) -> Result<(), AnimError> {
    if context.length() + SAME_INSTANT < beats {
        return Err(AnimError(format!("needs a step of at least {beats:.2} s")));
    }
    Ok(())
}

/// Refuses a step that leaves no time after its `beats` seconds.
fn longer_than(context: &AnimationContext<'_>, beats: f64) -> Result<(), AnimError> {
    if context.length() < beats + SAME_INSTANT {
        return Err(AnimError(format!("needs a step longer than {beats:.2} s")));
    }
    Ok(())
}

/// Sizes `path` by `keys` along both axes.
fn size(context: &mut AnimationContext<'_>, path: TargetPath, keys: Vec<Key>) {
    context.animate(path.clone(), Prop::ScaleX, keys.clone());
    context.animate(path, Prop::ScaleY, keys);
}

/// Returns the number the step gives the parameter `name`, which has no
/// default.
fn stated(context: &mut AnimationContext<'_>, name: &str) -> Result<f64, AnimError> {
    match context.param(name) {
        Some(ParamValue::Number(_) | ParamValue::Bind(_)) => Ok(context.number(name, 0.0)),
        _ => Err(AnimError(format!("needs the number `{name}`"))),
    }
}

/// Returns the offset the step gives the parameter `name`, which has no
/// default.
fn offset(context: &AnimationContext<'_>, name: &str) -> Result<Point, AnimError> {
    context.point(name).ok_or_else(|| AnimError(format!("needs the point `{name}`")))
}

/// Wets a thing with drops squeezed from a bottle. The bottle stands over the
/// thing in the scene and waits at the offset `from`, upright. It comes over
/// the thing turned by `tilt` degrees and is squeezed once for each drop. A
/// drop, hidden until its squeeze, grows where it stands, falls by `fall` and
/// soaks into the thing, which gives under it. The bottle then goes back to
/// where it waited. The time it stays after its last squeeze stretches with the
/// step.
pub struct Wet;

impl Animation for Wet {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::at_least(vec![
            TargetReq::new("bottle"),
            TargetReq::new("subject"),
            TargetReq::new("drop"),
        ])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new(
                "from",
                ParamKind::Point,
                None,
                "Offset from its place at which the bottle waits.",
            ),
            ParamSpec::new(
                "tilt",
                ParamKind::Number,
                None,
                "Degrees the bottle is turned by over what it wets.",
            ),
            ParamSpec::new("fall", ParamKind::Number, None, "Units a drop falls by."),
            ParamSpec::new(
                "squeeze",
                ParamKind::Number,
                Some(SQUEEZE.into()),
                "Size across of the bottle at the height of a squeeze.",
            ),
            ParamSpec::new(
                "give",
                ParamKind::Number,
                Some(GIVE.into()),
                "Units the thing gives by under a drop.",
            ),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let from = offset(context, "from")?;
        let tilt = stated(context, "tilt")?;
        let fall = stated(context, "fall")?;
        let squeeze = context.number("squeeze", SQUEEZE);
        let give = context.number("give", GIVE);
        let (start, end) = (context.start(), context.end());
        let (over, leaves) = (start + REACH, end - REACH);
        let drops: Vec<(TargetPath, f64)> = (0_u32..)
            .zip(2..context.targets().len())
            .map(|(turn, index)| {
                let pressed = over + PAUSE + f64::from(turn) * (PRESS + RELEASE + PAUSE);
                (TargetPath::Root(index), pressed)
            })
            .collect();
        let last = drops.last().map_or(over, |&(_, pressed)| pressed);
        long_enough(context, last + PRESS + RELEASE + REACH - start)?;
        let (bottle, wetted) = (TargetPath::Root(0), TargetPath::Root(1));
        for (property, waiting, pouring, curve) in [
            (Prop::TranslateX, from.x, 0.0, GLIDE),
            (Prop::TranslateY, from.y, 0.0, ARRIVE),
            (Prop::Rotate, 0.0, tilt, GLIDE),
        ] {
            context.animate(
                bottle.clone(),
                property,
                vec![Key::new(start, waiting).eased(curve), Key::new(over, pouring)],
            );
            context.animate(
                bottle.clone(),
                property,
                vec![Key::new(leaves, 0.0).eased(GLIDE), Key::new(end, waiting - pouring)],
            );
        }
        for (drop, pressed) in drops {
            let (beaded, landed) = (pressed + BEAD, pressed + BEAD + FALL);
            context.animate(
                bottle.clone(),
                Prop::ScaleX,
                vec![
                    Key::new(pressed, 1.0).eased(ARRIVE),
                    Key::new(pressed + PRESS, squeeze).eased(SWAY),
                    Key::new(pressed + PRESS + RELEASE, 1.0),
                ],
            );
            size(
                context,
                drop.clone(),
                vec![Key::new(pressed, 0.0).eased(ARRIVE), Key::new(beaded, 1.0)],
            );
            size(
                context,
                drop.clone(),
                vec![Key::new(landed, 1.0).eased(GLIDE), Key::new(landed + SOAK, 0.0)],
            );
            context.animate(
                drop,
                Prop::TranslateY,
                vec![Key::new(beaded, 0.0).eased(GRAVITY), Key::new(landed, fall)],
            );
            context.animate(
                wetted.clone(),
                Prop::TranslateY,
                vec![
                    Key::new(landed, 0.0).eased(ARRIVE),
                    Key::new(landed + SOAK, give).eased(SWAY),
                    Key::new(landed + SOAK + RISE, 0.0),
                ],
            );
        }
        Ok(())
    }
}

/// Folds a part of a thing flat. The part `part` closes onto the line across
/// its pivot, its size down going to nothing over the step the way a thing
/// falls.
pub struct Fold;

impl Animation for Fold {
    fn requirements(&self, params: &Params) -> Requirements {
        let subject = TargetReq::new("subject");
        Requirements::exactly(vec![match params.get("part") {
            Some(ParamValue::Text(part)) => subject.part(part.as_str()),
            _ => subject,
        }])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![ParamSpec::new("part", ParamKind::Text, None, "Part that folds.")]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let part = context.text("part", "");
        if part.is_empty() {
            return Err(AnimError("needs the text `part`".to_owned()));
        }
        context.animate(
            TargetPath::Part(0, part.to_owned()),
            Prop::ScaleY,
            vec![Key::new(context.start(), 1.0).eased(GRAVITY), Key::new(context.end(), 0.0)],
        );
        Ok(())
    }
}

/// Wipes a thing with a cloth. The cloth goes along the thing by the offset
/// `stroke`, `strokes` times, and the thing gives by `give` units the way of
/// the stroke under each. Between two strokes the cloth hops back in 0.3 s,
/// rising by `lift` on its way. The thing comes back from the last stroke in
/// the last 0.2 s of the step, and the cloth stays where that stroke ends. The
/// strokes stretch with the step.
pub struct Wipe;

impl Animation for Wipe {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("cloth"), TargetReq::new("subject")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new(
                "stroke",
                ParamKind::Point,
                None,
                "Offset the cloth goes by in a stroke.",
            ),
            ParamSpec::new("strokes", ParamKind::Number, Some(STROKES.into()), "Strokes."),
            ParamSpec::new(
                "lift",
                ParamKind::Number,
                Some(LIFT.into()),
                "Units the cloth rises by as it hops back.",
            ),
            ParamSpec::new(
                "give",
                ParamKind::Number,
                Some(GIVE.into()),
                "Units the thing gives by under a stroke.",
            ),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let stroke = offset(context, "stroke")?;
        let reach = stroke.x.hypot(stroke.y);
        if reach <= 0.0 {
            return Err(AnimError("needs a `stroke` that leads somewhere".to_owned()));
        }
        let strokes = context.number("strokes", STROKES);
        if strokes < 1.0 || strokes.fract() > 0.0 {
            return Err(AnimError("needs a whole number of strokes, one or more".to_owned()));
        }
        let lift = context.number("lift", LIFT);
        let give = context.number("give", GIVE) / reach;
        let hops = HOP * (strokes - 1.0);
        longer_than(context, hops + RECOVER)?;
        let length = (context.length() - hops - RECOVER) / strokes;
        let (cloth, wiped) = (TargetPath::Root(0), TargetPath::Root(1));
        for index in (0_u32..).map(f64::from).take_while(|&index| index < strokes) {
            let begins = context.start() + index * (length + HOP);
            let ends = begins + length;
            let returns = index + 1.0 < strokes;
            for (property, across) in [(Prop::TranslateX, stroke.x), (Prop::TranslateY, stroke.y)]
                .into_iter()
                .filter(|&(_, across)| across.abs() > 0.0)
            {
                context.animate(
                    cloth.clone(),
                    property,
                    vec![Key::new(begins, 0.0).eased(GLIDE), Key::new(ends, across)],
                );
                if returns {
                    context.animate(
                        cloth.clone(),
                        property,
                        vec![Key::new(ends, 0.0).eased(SWAY), Key::new(ends + HOP, -across)],
                    );
                }
                context.animate(
                    wiped.clone(),
                    property,
                    vec![
                        Key::new(begins, 0.0).eased(GLIDE),
                        Key::new(ends, give * across).eased(SWAY),
                        Key::new(ends + RECOVER, 0.0),
                    ],
                );
            }
            if returns {
                context.animate(
                    cloth.clone(),
                    Prop::TranslateY,
                    vec![
                        Key::new(ends, 0.0).eased(SWAY),
                        Key::new(ends + HOP / 2.0, -lift).eased(SWAY),
                        Key::new(ends + HOP, 0.0),
                    ],
                );
            }
        }
        Ok(())
    }
}

/// Throws a thing away. It draws back by the offset `back`, turning by `cock`
/// degrees, in 0.12 s, and flies the way a thing falls to the offset `to` from
/// where it stood, which it reaches turned by `turn` degrees. The flight
/// stretches with the step.
pub struct Toss;

impl Animation for Toss {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("subject")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new(
                "back",
                ParamKind::Point,
                None,
                "Offset the thing draws back by before it is thrown.",
            ),
            ParamSpec::new(
                "cock",
                ParamKind::Number,
                Some(0.0.into()),
                "Degrees the thing turns by as it draws back.",
            ),
            ParamSpec::new(
                "to",
                ParamKind::Point,
                None,
                "Offset from where it stood at which the thing ends.",
            ),
            ParamSpec::new(
                "turn",
                ParamKind::Number,
                Some(0.0.into()),
                "Degrees the thing is turned by where it ends.",
            ),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        longer_than(context, WINDUP)?;
        let (back, to) = (offset(context, "back")?, offset(context, "to")?);
        let cock = context.number("cock", 0.0);
        let turn = context.number("turn", 0.0);
        let (start, end) = (context.start(), context.end());
        for (property, drawn, landed) in [
            (Prop::TranslateX, back.x, to.x),
            (Prop::TranslateY, back.y, to.y),
            (Prop::Rotate, cock, turn),
        ] {
            context.animate(
                TargetPath::Root(0),
                property,
                vec![
                    Key::new(start, 0.0).eased(SWAY),
                    Key::new(start + WINDUP, drawn).eased(GRAVITY),
                    Key::new(end, landed),
                ],
            );
        }
        Ok(())
    }
}

/// Makes glints twinkle one after another. Each glint, hidden until then, pops
/// `stagger` seconds after the one before it. Later it dims to `dim` of its
/// size and shines again in 0.3 s, the last glint at the end of the step. The
/// time between the pop of a glint and its dimming stretches with the step.
pub struct Twinkle;

impl Animation for Twinkle {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::at_least(vec![TargetReq::new("glint")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new(
                "stagger",
                ParamKind::Number,
                Some(STAGGER.into()),
                "Seconds between the pops of two glints.",
            ),
            ParamSpec::new(
                "dim",
                ParamKind::Number,
                Some(DIM.into()),
                "Size of a glint when it is dimmest.",
            ),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let stagger = context.number("stagger", STAGGER);
        let dim = context.number("dim", DIM);
        let (start, end) = (context.start(), context.end());
        let glints: Vec<(TargetPath, f64)> = (0_u32..)
            .zip(0..context.targets().len())
            .map(|(turn, index)| (TargetPath::Root(index), start + f64::from(turn) * stagger))
            .collect();
        let last = glints.last().map_or(start, |&(_, popped)| popped);
        long_enough(context, last + POP + BLINK - start)?;
        let lit = end - BLINK - last;
        for (glint, popped) in glints {
            size(
                context,
                glint.clone(),
                vec![
                    Key::new(popped, 0.0).eased(ARRIVE),
                    Key::new(popped + SWELL, OVERSHOOT).eased(SWAY),
                    Key::new(popped + POP, 1.0),
                ],
            );
            let dims = popped + lit;
            size(
                context,
                glint,
                vec![
                    Key::new(dims, 1.0).eased(SWAY),
                    Key::new(dims + BLINK / 2.0, dim).eased(SWAY),
                    Key::new(dims + BLINK, 1.0),
                ],
            );
        }
        Ok(())
    }
}
