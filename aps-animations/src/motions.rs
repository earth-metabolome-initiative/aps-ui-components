//! Motions the scenes share. Each states the poses of its targets outright, and
//! its beats lie a fixed number of seconds from the two ends of its step, one
//! stretch between them taking whatever the step leaves.

use svgoat::{
    AnimError, Animation, AnimationContext, ParamKind, ParamSpec, ParamValue, Params, Registry,
    Requirements, TargetPath, TargetReq,
    timeline::{Key, Prop},
};

use crate::curves::{ARRIVE, SWAY};

/// Registers `unfold`.
pub fn register(registry: &mut Registry) {
    registry.register_animation("unfold", Unfold);
}

/// Seconds a part takes to open past its size.
const SWELL: f64 = 0.16;
/// Size down of a part at the height of its opening.
const OVERSHOOT: f64 = 1.07;
/// Seconds under which two instants are one.
const SAME_INSTANT: f64 = 1e-9;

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
