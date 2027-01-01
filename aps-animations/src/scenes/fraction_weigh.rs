//! The scene of a fraction of the dried sample taken into the grinding vial.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Placeholder, SceneBuilder, StandardScene,
    state::PartState,
};

use super::{
    ARRIVE, DRAW_BACK, GLIDE, GRAVITY, Lab, SWAY, Stage,
    balance::{self, CHECK, HOVER, LEAN, LOADED, PAN},
    filter::{self, FOLDS, PACKET, UNFOLDS, hollowed},
    fitting,
    poses::Lies,
    sample::{Piece, WRAP},
    scanner::Scanner,
    vial::{self, SHARE},
};

/// Where the mouth of the filter stands while the packet rests on the pan.
const RESTS: [f64; 2] = [PAN[0], 74.325];
/// Where the tips of the tweezers wait above the frame before the first
/// piece, over the open filter and left of the tube, and beside the frame
/// between two pieces.
const WAITS: [[f64; 2]; 2] = [[262.0, -8.0], [262.0, 24.0]];
/// Degrees the tweezers are turned by as they come down, as they are level
/// and as they hold a piece over the vial.
pub(super) const TURNS: [f64; 3] = [14.0, -14.0, -56.0];
/// Width of the open tweezers against their drawing.
pub(super) const OPEN: f64 = 1.35;
/// Units the tweezers lift a piece out of the filter by.
const LIFT: f64 = 16.0;
/// How far down the frame the tips are at the top of their way.
const TOP: f64 = 14.0;
/// Where the tips hold a piece from the mouth of the vial, over it.
const OVER: [f64; 2] = [-2.0, -10.76];

/// How the tweezers take a piece of the dried sample.
struct Take {
    /// Where the piece lies in the open filter, under its mouth and behind
    /// its front wall, in the units of the drawing of the filter.
    lies: [f64; 2],
    /// Second at which the tweezers open over the vial.
    drops: f64,
}

/// How the tweezers take the pieces, in the order the vial
/// takes them. Each piece
/// lies with its top edge 3 units over the rim of the front wall.
const TAKES: [Take; 3] = [
    Take { lies: [3.0, 10.9], drops: 7.15 },
    Take { lies: [-26.0, 15.2], drops: 8.6 },
    Take { lies: [17.0, 9.2], drops: 10.05 },
];

/// A piece of the dried sample on its way from the filter into the vial.
struct Taken {
    /// The piece.
    piece: Piece,
    /// How the tweezers take it.
    take: &'static Take,
    /// Where the tips hold it, from its place, in the units of the vial.
    grip: [f64; 2],
    /// How it comes to lie in the vial.
    home: Lies,
}

/// Returns the pieces of the fraction in the order the vial takes them.
///
/// # Errors
/// [`BuildError`] when the drawing of a piece lacks where tweezers hold it.
fn fraction(Lab { stage, poses }: Lab<'_>) -> Result<Vec<Taken>, BuildError> {
    let pieces = stage.pieces().into_iter().zip(&TAKES).zip(&poses.dropped.pieces);
    pieces
        .map(|((piece, take), &home)| {
            Ok(Taken { grip: piece.grip(stage, "fraction-weigh")?, piece, take, home })
        })
        .collect()
}

impl Taken {
    /// Returns where the tips are in the frame while they hold the piece and
    /// it stands at `stands`.
    const fn tips(&self, [across, down]: [f64; 2]) -> [f64; 2] {
        [across + SHARE * self.grip[0], down + SHARE * self.grip[1]]
    }

    /// Returns where the tips take the piece inside the open filter.
    const fn taken(&self) -> [f64; 2] {
        self.tips(unfolded(self.take.lies))
    }
}

/// Second at which the packet leaves the pan.
const FREED: f64 = 0.5;
/// Seconds at which the packet lifts off the pan, draws back, is carried and
/// stands beside the balance.
const LEAVING: [f64; 4] = [0.4, 0.7, 0.85, 1.75];
/// Seconds between which the rack shows on the pan.
const RACKING: (f64, f64) = (2.0, 2.1);
/// Seconds between which the camera closes in on the filter.
const CLOSING: (f64, f64) = (1.85, 3.7);
/// Seconds at which the folds of the filter open, the last one wrapped
/// first.
const OPENING: [f64; 4] = [1.9, 2.35, 2.8, 3.25];
/// Seconds at which the tweezers come, are over the mouth of the filter,
/// reach the first piece inside it, have closed on it, lift it and are out of
/// the filter with it.
const PICKING: [f64; 6] = [3.5, 3.8, 3.95, 4.07, 4.1, 4.3];
/// Seconds at which the tweezers start up with the first piece, are level,
/// are at the top of their way and hold the piece over the vial.
const BRINGING: [f64; 4] = [4.55, 4.8, 5.15, 5.55];
/// Seconds between which the camera goes back to the balance.
const RETURNING: (f64, f64) = (4.3, 5.3);
/// Seconds between which the scanner reads the code of the vial.
const READING: (f64, f64) = (5.6, 7.05);
/// Seconds after the tweezers open at which a piece falls and lands.
const FALL: (f64, f64) = (0.03, 0.31);
/// Seconds after they open at which the tweezers are open, leave and wait
/// beside the frame.
const PARTING: [f64; 3] = [0.1, 0.15, 0.6];
/// Seconds before they open over the vial at which the tweezers close on the
/// next piece, have closed on it, come back and hold it over the vial.
const FETCHING: [f64; 4] = [0.85, 0.7, 0.6, 0.1];
/// Seconds between which the check pops.
const CONFIRMING: (f64, f64) = (11.0, 11.32);

