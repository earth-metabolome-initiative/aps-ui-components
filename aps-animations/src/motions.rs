//! Motions the scenes share. Each states the poses of its targets outright, and
//! its beats lie a fixed number of seconds from the two ends of its step, one
//! stretch between them taking whatever the step leaves.

use svgoat::{
    AnimError, Animation, AnimationContext, ParamKind, ParamSpec, ParamValue, Params, Point,
    Registry, Requirements, TargetPath, TargetReq,
    timeline::{Key, Prop},
};

use crate::curves::{ARRIVE, GLIDE, GRAVITY, SWAY};

/// Registers `frame`, `focus`, `shutter`, `print`, `still`, `sway` and `nod`.
pub fn register(registry: &mut Registry) {
    registry
        .register_animation("frame", Frame)
        .register_animation("focus", Focus)
        .register_animation("shutter", Shutter)
        .register_animation("print", Print)
        .register_animation("still", Still)
        .register_animation("sway", Sway)
        .register_animation("nod", Nod);
}

/// Seconds from the start of a `shutter` step to its shot.
pub const SHUT: f64 = WIDEN + CLOSE;

/// Seconds the brackets of a viewfinder take to close on their places.
const ARRIVAL: f64 = 0.6;
/// Seconds the brackets of a viewfinder take to leave the frame.
const LEAVING: f64 = 0.6;
/// Units outside the frame at which the brackets of a viewfinder wait.
const MARGIN: f64 = 10.0;
/// Units between the frame and a bracket that has left it.
const CLEARANCE: f64 = 1.0;
/// Units outside their places at which the brackets of a viewfinder appear.
const OPEN: f64 = 3.0;
/// Seconds the brackets of a viewfinder take to shrink to nothing.
const GONE: f64 = 0.25;
/// Seconds the brackets take to open before the shot.
const WIDEN: f64 = 0.2;
/// Seconds the brackets take to shut past their places.
const CLOSE: f64 = 0.12;
/// Seconds the brackets take to come back to their places after the shot.
const SETTLE: f64 = 0.3;
/// Units the brackets open by, and shut past their places by.
const PINCH: f64 = 2.0;
/// Seconds a thing takes to pop.
const POP: f64 = 0.32;
/// Seconds into a pop at which the thing is largest.
const SWELL: f64 = 0.18;
/// Size of a thing at the height of its pop.
const OVERSHOOT: f64 = 1.18;
/// Seconds the glint takes to shrink to nothing.
const FADE: f64 = 0.18;
/// Seconds a card takes to dip, swing and rest once it has landed.
const REST: f64 = 0.4;
/// Seconds after it lands at which a card is lowest.
const DIP_AT: f64 = 0.1;
/// Seconds after it lands at which a card has swung furthest.
const SWING_AT: f64 = 0.22;
/// Degrees a card is turned by as it appears.
const TURN: f64 = -14.0;
/// Degrees a card is turned by as it lands.
const TILT: f64 = -6.0;
/// Degrees a card swings to after it lands.
const SWING: f64 = 2.0;
/// Units a card dips by as it lands.
const DIP: f64 = 3.0;
/// Seconds a nod takes to land.
const STRIKE: f64 = 0.12;
/// Seconds a mark takes to open.
const OPENING: f64 = 0.26;
/// Seconds into its opening at which a mark is largest.
const GAPE: f64 = 0.12;
/// Size of a mark at the height of its opening.
const BULGE: f64 = 1.15;
/// Seconds under which two instants are one.
const SAME_INSTANT: f64 = 1e-9;

/// Refuses a step shorter than `beats` seconds.
fn long_enough(context: &AnimationContext<'_>, beats: f64) -> Result<(), AnimError> {
    if context.length() + SAME_INSTANT < beats {
        return Err(AnimError(format!("needs a step of at least {beats:.2} s")));
    }
    Ok(())
}

/// Sizes `path` by `keys` along both axes.
fn size(context: &mut AnimationContext<'_>, path: TargetPath, keys: Vec<Key>) {
    context.animate(path.clone(), Prop::ScaleX, keys.clone());
    context.animate(path, Prop::ScaleY, keys);
}

