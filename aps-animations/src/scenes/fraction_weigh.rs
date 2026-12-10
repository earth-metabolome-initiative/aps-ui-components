//! The scene of a fraction of the dried sample taken into the grinding vial.

use core::time::Duration;

use svgoat::{
    BuildError, Built, InstanceSpec, Params, Registry, SceneBuilder, StandardScene, Theme,
    state::PartState,
};

use super::{
    ARRIVE, DRAW_BACK, FRAME, GLIDE, GRAVITY, SWAY,
    balance::{self, BESIDE, CHECK, HOVER, LEAN, LOADED, PAN},
    filter::{self, FOLDS},
    scanner::Scanner,
    vial::{self, MOUTH, PIECES, SHARE},
};

/// Size of the filter folded into a packet against its drawing.
const PACKET: f64 = 0.6375;
/// Where the mouth of the filter stands while the packet rests on the pan.
const RESTS: [f64; 2] = [PAN[0], 74.325];
/// Where the mouth of the filter stands while the filter unfolds beside the
/// balance.
const UNFOLDS: [f64; 2] = [PAN[0] + BESIDE, 96.125];
/// Units under its mouth, in the drawing of the filter, that the fold of its
/// top lies at.
const TOP_FOLD: f64 = 16.0;
/// The scanner on the code of the vial. Its line reaches to 4 units from the
/// brackets.
const SCANNER: Scanner = Scanner {
    code: [103.56, 65.24, 136.44, 98.12],
    bracket: ("fine-bracket", 1.0),
    line: ("scan-bar", 24.88 / 34.0),
    margin: 7.0,
};
/// Where the tips of the tweezers wait above the frame before the first
/// piece, and beside it between two pieces.
const WAITS: [[f64; 2]; 2] = [[339.0, -8.0], [262.0, 24.0]];
/// Degrees the tweezers are turned by as they come down, as they are level
/// and as they hold a piece over the vial.
const TURNS: [f64; 3] = [14.0, -14.0, -56.0];
/// Width of the open tweezers against their drawing.
const OPEN: f64 = 1.35;
/// Units the tweezers lift a piece off the filter by.
const LIFT: f64 = 16.0;
/// How far down the frame the tips are at the top of their way.
const TOP: f64 = 14.0;
/// Where the tips hold a piece over the mouth of the vial.
const OVER: [f64; 2] = {
    let [across, down] = vial::stands(MOUTH);
    [across - 2.0, down - 12.0]
};

/// How the tweezers take a piece of the dried sample.
struct Take {
    /// Where the piece lies in the open filter, from its mouth, in the units
    /// of the drawing of the filter.
    lies: [f64; 2],
    /// Where the tips hold the piece, from its place, in the units of the
    /// vial.
    grip: [f64; 2],
    /// Second at which the tweezers open over the vial.
    drops: f64,
}

/// How the tweezers take the pieces, in the order of [`PIECES`].
const TAKES: [Take; 3] = [
    Take { lies: [3.0, -9.75], grip: [2.975, 8.075], drops: 7.15 },
    Take { lies: [-26.0, -4.75], grip: [10.625, 2.975], drops: 8.6 },
    Take { lies: [17.0, -8.25], grip: [6.375, 6.375], drops: 10.05 },
];

impl Take {
    /// Returns where the tips are in the frame while they hold the piece and
    /// it stands at `stands`.
    const fn tips(&self, [across, down]: [f64; 2]) -> [f64; 2] {
        [across + SHARE * self.grip[0], down + SHARE * self.grip[1]]
    }

