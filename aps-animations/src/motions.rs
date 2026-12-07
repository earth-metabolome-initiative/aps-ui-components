//! Motions the scenes share. Each states the poses of its targets outright, and
//! its beats lie a fixed number of seconds from the two ends of its step, one
//! stretch between them taking whatever the step leaves.

use svgoat::{
    AnimError, Animation, AnimationContext, ParamKind, ParamSpec, ParamValue, Params, Point,
    Registry, Requirements, TargetPath, TargetReq,
    timeline::{Key, Prop},
};

use crate::curves::{ARRIVE, GLIDE, GRAVITY, SWAY};

/// Registers `slice`, `recoil` and `catch`.
pub fn register(registry: &mut Registry) {
    registry
        .register_animation("slice", Slice)
        .register_animation("recoil", Recoil)
        .register_animation("catch", Catch);
}

/// Units a thing gives by under what comes onto it.
const GIVE: f64 = 2.0;
/// Seconds a blade takes to reach what it cuts.
const APPROACH: f64 = 0.65;
/// Seconds a blade takes to press into what it cuts.
const BITE: f64 = 0.2;
/// Seconds a blade takes to draw through what it cuts.
const DRAW: f64 = 0.29;
/// Seconds a blade takes to lift off what it has cut.
const WITHDRAW: f64 = 0.16;
/// Seconds from the start of a `slice` step to its cut.
pub const CUT: f64 = APPROACH + BITE + DRAW;
/// Seconds a thing takes to kick as it is let go.
const KICK: f64 = 0.12;
/// Where each swing after a kick ends, against the kick.
const SWINGS: [f64; 4] = [-0.64, 0.36, -0.16, 0.0];
/// Seconds a caught thing takes to sink into what catches it.
const SINK: f64 = 0.1;
/// Seconds a caught thing and what catches it take to settle.
const SETTLE: f64 = 0.3;
/// Degrees a caught thing rocks by as it lands.
const ROCK: f64 = 5.0;
/// Seconds under which two instants are one.
const SAME_INSTANT: f64 = 1e-9;

/// Refuses a step that leaves no time after its `beats` seconds.
fn longer_than(context: &AnimationContext<'_>, beats: f64) -> Result<(), AnimError> {
    if context.length() < beats + SAME_INSTANT {
        return Err(AnimError(format!("needs a step longer than {beats:.2} s")));
    }
    Ok(())
}

/// Returns the number the step gives the parameter `name`, which has no
/// default.
fn stated(context: &mut AnimationContext<'_>, name: &str) -> Result<f64, AnimError> {
    match context.param(name) {
        Some(ParamValue::Number(_) | ParamValue::Bind(_)) => Ok(context.number(name, 0.0)),
        _ => Err(AnimError(format!("needs the number `{name}`"))),
    }
}

/// Returns a target in the role `role` that has the part the text parameter
/// `part` names, when the step names one.
fn with_part(role: &'static str, params: &Params) -> TargetReq {
    let target = TargetReq::new(role);
    match params.get("part") {
        Some(ParamValue::Text(part)) if !part.is_empty() => target.part(part.as_str()),
        _ => target,
    }
}

/// Returns the part of the first target that the parameter `part` names, or
/// the whole of the target when the name is empty.
fn subject(context: &AnimationContext<'_>) -> TargetPath {
    match context.text("part", "") {
        "" => TargetPath::Root(0),
        part => TargetPath::Part(0, part.to_owned()),
    }
}

/// Returns the offset the step gives the parameter `name`, which has no
/// default.
fn offset(context: &AnimationContext<'_>, name: &str) -> Result<Point, AnimError> {
    context.point(name).ok_or_else(|| AnimError(format!("needs the point `{name}`")))
}

/// Cuts a thing with a blade. The blade goes from where it waits by the offset
/// `reach`, turning by `lean` degrees, in 0.65 s. It presses in by the offset
/// `press`, turning by `dig` degrees, in 0.2 s, and draws through by the
/// offset `draw` in 0.29 s, which ends the cut [`CUT`] seconds into the step.
/// It lifts off by the offset `lift`, turning by `roll` degrees, in 0.16 s,
/// and goes back to where it waited. The way back stretches with the step.
pub struct Slice;