/// Returns a target in the role `role` that has every part the text
/// parameters `names` name.
fn with_parts(role: &'static str, params: &Params, names: &[&str]) -> TargetReq {
    names
        .iter()
        .filter_map(|name| {
            match params.get(name) {
                Some(ParamValue::Text(part)) if !part.is_empty() => Some(part.as_str()),
                _ => None,
            }
        })
        .fold(TargetReq::new(role), TargetReq::part)
}

/// Returns the part of the first target that the parameter `part` names, or
/// the whole of the target when the name is empty.
fn subject(context: &AnimationContext<'_>) -> TargetPath {
    match context.text("part", "") {
        "" => TargetPath::Root(0),
        part => TargetPath::Part(0, part.to_owned()),
    }
}

/// Returns the number the step gives the parameter `name`, which has no
/// default.
fn stated(context: &mut AnimationContext<'_>, name: &str) -> Result<f64, AnimError> {
    match context.param(name) {
        Some(ParamValue::Number(_) | ParamValue::Bind(_)) => Ok(context.number(name, 0.0)),
        _ => Err(AnimError(format!("needs the number `{name}`"))),
    }
}

/// A bracket of a viewfinder and the corner of the viewfinder it stands at.
struct Bracket {
    /// The bracket among the targets.
    path: TargetPath,
    /// Where the bracket stands when the viewfinder is closed.
    place: Point,
    /// Whether the bracket stands at the right of the viewfinder.
    east: bool,
    /// Whether the bracket stands at the bottom of the viewfinder.
    south: bool,
}

impl Bracket {
    /// Returns `reach` on the side of the viewfinder the bracket stands at,
    /// across and down.
    fn outward(&self, reach: f64) -> Point {
        Point::new(if self.east { reach } else { -reach }, if self.south { reach } else { -reach })
    }

    /// Returns the quarter turns that bring a north-west corner to the corner
    /// the bracket stands at.
    fn quarters(&self) -> f64 {
        match (self.east, self.south) {
            (false, false) => 0.0,
            (true, false) => 1.0,
            (true, true) => 2.0,
            (false, true) => 3.0,
        }
    }

    /// Turns the bracket to its corner from `instant` on.
    fn turn(&self, context: &mut AnimationContext<'_>, instant: f64) {
        if self.quarters() > 0.0 {
            context.animate(
                self.path.clone(),
                Prop::Rotate,
                vec![Key::new(instant, 90.0 * self.quarters())],
            );
        }
    }
}

/// Returns the brackets among the targets, from the target `first` on, each
/// with its corner of the box around their places.
fn brackets(context: &AnimationContext<'_>, first: usize) -> Vec<Bracket> {
    let places: Vec<Point> =
        context.targets().iter().skip(first).map(|bracket| bracket.placement.at).collect();
    let (low, high) = places.iter().fold(
        (
            Point::new(f64::INFINITY, f64::INFINITY),
            Point::new(f64::NEG_INFINITY, f64::NEG_INFINITY),
        ),
        |(low, high), place| {
            (
                Point::new(low.x.min(place.x), low.y.min(place.y)),
                Point::new(high.x.max(place.x), high.y.max(place.y)),
            )
        },
    );
    let middle = Point::new(f64::midpoint(low.x, high.x), f64::midpoint(low.y, high.y));
    (first..)
        .zip(places)
        .map(|(index, place)| {
            Bracket {
                path: TargetPath::Root(index),
                place,
                east: place.x > middle.x,
                south: place.y > middle.y,
            }
        })
        .collect()
}

/// Frames a subject with the brackets of a viewfinder, each drawn as a
/// north-west corner and placed at its corner of the viewfinder. The brackets
/// wait `margin` units outside the corners of the frame, turned to their
/// corners, close on their places, and leave the frame upwards and downwards at
/// the end of the step. The time they stay closed stretches with the step.
pub struct Frame;

