//! The life of the habitat, what its three layers play around a photograph.
//! The plant, the tree and the grasses sway in the wind, the woodpecker pecks
//! the bark in bursts, the bee flies to the flower and feeds on it through the
//! shot, and the dragonfly takes the butterfly as the shot falls.

use svgoat::{
    AnimError, Animation, AnimationContext, Easing, ParamSpec, Params, Registry, Requirements,
    TargetPath, TargetReq,
    timeline::{Key, Prop},
};

use crate::curves::{GRAVITY, SWAY};

/// Registers `habitat-life`.
pub fn register(registry: &mut Registry) {
    registry.register_animation("habitat-life", Life);
}

/// Seconds the life lasts.
pub const LENGTH: f64 = 5.0;
/// Seconds into the life at which its photograph is shot, the dragonfly then a
/// few units short of the butterfly.
pub const SHOT: f64 = 1.72;

/// The layer of the tree, the grasses and the woodpecker among the targets.
const BACK: usize = 0;
/// The layer of the plant among the targets.
const PLANT: usize = 1;
/// The layer of the insects among the targets.
const FRONT: usize = 2;
/// The gusts of the wind, each the second it peaks at and the degrees a thing
/// of reach 1 leans by then.
const WIND: [(f64, f64); 7] =
    [(0.6, 1.2), (1.3, -0.5), (2.0, 0.8), (2.7, -0.6), (3.4, 1.0), (4.2, -0.5), (LENGTH, 0.0)];
/// What sways in the wind, each its layer, its part, the share of a gust it
/// leans by and the seconds it feels a gust late by.
const GIVES: [(usize, &str, f64, f64); 5] = [
    (PLANT, "top", 1.0, 0.0),
    (BACK, "crown", 0.9, 0.0),
    (BACK, "tall", 2.0, 0.1),
    (BACK, "ears", 1.6, 0.2),
    (BACK, "weeds", 2.5, 0.15),
];
/// Seconds at which the woodpecker starts a burst of strikes.
const PECK_BURSTS: [f64; 3] = [0.35, 2.05, 3.75];
/// Strikes of a burst.
const PECK_COUNT: u32 = 4;
/// Seconds a strike takes, and seconds from one strike to the next.
const PECK_BEAT: (f64, f64) = (0.07, 0.2);
/// Degrees the woodpecker turns by as it strikes.
const PECK_TURN: f64 = 6.5;
/// Share of its height the eye of the woodpecker keeps as it strikes.
const PECK_BLINK: f64 = 0.08;
/// Seconds between which the bee feeds on the flower.
const BEE_FEED: (f64, f64) = (1.15, 3.0);
/// The way of the bee, each leg the second it ends at and the shift across and
/// down it ends on.
const BEE_COURSE: [(f64, f64, f64); 8] = [
    (0.35, 0.0, 1.5),
    (0.8, 2.21, 11.14),
    (BEE_FEED.0, -7.29, 14.23),
    (BEE_FEED.1, -7.29, 14.23),
    (3.35, 2.0, 11.0),
    (3.9, 7.0, 2.0),
    (4.4, 6.0, -8.0),
    (LENGTH, 0.0, 0.0),
];
/// Seconds of one bob of the bee.
const BEE_BOB: f64 = LENGTH / 16.0;
/// Units down and degrees the bee bobs by.
const BEE_BOBBED: [f64; 2] = [-3.5, 6.0];
/// Share of its bob the bee keeps while it feeds.
const BEE_CALM: f64 = 0.2;
/// Seconds of one beat of the wings of the bee.
const BEE_BUZZ: f64 = 0.125;
/// Degrees the wings of the bee, which is drawn mirrored, turn by in a beat.
const BEE_WING_TURN: f64 = -22.0;
/// Where the butterfly is drawn.
const BUTTERFLY: (f64, f64) = (124.0, 108.0);
/// The way of the butterfly up to where the dragonfly takes it, each leg the
/// second it ends at and the shift across and down it ends on.
const BUTTERFLY_COURSE: [(f64, f64, f64); 3] =
    [(0.4, 16.0, -10.0), (0.8, 17.0, -30.0), (1.15, 0.0, -37.0)];