    /// Returns where the tips take the piece in the mouth of the open filter.
    const fn taken(&self) -> [f64; 2] {
        self.tips(unfolded(self.lies))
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
/// Seconds at which the tweezers come, reach the first piece, have closed on
/// it, lift it and leave with it.
const PICKING: [f64; 5] = [3.5, 3.95, 4.07, 4.1, 4.3];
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

/// Returns the offset from the place `from` of the frame to the place `to`,
/// in the units of the vial.
fn within(from: [f64; 2], to: [f64; 2]) -> [f64; 2] {
    [(to[0] - from[0]) / SHARE, (to[1] - from[1]) / SHARE]
}

/// Adds the balance with its loaded pan, the packet on the pan, the tweezers
/// where they wait, the rack with the vial and the pieces, each pressed onto
/// the fold of the top of the filter, the scanner and the check.
fn staged(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [waits, _] = WAITS;
    let [steep, ..] = TURNS;
    let scene = balance::weighing(scene, LOADED)
        .instance_spec(
            InstanceSpec::new("filter", "folding-filter", RESTS).scale(PACKET).role("accent"),
        )
        .instance_spec(InstanceSpec::new("tweezers", "tweezers", waits).pose(PartState {
            rotate: steep,
            scale_x: OPEN,
            ..PartState::default()
        }));
    let mut scene = vial::hanging(scene, "grinding-vial");
    for (piece, take) in PIECES.iter().zip(&TAKES) {
        let pressed = unfolded([take.lies[0], TOP_FOLD]);
        let [across, down] = within(vial::stands(piece.home), pressed);
        scene = scene.instance_spec(piece.lying().pose(PartState {
            translate_x: across,
            translate_y: down,
            ..PartState::default()
        }));
    }
    SCANNER.placed(scene).instance_spec(InstanceSpec::new("check", "check", CHECK.0).scale(CHECK.1))
}

/// Adds the steps by which the packet lifts off the pan, which springs up
/// while the display swings, draws back and tilts, and travels to the place
/// beside the balance, the camera with it, leaning on the way. The rack then
/// shows on the pan, which takes its load.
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
        .step("camera", &["filter"], leaves, stands, Params::new().with("easing", GLIDE))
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

/// Adds the steps by which the camera closes in on the filter until it shows
/// at the size of its drawing and the filter unfolds, the wrap played
/// backwards. The pieces open with the mouth, off the fold of the top.
fn opened(mut scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    scene = scene.step(
        "camera",
        &["filter"],
        CLOSING.0,
        CLOSING.1,
        Params::new().with("zoom", 1.0 / PACKET).with("easing", GLIDE),
    );
    for ((open, turned), start) in FOLDS.into_iter().rev().zip(OPENING) {
        scene = filter::folded(scene, turned, open, start);
    }
    let [.., mouth] = OPENING;
    let (start, end) = filter::unfolding(mouth);
    for (piece, take) in PIECES.iter().zip(&TAKES) {
        scene = scene.step(
            "unfold",
            &[piece.id],
            start,
            end,
            Params::new().with("rises", (TOP_FOLD - take.lies[1]) * PACKET / SHARE),
        );
    }
    scene
}

/// Adds the step by which the tweezers move by `by` between the seconds
/// `start` and `end` on the curve `easing`, and the piece `held` with them.
fn moved<'a>(
    scene: SceneBuilder<'a>,
    held: Option<&str>,
    (start, end): (f64, f64),
    by: [f64; 2],
    easing: &str,
) -> SceneBuilder<'a> {
    let scene = scene.step(
        "tween",
        &["tweezers"],
        start,
        end,
        Params::new().with("translate", by).with("easing", easing),
    );
    let Some(piece) = held else {
        return scene;
    };
    scene.step(
        "tween",
        &[piece],
        start,
        end,
        Params::new().with("translate", within([0.0, 0.0], by)).with("easing", easing),
    )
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
fn gripped<'a>(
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

/// Adds the steps by which the tweezers come down onto the first piece in the
/// mouth of the filter, close on it, lift it and carry it to above the mouth
/// of the vial, levelling and leaning on the way.
fn picked(scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [comes, reaches, grips, lifts, leaves] = PICKING;
    let [rises, levels, tops, holds] = BRINGING;
    let [steep, level, leaning] = TURNS;
    let ([waits, _], [take, ..]) = (WAITS, &TAKES);
    let (pick, first) = (take.taken(), Some(PIECES[0].id));
    let scene =
        moved(scene, None, (comes, reaches), [pick[0] - waits[0], pick[1] - waits[1]], GLIDE);
    let scene = gripped(scene, (reaches, grips), 1.0 / OPEN, SWAY);
    let scene = moved(scene, first, (lifts, leaves), [0.0, -LIFT], SWAY);
    let scene = moved(scene, first, (leaves, holds), [OVER[0] - pick[0], 0.0], GLIDE);
    let scene = moved(scene, first, (rises, tops), [0.0, TOP - pick[1] + LIFT], SWAY);
    moved(scene, first, (tops, holds), [0.0, OVER[1] - TOP], SWAY)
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
/// open over the mouth, the piece falls to its place, the pan and the rack
/// give under it while the display swings, and the tweezers leave by the
/// right. They come back with the next piece, which they take beside the
/// frame.
fn dropped(mut scene: SceneBuilder<'_>) -> SceneBuilder<'_> {
    let [_, away] = WAITS;
    let [_, level, leaning] = TURNS;
    for (count, (piece, take)) in PIECES.iter().zip(&TAKES).enumerate() {
        if count > 0 {
            let [takes, shut, back, there] = FETCHING.map(|before| take.drops - before);
            scene = gripped(scene, (takes, shut), 1.0 / OPEN, SWAY).step(
                "tween",
                &[piece.id],
                takes,
                shut,
                Params::new().with("translate", within(take.taken(), away)).with("easing", SWAY),
            );
            scene = swept(scene, Some(piece.id), (back, there), away, OVER, leaning - level);
        }
        let [open, leaves, gone] = PARTING.map(|after| take.drops + after);
        let (falls, lands) = (take.drops + FALL.0, take.drops + FALL.1);
        let fall = within(OVER, take.tips(vial::stands(piece.home)));
        scene = gripped(scene, (take.drops, open), OPEN, ARRIVE).step(
            "tween",
            &[piece.id],
            falls,
            lands,
            Params::new().with("translate", fall).with("easing", GRAVITY),
        );
        scene = balance::weighed(scene, &["rack"], LOADED, lands);
        scene = swept(scene, None, (leaves, gone), OVER, away, level - leaning);
    }
    scene
}

/// Composes the scene of a fraction of the dried sample taken into the
/// grinding vial. The packet lifts off the pan, which springs up, and travels
/// to the place beside the balance, the camera with it. The camera closes in
/// while the filter unfolds, the wrap played backwards, and the pieces of the
/// dried sample open with its mouth. Meanwhile the rack with the vial shows on
/// the pan. Tweezers take the first piece and carry it to above the mouth of
/// the vial, the camera going back to the balance with them. The scanner
/// reads the code of the vial. The tweezers drop the piece and fetch the two
/// others one after the other. Under each the pan and the rack give while the
/// display swings and settles, and the check confirms.
///
/// The registry holds the standard animations of `svgoat`, the animations of
/// [`crate::register`] and the drawings `balance-pan`, `balance`,
/// `balance-level`, `balance-wave`, `folding-filter`, `tweezers`, `pan-rack`,
/// `grinding-vial`, `sample-piece-0`, `sample-piece-1`, `sample-piece-2`,
/// `fine-bracket`, `scan-bar` and `check`.
///
/// # Errors
/// [`BuildError`] when the registry lacks a drawing or an animation, or the
/// theme a role.
pub fn fraction_weigh(
    registry: &Registry,
    theme: &Theme,
) -> Result<Built<StandardScene>, BuildError> {
    let scene =
        SceneBuilder::new("fraction-weigh", FRAME, Duration::from_secs(12), registry, theme)
            .seam(Duration::ZERO, Duration::from_millis(200));
    let scene = picked(opened(unloaded(staged(scene)))).step(
        "camera",
        &["balance"],
        RETURNING.0,
        RETURNING.1,
        Params::new().with("zoom", 1.0).with("easing", GLIDE),
    );
    dropped(SCANNER.reads(scene, READING.0, READING.1))
        .step("pop", &["check"], CONFIRMING.0, CONFIRMING.1, Params::new())
        .build()
}