impl Animation for Frame {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::at_least(vec![TargetReq::new("bracket")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![ParamSpec::new(
            "margin",
            ParamKind::Number,
            Some(MARGIN.into()),
            "Units outside the frame at which the brackets wait.",
        )]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        long_enough(context, ARRIVAL + LEAVING)?;
        let margin = context.number("margin", MARGIN);
        let view = context.view_box();
        let (start, end) = (context.start(), context.end());
        let (framed, leaves) = (start + ARRIVAL, end - LEAVING);
        let brackets = brackets(context, 0);
        let lowest =
            brackets.iter().map(|bracket| bracket.place.y).fold(f64::NEG_INFINITY, f64::max);
        for (bracket, target) in brackets.into_iter().zip(context.targets()) {
            let drawing = target.asset.info();
            let reach = target.placement.scale
                * (drawing.view_box.x + drawing.view_box.width - drawing.origin.x)
                    .max(drawing.view_box.y + drawing.view_box.height - drawing.origin.y);
            let leave = bracket.outward(view.y + view.height + CLEARANCE + reach - lowest);
            let away = Point::new(
                if bracket.east { view.x + view.width + margin } else { view.x - margin },
                if bracket.south { view.y + view.height + margin } else { view.y - margin },
            );
            bracket.turn(context, start);
            for (property, far, place) in [
                (Prop::TranslateX, away.x, bracket.place.x),
                (Prop::TranslateY, away.y, bracket.place.y),
            ] {
                context.animate(
                    bracket.path.clone(),
                    property,
                    vec![Key::new(start, far - place).eased(ARRIVE), Key::new(framed, 0.0)],
                );
            }
            context.animate(
                bracket.path,
                Prop::TranslateY,
                vec![Key::new(leaves, 0.0).eased(GLIDE), Key::new(end, leave.y)],
            );
        }
        Ok(())
    }
}

/// Focuses on a detail with the brackets of a viewfinder, each drawn as a
/// north-west corner and placed at its corner of the viewfinder. The brackets,
/// hidden until the step, pop `open` units outside their places, turned to
/// their corners, while they close on them, and shrink to nothing where they
/// stand at the end of the step. The time they stay closed stretches with the
/// step.
pub struct Focus;

impl Animation for Focus {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::at_least(vec![TargetReq::new("bracket")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![ParamSpec::new(
            "open",
            ParamKind::Number,
            Some(OPEN.into()),
            "Units outside their places at which the brackets appear.",
        )]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        long_enough(context, ARRIVAL + GONE)?;
        let open = context.number("open", OPEN);
        let (start, end) = (context.start(), context.end());
        for bracket in brackets(context, 0) {
            let away = bracket.outward(open);
            bracket.turn(context, start);
            for (property, away) in [(Prop::TranslateX, away.x), (Prop::TranslateY, away.y)] {
                context.animate(
                    bracket.path.clone(),
                    property,
                    vec![Key::new(start, away).eased(ARRIVE), Key::new(start + ARRIVAL, 0.0)],
                );
            }
            size(
                context,
                bracket.path.clone(),
                vec![
                    Key::new(start, 0.0).eased(ARRIVE),
                    Key::new(start + SWELL, OVERSHOOT).eased(SWAY),
                    Key::new(start + POP, 1.0),
                ],
            );
            size(
                context,
                bracket.path,
                vec![Key::new(end - GONE, 1.0).eased(GLIDE), Key::new(end, 0.0)],
            );
        }
        Ok(())
    }
}

/// Shoots a photograph with a glint and the brackets of a viewfinder closed on
/// their subject. The brackets open by `pinch` units, shut past their places by
/// as much at the shot, [`SHUT`] seconds into the step, and come back. The
/// glint, hidden until the shot, pops with it and shrinks to nothing at the end
/// of the step. The time the glint shows stretches with the step.
pub struct Shutter;

impl Animation for Shutter {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::at_least(vec![TargetReq::new("glint"), TargetReq::new("bracket")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![ParamSpec::new(
            "pinch",
            ParamKind::Number,
            Some(PINCH.into()),
            "Units the brackets open by, and shut past their places by.",
        )]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        long_enough(context, SHUT + POP + FADE)?;
        let pinch = context.number("pinch", PINCH);
        let (start, end) = (context.start(), context.end());
        let shot = start + SHUT;
        size(
            context,
            TargetPath::Root(0),
            vec![
                Key::new(shot, 0.0).eased(ARRIVE),
                Key::new(shot + SWELL, OVERSHOOT).eased(SWAY),
                Key::new(shot + POP, 1.0),
                Key::new(end - FADE, 1.0).eased(GLIDE),
                Key::new(end, 0.0),
            ],
        );
        for bracket in brackets(context, 1) {
            let wide = bracket.outward(pinch);
            for (property, wide) in [(Prop::TranslateX, wide.x), (Prop::TranslateY, wide.y)] {
                context.animate(
                    bracket.path.clone(),
                    property,
                    vec![
                        Key::new(start, 0.0).eased(SWAY),
                        Key::new(start + WIDEN, wide).eased(GRAVITY),
                        Key::new(shot, -wide).eased(SWAY),
                        Key::new(shot + SETTLE, 0.0),
                    ],
                );
            }
        }
        Ok(())
    }
}

/// Prints a photograph. The card, hidden until the step, grows from nothing at
/// the offset `from` while it falls along an arc to its place, where it dips,
/// swings and rests at the end of the step. The fall stretches with the step.
pub struct Print;

impl Animation for Print {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("card")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new(
                "from",
                ParamKind::Point,
                None,
                "Offset from its place at which the card appears.",
            ),
            ParamSpec::new(
                "turn",
                ParamKind::Number,
                Some(TURN.into()),
                "Degrees the card is turned by as it appears.",
            ),
            ParamSpec::new(
                "tilt",
                ParamKind::Number,
                Some(TILT.into()),
                "Degrees the card is turned by as it lands.",
            ),
            ParamSpec::new(
                "swing",
                ParamKind::Number,
                Some(SWING.into()),
                "Degrees the card swings to after it lands.",
            ),
            ParamSpec::new(
                "dip",
                ParamKind::Number,
                Some(DIP.into()),
                "Units the card dips by as it lands.",
            ),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        if context.length() < REST + SAME_INSTANT {
            return Err(AnimError(format!("needs a step longer than {REST:.2} s")));
        }
        let from =
            context.point("from").ok_or_else(|| AnimError("needs the point `from`".to_owned()))?;
        let turn = context.number("turn", TURN);
        let tilt = context.number("tilt", TILT);
        let swing = context.number("swing", SWING);
        let dip = context.number("dip", DIP);
        let (start, end) = (context.start(), context.end());
        let landed = end - REST;
        let card = TargetPath::Root(0);
        size(context, card.clone(), vec![Key::new(start, 0.0).eased(GLIDE), Key::new(landed, 1.0)]);
        context.animate(
            card.clone(),
            Prop::TranslateX,
            vec![Key::new(start, from.x).eased(GLIDE), Key::new(landed, 0.0)],
        );
        context.animate(
            card.clone(),
            Prop::TranslateY,
            vec![
                Key::new(start, from.y).eased(GRAVITY),
                Key::new(landed, 0.0).eased(ARRIVE),
                Key::new(landed + DIP_AT, dip).eased(SWAY),
                Key::new(end, 0.0),
            ],
        );
        context.animate(
            card,
            Prop::Rotate,
            vec![
                Key::new(start, turn).eased(GLIDE),
                Key::new(landed, tilt).eased(SWAY),
                Key::new(landed + SWING_AT, swing).eased(SWAY),
                Key::new(end, 0.0),
            ],
        );
        Ok(())
    }
}

/// Makes a copy the still of its subject. Every part of the copy holds, through
/// the whole scene, the pose the same part of the subject has at the start of
/// the step from the steps before this one. The length of the step plays no
/// part.
pub struct Still;

impl Animation for Still {
    fn requirements(&self, _: &Params) -> Requirements {
        Requirements::exactly(vec![TargetReq::new("copy"), TargetReq::new("subject")])
    }