impl Animation for Slice {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("blade")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new(
                "reach",
                ParamKind::Point,
                None,
                "Offset the blade goes by to what it cuts.",
            ),
            ParamSpec::new(
                "lean",
                ParamKind::Number,
                Some(0.0.into()),
                "Degrees the blade turns by on its way.",
            ),
            ParamSpec::new("press", ParamKind::Point, None, "Offset the blade presses in by."),
            ParamSpec::new(
                "dig",
                ParamKind::Number,
                Some(0.0.into()),
                "Degrees the blade turns by as it presses in.",
            ),
            ParamSpec::new("draw", ParamKind::Point, None, "Offset the blade draws through by."),
            ParamSpec::new("lift", ParamKind::Point, None, "Offset the blade lifts off by."),
            ParamSpec::new(
                "roll",
                ParamKind::Number,
                Some(0.0.into()),
                "Degrees the blade turns by as it lifts off.",
            ),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        longer_than(context, CUT + WITHDRAW)?;
        let (reach, press) = (offset(context, "reach")?, offset(context, "press")?);
        let (draw, lift) = (offset(context, "draw")?, offset(context, "lift")?);
        let lean = context.number("lean", 0.0);
        let dig = context.number("dig", 0.0);
        let roll = context.number("roll", 0.0);
        let (start, end) = (context.start(), context.end());
        let (met, pressed, cut) = (start + APPROACH, start + APPROACH + BITE, start + CUT);
        for (property, beats) in [
            (Prop::TranslateX, [reach.x, press.x, draw.x, lift.x]),
            (Prop::TranslateY, [reach.y, press.y, draw.y, lift.y]),
            (Prop::Rotate, [lean, dig, 0.0, roll]),
        ] {
            let [reached, pressing, drawn, lifted] = beats;
            context.animate(
                TargetPath::Root(0),
                property,
                vec![
                    Key::new(start, 0.0).eased(ARRIVE),
                    Key::new(met, reached).eased(SWAY),
                    Key::new(pressed, reached + pressing).eased(GRAVITY),
                    Key::new(cut, reached + pressing + drawn).eased(ARRIVE),
                    Key::new(cut + WITHDRAW, reached + pressing + drawn + lifted).eased(GLIDE),
                    Key::new(end, 0.0),
                ],
            );
        }
        Ok(())
    }
}

/// Lets a thing spring back from what held it. The part of the target that
/// the `part` parameter names, or the whole of it when the name is empty,
/// turns by `kick` degrees in 0.12 s and swings back four times, to 0.64 of
/// the kick the other way, to 0.36 of it, to 0.16 the other way and to rest.
/// The swings stretch with the step.
pub struct Recoil;

impl Animation for Recoil {
    fn requirements(&self, params: &Params) -> Requirements {
        Requirements::exactly(vec![with_part("subject", params)])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new(
                "kick",
                ParamKind::Number,
                None,
                "Degrees the thing turns by as it is let go.",
            ),
            ParamSpec::new(
                "part",
                ParamKind::Text,
                Some("".into()),
                "Part that springs back, the whole of the thing when empty.",
            ),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        longer_than(context, KICK)?;
        let kick = stated(context, "kick")?;
        let kicked = context.start() + KICK;
        let swing = (context.end() - kicked) / 4.0;
        let mut keys =
            vec![Key::new(context.start(), 0.0).eased(ARRIVE), Key::new(kicked, kick).eased(SWAY)];
        keys.extend((1_u32..).zip(SWINGS).map(|(count, share)| {
            Key::new(kicked + f64::from(count) * swing, share * kick).eased(SWAY)
        }));
        context.animate(subject(context), Prop::Rotate, keys);
        Ok(())
    }
}

/// Catches a falling thing. The thing falls by the offset `by`, turning by
/// `turn` degrees, the way a thing falls, and lands 0.4 s before the end of
/// the step. It rocks by `rock` degrees in 0.1 s and back in 0.3 s, while
/// what catches it gives by `give` units and comes back. The fall stretches
/// with the step.
pub struct Catch;

impl Animation for Catch {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("load"), TargetReq::new("catcher")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new("by", ParamKind::Point, None, "Offset the thing falls by."),
            ParamSpec::new(
                "turn",
                ParamKind::Number,
                Some(0.0.into()),
                "Degrees the thing turns by as it falls.",
            ),
            ParamSpec::new(
                "rock",
                ParamKind::Number,
                Some(ROCK.into()),
                "Degrees the thing rocks by as it lands.",
            ),
            ParamSpec::new(
                "give",
                ParamKind::Number,
                Some(GIVE.into()),
                "Units what catches the thing gives by.",
            ),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        longer_than(context, SINK + SETTLE)?;
        let by = offset(context, "by")?;
        let turn = context.number("turn", 0.0);
        let rock = context.number("rock", ROCK);
        let give = context.number("give", GIVE);
        let (start, end) = (context.start(), context.end());
        let landed = end - SINK - SETTLE;
        let (load, catcher) = (TargetPath::Root(0), TargetPath::Root(1));
        for (property, fallen) in [(Prop::TranslateX, by.x), (Prop::TranslateY, by.y)] {
            context.animate(
                load.clone(),
                property,
                vec![Key::new(start, 0.0).eased(GRAVITY), Key::new(landed, fallen)],
            );
        }
        context.animate(
            load,
            Prop::Rotate,
            vec![
                Key::new(start, 0.0).eased(GRAVITY),
                Key::new(landed, turn).eased(ARRIVE),
                Key::new(landed + SINK, turn + rock).eased(SWAY),
                Key::new(end, turn),
            ],
        );
        context.animate(
            catcher,
            Prop::TranslateY,
            vec![
                Key::new(landed, 0.0).eased(ARRIVE),
                Key::new(landed + SINK, give).eased(SWAY),
                Key::new(end, 0.0),
            ],
        );
        Ok(())
    }
}