/// Seconds of one beat of the wings of the butterfly.
const BUTTERFLY_FLAP: f64 = LENGTH / 12.0;
/// Units down and degrees the butterfly sinks by as its wings rise.
const BUTTERFLY_SINK: [f64; 2] = [2.5, 6.0];
/// Share of their span the wings of the butterfly keep when folded.
const BUTTERFLY_FOLD: f64 = 0.35;
/// Where the dragonfly is drawn.
const DRAGONFLY: (f64, f64) = (27.0, 66.0);
/// Degrees of the way the dragonfly is drawn heading.
const DRAGONFLY_HEADING: f64 = -84.0;
/// Seconds between which the dragonfly drifts, and the units it drifts by.
const DRAGONFLY_DRIFT: (f64, f64, f64) = (0.2, 0.5, 4.0);
/// Seconds of one beat of a pair of wings of the dragonfly.
const DRAGONFLY_HUM: f64 = 0.2;
/// Share of their span the wings of the dragonfly keep when folded.
const DRAGONFLY_FOLD: f64 = 0.6;
/// Seconds between which the dragonfly turns onto its lane.
const HUNT_AIM: (f64, f64) = (0.8, 1.1);
/// Units the dragonfly backs by as it turns onto its lane.
const HUNT_BACK: f64 = 1.5;
/// Seconds the dragonfly takes to gather speed.
const HUNT_RUSH: f64 = 0.26;
/// The curve the dragonfly gathers speed on, by its two control points.
const HUNT_SURGE: (f32, f32, f32, f32) = (0.4, 0.0, 0.8, 0.6);
/// Units a second the dragonfly flies its lane at.
const HUNT_SPEED: f64 = 260.0;
/// Units the dragonfly has left to the butterfly at the shot.
const HUNT_LEFT: f64 = 9.4;
/// Units short of the butterfly at which the dragonfly takes it.
const HUNT_GRIP: f64 = 4.5;
/// Units past the right of the frame at which the dragonfly is gone.
const HUNT_AWAY: f64 = 24.0;
/// Seconds under which two instants are one.
const SAME_INSTANT: f64 = 1e-6;

/// The values a part holds at an instant, and the curve it reaches them on.
struct Stop<const VALUES: usize> {
    /// Seconds into the life.
    seconds: f64,
    /// The values held.
    values: [f64; VALUES],
    /// The curve from the stop before.
    easing: Easing,
}

/// The values a part holds over the life, from stop to stop, the first at its
/// start.
struct Track<const VALUES: usize> {
    /// The stops, in order.
    stops: Vec<Stop<VALUES>>,
    /// Seconds of the last stop.
    seconds: f64,
    /// Values of the last stop.
    values: [f64; VALUES],
}

impl<const VALUES: usize> Track<VALUES> {
    /// Returns a track that starts from `values`.
    fn starting(values: [f64; VALUES]) -> Self {
        Self {
            stops: vec![Stop { seconds: 0.0, values, easing: Easing::Linear }],
            seconds: 0.0,
            values,
        }
    }

    /// Reaches `values` at `seconds` on `easing`.
    fn to(mut self, seconds: f64, values: [f64; VALUES], easing: Easing) -> Self {
        self.stops.push(Stop { seconds, values, easing });
        self.seconds = seconds;
        self.values = values;
        self
    }

    /// Keeps the last values until `seconds`.
    fn hold(self, seconds: f64) -> Self {
        if seconds - self.seconds < SAME_INSTANT {
            return self;
        }
        let values = self.values;
        self.to(seconds, values, Easing::Linear)
    }

    /// Returns the keys of the value `value`, the life starting at `start`.
    fn keys(&self, value: usize, start: f64) -> Vec<Key> {
        let curves =
            self.stops.iter().skip(1).map(|stop| stop.easing.clone()).chain([Easing::Linear]);
        self.stops
            .iter()
            .zip(curves)
            .map(|(stop, easing)| Key::new(start + stop.seconds, stop.values[value]).eased(easing))
            .collect()
    }
}

/// Returns the lean of a thing in the wind, in degrees. It leans by `reach`
/// times each gust and feels it `late` seconds after, but for the last, which
/// ends with the life.
fn gusts(reach: f64, late: f64) -> Track<1> {
    WIND.into_iter().fold(Track::starting([0.0]), |track, (seconds, lean)| {
        let felt = if seconds < LENGTH { seconds + late } else { seconds };
        track.to(felt, [lean * reach], SWAY)
    })
}