    fn params(&self) -> Vec<ParamSpec> {
        Vec::new()
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let shot = context.start();
        for part in &context.target(1)?.asset.info().parts {
            let pose = context.pose_before(&TargetPath::Part(1, part.name.clone()), shot);
            for (property, held) in [
                (Prop::TranslateX, pose.translate_x),
                (Prop::TranslateY, pose.translate_y),
                (Prop::Rotate, pose.rotate),
                (Prop::ScaleX, pose.scale_x),
                (Prop::ScaleY, pose.scale_y),
                (Prop::SkewX, pose.skew_x),
            ] {
                if (held - property.neutral()).abs() > f64::EPSILON {
                    context.animate(
                        TargetPath::Part(0, part.name.clone()),
                        property,
                        vec![Key::new(shot, held)],
                    );
                }
            }
        }
        Ok(())
    }
}

/// Sways a thing in a breath of wind. The part of the target that the `part`
/// parameter names, or the whole of it when the name is empty, leans by `lean`
/// degrees at the middle of the step and is upright again at its end.
pub struct Sway;

impl Animation for Sway {
    fn requirements(&self, params: &Params) -> Requirements {
        Requirements::exactly(vec![with_parts("subject", params, &["part"])])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new(
                "lean",
                ParamKind::Number,
                None,
                "Degrees the thing leans by at the middle of the step.",
            ),
            ParamSpec::new(
                "part",
                ParamKind::Text,
                Some("".into()),
                "Part that leans, the whole of the thing when empty.",
            ),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let lean = stated(context, "lean")?;
        let path = subject(context);
        let (start, end) = (context.start(), context.end());
        context.animate(
            path,
            Prop::Rotate,
            vec![
                Key::new(start, 0.0).eased(SWAY),
                Key::new(f64::midpoint(start, end), lean).eased(SWAY),
                Key::new(end, 0.0),
            ],
        );
        Ok(())
    }
}

/// Nods a thing onto what it strikes. The part of the target that the `part`
/// parameter names, or the whole of it when the name is empty, turns by `dip`
/// degrees in the first beat of the step, the way a thing falls, and comes
/// back over the rest of the step. The part that `mark` names, hidden until
/// the nod lands, opens as it lands, past its size and back. The way back
/// stretches with the step.
pub struct Nod;

impl Animation for Nod {
    fn requirements(&self, params: &Params) -> Requirements {
        Requirements::exactly(vec![with_parts("subject", params, &["part", "mark"])])
    }