/// Returns where a place of the open filter stands in the frame, the place
/// given from the mouth in the units of the drawing of the filter.
const fn unfolded([across, down]: [f64; 2]) -> [f64; 2] {
    [UNFOLDS[0] + PACKET * across, UNFOLDS[1] + PACKET * down]
}

/// Returns the offset `by` of the frame in the units of the drawing of the
/// filter, which what the filter holds moves in.
const fn filtered([across, down]: [f64; 2]) -> [f64; 2] {
    [across / PACKET, down / PACKET]
}

/// Returns the offset from the place `from` of the frame to the place `to`,
/// in the units of the vial.
fn within(from: [f64; 2], to: [f64; 2]) -> [f64; 2] {
    [(to[0] - from[0]) / SHARE, (to[1] - from[1]) / SHARE]
}

/// Adds the balance with its loaded pan, the open tube beside it, the packet
/// on the pan with the pieces of the fraction and of the rest inside it,
/// which the filter draws behind its front wall, the tweezers where they
/// wait, the rack with the vial, the scanner and the check.
fn staged<'a>(
    scene: SceneBuilder<'a>,
    stage: Stage<'_>,
    pieces: &[Taken],
    scanner: &Scanner,
) -> SceneBuilder<'a> {
    let [waits, _] = WAITS;
    let [steep, ..] = TURNS;
    let mut scene = balance::weighing(scene, LOADED).instance_spec(balance::tube()).instance_spec(
        fitting("filter", Placeholder::new("wrap").view("folding"), RESTS).scale(PACKET).role(WRAP),
    );
    for Taken { piece, take, .. } in pieces {
        scene = scene.instance_spec(piece.held_by("filter", hollowed(take.lies), SHARE / PACKET));
    }
    let scene = filter::rested(scene, stage).instance_spec(
        fitting("tweezers", "tweezers", waits).pose(PartState {
            rotate: steep,
            scale_x: OPEN,
            ..PartState::default()
        }),
    );
    let scene = vial::open(scene);
    scanner
        .placed(scene)
        .instance_spec(InstanceSpec::scene("check", "check", CHECK.0).scale(CHECK.1))
}

/// Adds the steps by which the packet lifts off the pan, which springs up
/// while the display swings, draws back and tilts, and travels to its place
/// left of the tube, the camera with it onto the frame between the two,
/// leaning on the way. The rack then shows on the pan, which takes its load.
fn unloaded(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [lifts, draws, leaves, stands] = LEAVING;
    let (back, tilt) = DRAW_BACK;
    let leans = f64::midpoint(leaves, stands);
    let travel = [UNFOLDS[0] - RESTS[0] + back, UNFOLDS[1] - RESTS[1] + HOVER];
    balance::freed(scene, FREED)
        .step(
            "tween",
            &["filter"],
            lifts,
            draws,
            Params::new().with("translate", [0.0, -HOVER]).with("easing", SWAY),
        )
        .step(
            "tween",
            &["filter"],
            draws,
            leaves,
            Params::new()
                .with("translate", [-back, 0.0])
                .with("rotate", -tilt)
                .with("easing", SWAY),
        )
        .step(
            "tween",
            &["filter"],
            leaves,
            stands,
            Params::new().with("translate", travel).with("easing", GLIDE),
        )
        .step("camera", &["between"], leaves, stands, Params::new().with("easing", GLIDE))
        .step(
            "tween",
            &["filter"],
            leaves,
            leans,
            Params::new().with("rotate", tilt + LEAN).with("easing", SWAY),
        )
        .step(
            "tween",
            &["filter"],
            leans,
            stands,
            Params::new().with("rotate", -LEAN).with("easing", SWAY),
        )
        .step(
            "fade",
            &["rack"],
            RACKING.0,
            RACKING.1,
            Params::new().with("to", 1.0).with("easing", "linear"),
        )
        .step(
            "tween",
            &["pan"],
            RACKING.0,
            RACKING.1,
            Params::new().with("translate", [0.0, LOADED]).with("easing", SWAY),
        )
}