/// Returns a value of the woodpecker, which leaves `rest` for `struck` with
/// every strike of its beak, each strike quick and each way back slower.
fn pecking(rest: f64, struck: f64) -> Track<1> {
    let (strike, beat) = PECK_BEAT;
    PECK_BURSTS
        .into_iter()
        .fold(Track::starting([rest]), |track, burst| {
            (0..PECK_COUNT).fold(track.hold(burst), |track, peck| {
                let start = burst + f64::from(peck) * beat;
                track.to(start + strike, [struck], GRAVITY).to(start + beat, [rest], SWAY)
            })
        })
        .hold(LENGTH)
}

/// Returns values that leave `rest` for `far` and come back once every
/// `period`, after `wait`, for as many whole beats as the life holds. `calm`
/// gives two seconds and the share of the way to `far` that the beats between
/// them keep.
fn beating<const VALUES: usize>(
    rest: [f64; VALUES],
    far: [f64; VALUES],
    period: f64,
    wait: f64,
    calm: Option<(f64, f64, f64)>,
) -> Track<VALUES> {
    let mut track = Track::starting(rest).hold(wait);
    for beat in 0_u32.. {
        let (middle, end) =
            (wait + (f64::from(beat) + 0.5) * period, wait + f64::from(beat + 1) * period);
        if end > LENGTH + SAME_INSTANT {
            break;
        }
        let share = match calm {
            Some((from, until, share)) if (from..=until).contains(&middle) => share,
            _ => 1.0,
        };
        let reached =
            core::array::from_fn(|value| rest[value] + (far[value] - rest[value]) * share);
        track = track.to(middle, reached, SWAY).to(end, rest, SWAY);
    }
    track
}

/// Returns a shift that sways from one place to the next along `legs`.
fn course(legs: &[(f64, f64, f64)]) -> Track<2> {
    legs.iter().fold(Track::starting([0.0, 0.0]), |track, &(seconds, across, down)| {
        track.to(seconds, [across, down], SWAY)
    })
}

/// Returns the shift and turn of the dragonfly and the shift of the butterfly
/// it takes. The butterfly flutters along its course to the place of the
/// strike. The dragonfly drifts, turns onto the straight lane to that place
/// while it backs a little, gathers speed and flies the lane at one speed,
/// through the butterfly and on to `exit`, the place across at which it is out
/// of the frame. It carries the butterfly off from the instant it reaches it.
fn hunt(exit: f64) -> (Track<3>, Track<2>) {
    let flutter = course(&BUTTERFLY_COURSE);
    let [across, down] = flutter.values;
    let (run, rise) = (BUTTERFLY.0 + across - DRAGONFLY.0, BUTTERFLY.1 + down - DRAGONFLY.1);
    let reach = run.hypot(rise);
    let ahead = (run / reach, rise / reach);
    let turn = rise.atan2(run).to_degrees() - DRAGONFLY_HEADING;
    let lane = |distance: f64| [distance * ahead.0, distance * ahead.1, turn];
    let (first_across, first_up, second_across, second_up) = HUNT_SURGE;
    let gathered = HUNT_SPEED * HUNT_RUSH * (1.0 - f64::from(second_across))
        / (1.0 - f64::from(second_up))
        - HUNT_BACK;
    let grip = reach - HUNT_GRIP;
    let away = (exit - DRAGONFLY.0) / ahead.0;
    let caught = SHOT + HUNT_LEFT / HUNT_SPEED;
    let rushed = caught - (grip - gathered) / HUNT_SPEED;
    let gone = caught + (away - grip) / HUNT_SPEED;
    let (start, end, drift) = DRAGONFLY_DRIFT;
    let idle = DRAGONFLY_HEADING.to_radians();
    let chase = Track::starting([0.0; 3])
        .hold(start)
        .to(end, [drift * idle.cos(), drift * idle.sin(), 0.0], SWAY)
        .hold(HUNT_AIM.0)
        .to(HUNT_AIM.1, lane(-HUNT_BACK), SWAY)
        .hold(rushed - HUNT_RUSH)
        .to(
            rushed,
            lane(gathered),
            Easing::CubicBezier(first_across, first_up, second_across, second_up),
        )
        .to(gone, lane(away), Easing::Linear);
    let carried = HUNT_SPEED * (gone - caught);
    let flutter = flutter.hold(caught).to(
        gone,
        [across + carried * ahead.0, down + carried * ahead.1],
        Easing::Linear,
    );
    (chase, flutter)
}