    fn params(&self) -> Vec<ParamSpec> {
        vec![
            ParamSpec::new(
                "dip",
                ParamKind::Number,
                None,
                "Degrees the thing turns by as it lands.",
            ),
            ParamSpec::new(
                "part",
                ParamKind::Text,
                Some("".into()),
                "Part that nods, the whole of the thing when empty.",
            ),
            ParamSpec::new(
                "mark",
                ParamKind::Text,
                Some("".into()),
                "Part that opens as the nod lands, none when empty.",
            ),
        ]
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        let mark = context.text("mark", "");
        long_enough(context, if mark.is_empty() { STRIKE } else { STRIKE + OPENING })?;
        let dip = stated(context, "dip")?;
        let (start, end) = (context.start(), context.end());
        let landed = start + STRIKE;
        context.animate(
            subject(context),
            Prop::Rotate,
            vec![
                Key::new(start, 0.0).eased(GRAVITY),
                Key::new(landed, dip).eased(SWAY),
                Key::new(end, 0.0),
            ],
        );
        if !mark.is_empty() {
            size(
                context,
                TargetPath::Part(0, mark.to_owned()),
                vec![
                    Key::new(landed, 0.0).eased(ARRIVE),
                    Key::new(landed + GAPE, BULGE).eased(SWAY),
                    Key::new(landed + OPENING, 1.0),
                ],
            );
        }
        Ok(())
    }
}