/// Adds the steps by which the camera closes in on the frame between the
/// filter and the tube until the filter shows at the size of its drawing,
/// and the filter unfolds, the wrap played backwards. The pieces open with
/// the mouth that holds them.
fn opened(mut scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    scene = scene.step(
        "camera",
        &["between"],
        CLOSING.0,
        CLOSING.1,
        Params::new().with("zoom", 1.0 / PACKET).with("easing", GLIDE),
    );
    for ((open, turned), start) in FOLDS.into_iter().rev().zip(OPENING) {
        scene = filter::folded(scene, turned, open, start);
    }
    scene
}

/// Adds the step by which `thing` moves by `by` between the seconds `start`
/// and `end` on the curve `easing`.
fn shifted<'a>(
    scene: SceneBuilder<'a>,
    thing: &str,
    (start, end): (f64, f64),
    by: [f64; 2],
    easing: &str,
) -> SceneBuilder<'a> {
    scene.step(
        "tween",
        &[thing],
        start,
        end,
        Params::new().with("translate", by).with("easing", easing),
    )
}

/// Adds the step by which the tweezers move by `by` between the seconds
/// `start` and `end` on the curve `easing`, and the thing `held` with them,
/// both free in the frame.
pub(super) fn moved<'a>(
    scene: SceneBuilder<'a>,
    held: Option<&str>,
    span: (f64, f64),
    by: [f64; 2],
    easing: &str,
) -> SceneBuilder<'a> {
    let scene = shifted(scene, "tweezers", span, by, easing);
    match held {
        Some(piece) => shifted(scene, piece, span, by, easing),
        None => scene,
    }
}

/// Adds the steps by which the tips go from `from` to `to` between the
/// seconds `start` and `end`, by the top of their way midway, while the
/// tweezers turn by `turn` degrees, and the piece `held` with them.
fn swept<'a>(
    scene: SceneBuilder<'a>,
    held: Option<&str>,
    (start, end): (f64, f64),
    from: [f64; 2],
    to: [f64; 2],
    turn: f64,
) -> SceneBuilder<'a> {
    let midway = f64::midpoint(start, end);
    let scene = moved(scene, held, (start, end), [to[0] - from[0], 0.0], GLIDE);
    let scene = moved(scene, held, (start, midway), [0.0, TOP - from[1]], SWAY);
    moved(scene, held, (midway, end), [0.0, to[1] - TOP], SWAY).step(
        "tween",
        &["tweezers"],
        start,
        end,
        Params::new().with("rotate", turn).with("easing", SWAY),
    )
}

/// Adds the step by which the tweezers go `wide` times as wide between the
/// seconds `start` and `end`, on the curve `easing`.
pub(super) fn gripped<'a>(
    scene: SceneBuilder<'a>,
    (start, end): (f64, f64),
    wide: f64,
    easing: &str,
) -> SceneBuilder<'a> {
    scene.step(
        "tween",
        &["tweezers"],
        start,
        end,
        Params::new().with("scale", [wide, 1.0]).with("easing", easing),
    )
}

/// Adds the steps by which the tweezers come to above the mouth of the
/// filter, go down behind its front wall onto the first piece, close on it,
/// lift it out over the rim and carry it to above the mouth of the vial,
/// levelling and leaning on the way. The filter holds the tweezers while
/// their tips are inside it, and the piece after them, so the piece is drawn
/// over the tips. The tips end at `over_mouth` in the frame.
fn picked<'a>(scene: SceneBuilder<'a>, taken: &Taken, over_mouth: [f64; 2]) -> SceneBuilder<'a> {
    let [comes, dips, reaches, grips, lifts, leaves] = PICKING;
    let [rises, levels, tops, holds] = BRINGING;
    let [steep, level, leaning] = TURNS;
    let [waits, _] = WAITS;
    let (pick, first) = (taken.taken(), taken.piece.id);
    let over = [pick[0] - waits[0], pick[1] - LIFT - waits[1]];
    let scene = moved(scene, None, (comes, dips), over, GLIDE)
        .step("release", &[first], dips, dips, Params::new())
        .step("contain", &["tweezers", "filter"], dips, dips, Params::new())
        .step("contain", &[first, "filter"], dips, dips, Params::new());
    let scene = shifted(scene, "tweezers", (dips, reaches), filtered([0.0, LIFT]), SWAY);
    let scene = gripped(scene, (reaches, grips), 1.0 / OPEN, SWAY);
    let scene = moved(scene, Some(first), (lifts, leaves), filtered([0.0, -LIFT]), SWAY)
        .step("release", &["tweezers"], leaves, leaves, Params::new())
        .step("release", &[first], leaves, leaves, Params::new());
    let first = Some(first);
    let scene = moved(scene, first, (leaves, holds), [over_mouth[0] - pick[0], 0.0], GLIDE);
    let scene = moved(scene, first, (rises, tops), [0.0, TOP - pick[1] + LIFT], SWAY);
    moved(scene, first, (tops, holds), [0.0, over_mouth[1] - TOP], SWAY)
        .step(
            "tween",
            &["tweezers"],
            leaves,
            levels,
            Params::new().with("rotate", level - steep).with("easing", SWAY),
        )
        .step(
            "tween",
            &["tweezers"],
            levels,
            holds,
            Params::new().with("rotate", leaning - level).with("easing", SWAY),
        )
}