/// Gives the part `part` of the layer `layer` the values of `track`, one
/// property for each value.
fn play<const VALUES: usize>(
    context: &mut AnimationContext<'_>,
    layer: usize,
    part: &str,
    properties: [Prop; VALUES],
    track: &Track<VALUES>,
) {
    let start = context.start();
    for (value, property) in properties.into_iter().enumerate() {
        context.animate(
            TargetPath::Part(layer, part.to_owned()),
            property,
            track.keys(value, start),
        );
    }
}

/// Plays the life of the habitat on its three layers, the back, the plant and
/// the front, over a step of [`LENGTH`] seconds. Nothing stops for the
/// photograph, which is shot [`SHOT`] seconds into the step.
pub struct Life;

impl Animation for Life {
    fn requirements(&self, _: &Params) -> Requirements {
        let layer = |role, parts: &[&str]| {
            parts.iter().fold(TargetReq::new(role), |layer, part| layer.part(*part))
        };
        Requirements::exactly(vec![
            layer("back", &["crown", "tall", "ears", "weeds", "woodpecker", "woodpecker-eye"]),
            layer("plant", &["top"]),
            layer(
                "front",
                &[
                    "bee",
                    "bee-wave",
                    "bee-wings",
                    "butterfly",
                    "butterfly-wave",
                    "butterfly-wings",
                    "dragonfly",
                    "dragonfly-fore",
                    "dragonfly-hind",
                ],
            ),
        ])
    }

    fn params(&self) -> Vec<ParamSpec> {
        Vec::new()
    }

    fn apply(&self, context: &mut AnimationContext<'_>) -> Result<(), AnimError> {
        if (context.length() - LENGTH).abs() > SAME_INSTANT {
            return Err(AnimError(format!("needs a step of {LENGTH:.2} s")));
        }
        for (layer, part, reach, late) in GIVES {
            play(context, layer, part, [Prop::Rotate], &gusts(reach, late));
        }
        play(context, BACK, "woodpecker", [Prop::Rotate], &pecking(0.0, PECK_TURN));
        play(context, BACK, "woodpecker-eye", [Prop::ScaleY], &pecking(1.0, PECK_BLINK));
        let shift = [Prop::TranslateX, Prop::TranslateY];
        let bob = [Prop::TranslateY, Prop::Rotate];
        play(context, FRONT, "bee", shift, &course(&BEE_COURSE));
        let calm = Some((BEE_FEED.0, BEE_FEED.1, BEE_CALM));
        play(context, FRONT, "bee-wave", bob, &beating([0.0; 2], BEE_BOBBED, BEE_BOB, 0.0, calm));
        let buzz = beating([0.0], [BEE_WING_TURN], BEE_BUZZ, 0.0, None);
        play(context, FRONT, "bee-wings", [Prop::Rotate], &buzz);
        let front = context.target(FRONT)?.placement;
        let view = context.view_box();
        let exit = (view.x + view.width + HUNT_AWAY - front.at.x) / front.scale + front.origin.x;
        let (chase, flutter) = hunt(exit);
        play(context, FRONT, "butterfly", shift, &flutter);
        let sink = beating([0.0; 2], BUTTERFLY_SINK, BUTTERFLY_FLAP, 0.0, None);
        play(context, FRONT, "butterfly-wave", bob, &sink);
        let flap = beating([1.0], [BUTTERFLY_FOLD], BUTTERFLY_FLAP, 0.0, None);
        play(context, FRONT, "butterfly-wings", [Prop::ScaleY], &flap);
        play(
            context,
            FRONT,
            "dragonfly",
            [Prop::TranslateX, Prop::TranslateY, Prop::Rotate],
            &chase,
        );
        let hum = |wait| beating([1.0], [DRAGONFLY_FOLD], DRAGONFLY_HUM, wait, None);
        play(context, FRONT, "dragonfly-fore", [Prop::ScaleY], &hum(0.0));
        play(context, FRONT, "dragonfly-hind", [Prop::ScaleY], &hum(DRAGONFLY_HUM / 2.0));
        Ok(())
    }
}
