//! Motions the scenes share. Each states the poses of its targets outright, and
//! its beats lie a fixed number of seconds from the two ends of its step, one
//! stretch between them taking whatever the step leaves.

use svgoat::{
    AnimError, Animation, AnimationContext, ParamKind, ParamSpec, ParamValue, Params, Registry,
    Requirements, TargetPath, TargetReq,
    timeline::{Key, Prop},
};

use crate::curves::{ARRIVE, SWAY};

/// Registers `unfold` and `drift`.
pub fn register(registry: &mut Registry) {
    registry.register_animation("unfold", Unfold).register_animation("drift", Drift);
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

/// Unfolds a part of a thing from flat. The part `part` lies shut on the line
/// across its pivot until the step. It opens past its size down in 0.16 s and
/// settles at it, and the settling stretches with the step.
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
        vec![ParamSpec::new("part", ParamKind::Text, None, "Part that unfolds about its pivot.")]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let part = context.text("part", "");
        if part.is_empty() {
            return Err(AnimError("needs the text `part`".to_owned()));
        }
        if context.length() < SWELL + SAME_INSTANT {
            return Err(AnimError(format!("needs a step longer than {SWELL:.2} s")));
        }
        let start = context.start();
        context.animate(
            TargetPath::Part(0, part.to_owned()),
            Prop::ScaleY,
            vec![
                Key::new(start, 0.0).eased(ARRIVE),
                Key::new(start + SWELL, OVERSHOOT).eased(SWAY),
                Key::new(context.end(), 1.0),
            ],
        );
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
        if context.length() < LEG + SAME_INSTANT {
            return Err(AnimError(format!("needs a step longer than {LEG:.2} s")));
        }
        let [via, to] = ["via", "to"].map(|name| {
            context.point(name).ok_or_else(|| AnimError(format!("needs the point `{name}`")))
        });
        let (via, to) = (via?, to?);
        let (swirl, turn) = (context.number("swirl", 0.0), context.number("turn", 0.0));
        let (start, end) = (context.start(), context.end());
        for index in 0..context.targets().len() {
            let flake = TargetPath::Root(index);
            for prop in [Prop::ScaleX, Prop::ScaleY] {
                context.animate(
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
                context.animate(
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