/// Adds the steps by which each piece is dropped into the vial. The tweezers
/// open over the mouth, the vial takes the piece, which falls to its place,
/// the pan and the rack give under it while the display swings, and the
/// tweezers leave by the right. They come back with the next piece, which
/// leaves the filter as they take it beside the frame. The tips let go at
/// `over_mouth` in the frame. The foot of the vial hangs at `hangs` in its
/// rack.
fn dropped<'a>(
    mut scene: SceneBuilder<'a>,
    pieces: &[Taken],
    over_mouth: [f64; 2],
    hangs: f64,
) -> SceneBuilder<'a> {
    let [_, away] = WAITS;
    let [_, level, leaning] = TURNS;
    for (count, taken) in pieces.iter().enumerate() {
        let Taken { piece, take, home: [lies, deep, turn], .. } = taken;
        if count > 0 {
            let [takes, shut, back, there] = FETCHING.map(|before| take.drops - before);
            let [across, down] = taken.taken();
            scene = gripped(scene, (takes, shut), 1.0 / OPEN, SWAY).step(
                "release",
                &[piece.id],
                takes,
                takes,
                Params::new(),
            );
            scene =
                shifted(scene, piece.id, (takes, shut), [away[0] - across, away[1] - down], SWAY);
            scene = swept(scene, Some(piece.id), (back, there), away, over_mouth, leaning - level);
        }
        let [open, leaves, gone] = PARTING.map(|after| take.drops + after);
        let (falls, lands) = (take.drops + FALL.0, take.drops + FALL.1);
        let fall = within(over_mouth, taken.tips(vial::stands(hangs, [*lies, *deep])));
        scene = gripped(scene, (take.drops, open), OPEN, ARRIVE).step(
            "contain",
            &[piece.id, "vial"],
            take.drops,
            take.drops,
            Params::new(),
        );
        scene = scene.step(
            "tween",
            &[piece.id],
            falls,
            lands,
            Params::new().with("translate", fall).with("rotate", *turn).with("easing", GRAVITY),
        );
        scene = balance::weighed(scene, &["rack"], LOADED, lands);
        scene = swept(scene, None, (leaves, gone), over_mouth, away, level - leaning);
    }
    scene
}

/// Composes the scene of a fraction of the dried sample taken into the
/// grinding vial. The packet lifts off the pan, which springs up, and travels
/// to its place left of the open tube, the camera with it. The camera closes
/// in on the filter and the tube while the filter unfolds, the wrap played
/// backwards, and the pieces of the dried sample show low in its mouth,
/// behind its front wall. Meanwhile the rack with the vial shows on the pan.
/// Tweezers come down left of the tube into the filter, take the first piece
/// out over the rim and carry it to above the mouth of the vial, the camera
/// going back to the balance with them. The scanner reads the code of the
/// vial. The tweezers drop the piece and fetch the two others one after the
/// other. Under each the pan and the rack give while the display swings and
/// settles, and the check confirms. The rest of the dried sample stays in the
/// open filter.
///
/// # Errors
/// [`BuildError`] when the stage lacks a drawing, an animation or a role, or
/// what fills a key lacks what the scene uses of it.
pub fn fraction_weigh(lab: Lab<'_>) -> Result<Built<StandardScene>, BuildError> {
    let stage = lab.stage;
    let [across, down] = vial::mouth(stage, "fraction-weigh")?;
    let over_mouth = [across + OVER[0], down + OVER[1]];
    let hangs = vial::hangs(stage, "fraction-weigh")?;
    let scanner = vial::scanner(stage, "fraction-weigh", hangs)?;
    let pieces = fraction(lab)?;
    let scene = stage
        .scene("fraction-weigh", Duration::from_millis(11_820))
        .seam(Duration::ZERO, Duration::from_millis(200));
    let scene = opened(unloaded(staged(scene, stage, &pieces, &scanner)));
    let scene = match pieces.first() {
        Some(first) => picked(scene, first, over_mouth),
        None => scene,
    }
    .step(
        "camera",
        &["balance"],
        RETURNING.0,
        RETURNING.1,
        Params::new().with("zoom", 1.0).with("easing", GLIDE),
    );
    dropped(scanner.reads(scene, READING.0, READING.1), &pieces, over_mouth, hangs)
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
