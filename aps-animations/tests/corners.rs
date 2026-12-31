//! The drawings of `plans/animations/collection` against F9 of the style, by
//! which a made thing shows no corner.

use std::path::Path;

use svgoat::xml::Element;

/// Degrees an outline turns by at once from which the turn is a corner.
const CORNER: f64 = 20.0;
/// Degrees a corner of a pointed tool turns by from which it is a point.
const POINT: f64 = 110.0;
/// Width from which a line that turns shows a corner on its inner side.
const WIDE: f64 = 8.0;
/// Radius the inner side of a wide line keeps where the line bends.
const INSIDE: f64 = 1.0;
/// Places at which the bend of a curve is measured.
const STEPS: u32 = 40;
/// Length under which two places are one.
const NEAR: f64 = 1e-6;
/// Drawings of what lives, of the land and the sky, of what broke, of what
/// flows and of what shines, which keep their corners.
const FREE: [&str; 44] = [
    "bee",
    "broad-tree",
    "conifer",
    "dandelion",
    "detail-flower",
    "detail-herbivory",
    "detail-leaf",
    "detail-refuge",
    "dried-insect",
    "drop",
    "fern",
    "fruiting-plant",
    "glint",
    "grasses",
    "habitat-back",
    "habitat-front",
    "habitat-plant",
    "hedgehog",
    "hills",
    "horsetail",
    "insect",
    "lifted-plant",
    "lizard",
    "log",
    "monarch",
    "near-grass",
    "perch",
    "plant",
    "plant-edge",
    "reeds",
    "sample-ground",
    "sample-piece-0",
    "sample-piece-1",
    "sample-piece-2",
    "shimmer-falling",
    "shimmer-rising",
    "site-ground",
    "sky-cloud",
    "snail",
    "soil",
    "soil-piece-0",
    "soil-piece-1",
    "soil-piece-2",
    "tree",
];
/// Drawings of the tools that keep their points.
const POINTED: [&str; 4] = ["gouge", "scalpel", "scissors", "tweezers"];
/// Drawings of the brackets, marks that keep the corner they frame with.
const BRACKETS: [&str; 3] = ["fine-bracket", "outlined-bracket", "scan-bracket"];
/// Width of the shell line of a kind icon, drawn on a grid of 24 units.
const ICON_WIDE: f64 = 2.0;
/// Radius the inner side of the shell line of a kind icon keeps where the
/// line bends.
const ICON_INSIDE: f64 = 0.25;
/// Classes of the lines of a kind icon too thin to show a corner.
const ICON_THIN: [&str; 2] = ["light", "cut"];

/// A stretch of an outline, by the directions it leaves its start and
/// reaches its end along, absent where it has no length or is an arc that
/// is not round, by where it ends and by the radius of its tightest bend.
struct Stretch {
    leaves: Option<[f64; 2]>,
    reaches: Option<[f64; 2]>,
    end: [f64; 2],
    tightest: f64,
}

/// Returns the commands of a path, each with its numbers.
fn commands(outline: &str) -> Vec<(char, Vec<f64>)> {
    /// Adds the number read so far to the last command.
    fn closed(number: &mut String, found: &mut [(char, Vec<f64>)]) {
        if !number.is_empty() {
            let value = number.parse().expect("A number of a path parses.");
            let (_, numbers) = found.last_mut().expect("A path opens with a command.");
            numbers.push(value);
            number.clear();
        }
    }
    let mut found = Vec::new();
    let mut number = String::new();
    for letter in outline.chars() {
        if letter.is_ascii_alphabetic() && letter != 'e' {
            closed(&mut number, &mut found);
            found.push((letter, Vec::new()));
        } else if letter == ' ' || letter == ',' {
            closed(&mut number, &mut found);
        } else {
            if letter == '-' && !number.is_empty() && !number.ends_with('e') {
                closed(&mut number, &mut found);
            }
            number.push(letter);
        }
    }
    closed(&mut number, &mut found);
    found
}

/// Returns the steps from each of some points to the next.
fn steps(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.windows(2).map(|pair| [pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]]).collect()
}

/// Returns the place that the curve through control points reaches at a
/// share of its way.
fn reached(points: &[[f64; 2]], share: f64) -> [f64; 2] {
    let mut level = points.to_vec();
    while level.len() > 1 {
        level = steps(&level)
            .iter()
            .zip(&level)
            .map(|(step, from)| [from[0] + step[0] * share, from[1] + step[1] * share])
            .collect();
    }
    level[0]
}

/// Returns the radius of the tightest bend of the curve through control
/// points, endless for a straight one.
fn tightest(points: &[[f64; 2]]) -> f64 {
    let speeds = steps(points);
    let bends = steps(&speeds);
    if bends.is_empty() {
        return f64::INFINITY;
    }
    let ratio = if bends.len() == 1 { 2.0 } else { 1.5 };
    let mut radius = f64::INFINITY;
    for step in 1..STEPS {
        let share = f64::from(step) / f64::from(STEPS);
        let speed = reached(&speeds, share);
        let bend = reached(&bends, share);
        let turning = (speed[0] * bend[1] - speed[1] * bend[0]).abs();
        if turning > NEAR {
            radius = radius.min(ratio * speed[0].hypot(speed[1]).powi(3) / turning);
        }
    }
    radius
}

/// Returns the stretch drawn through control points, the first being where
/// it starts.
fn curve(points: &[[f64; 2]]) -> Stretch {
    let mut distinct = points.to_vec();
    distinct.dedup_by(|after, before| (after[0] - before[0]).hypot(after[1] - before[1]) < NEAR);
    let end = points[points.len() - 1];
    let ways = steps(&distinct);
    Stretch {
        leaves: ways.first().copied(),
        reaches: ways.last().copied(),
        end,
        tightest: tightest(points),
    }
}

/// Returns the stretch of an arc from a place, by the numbers of its
/// command.
fn arc(start: [f64; 2], values: &[f64]) -> Stretch {
    let end = [values[5], values[6]];
    let radius = values[0];
    let half = [(start[0] - end[0]) / 2.0, (start[1] - end[1]) / 2.0];
    let reach = half[0] * half[0] + half[1] * half[1];
    if (radius - values[1]).abs() > NEAR || reach < NEAR * NEAR {
        return Stretch { leaves: None, reaches: None, end, tightest: radius.min(values[1]) };
    }
    let (large, sweep) = (values[3] > 0.5, values[4] > 0.5);
    let side = if large == sweep { -1.0 } else { 1.0 };
    let lift = side * ((radius * radius - reach).max(0.0) / reach).sqrt();
    let centre = [
        lift * half[1] + f64::midpoint(start[0], end[0]),
        f64::midpoint(start[1], end[1]) - lift * half[0],
    ];
    let way = if sweep { 1.0 } else { -1.0 };
    let along = |place: [f64; 2]| [way * (centre[1] - place[1]), way * (place[0] - centre[0])];
    Stretch { leaves: Some(along(start)), reaches: Some(along(end)), end, tightest: radius }
}

/// Returns the subpaths of a path of absolute commands, each as its
/// stretches and whether it closes.
fn subpaths(outline: &str) -> Vec<(Vec<Stretch>, bool)> {
    let mut found = Vec::new();
    let mut current = Vec::new();
    let mut place = [0.0_f64, 0.0];
    let mut start = place;
    for (command, numbers) in commands(outline) {
        let size = match command {
            'Z' => {
                if (place[0] - start[0]).hypot(place[1] - start[1]) > NEAR {
                    current.push(curve(&[place, start]));
                }
                found.push((std::mem::take(&mut current), true));
                place = start;
                continue;
            }
            'H' | 'V' => 1,
            'M' | 'L' => 2,
            'Q' => 4,
            'C' => 6,
            'A' => 7,
            other => panic!("The command {other} is not one a drawing is exported with."),
        };
        for (index, values) in numbers.chunks_exact(size).enumerate() {
            if command == 'M' && index == 0 {
                if !current.is_empty() {
                    found.push((std::mem::take(&mut current), false));
                }
                place = [values[0], values[1]];
                start = place;
                continue;
            }
            let stretch = match command {
                'A' => arc(place, values),
                'H' => curve(&[place, [values[0], place[1]]]),
                'V' => curve(&[place, [place[0], values[0]]]),
                _ => {
                    let mut points = vec![place];
                    points.extend(values.as_chunks::<2>().0);
                    curve(&points)
                }
            };
            place = stretch.end;
            if stretch.leaves.is_some() || command == 'A' {
                current.push(stretch);
            }
        }
    }
    if !current.is_empty() {
        found.push((current, false));
    }
    found
}

/// Returns the corners of a path, each as where it is and the degrees the
/// path turns by there.
fn corners(outline: &str) -> Vec<([f64; 2], f64)> {
    let mut found = Vec::new();
    for (stretches, closes) in subpaths(outline) {
        let around = stretches.last().zip(stretches.first()).filter(|_| closes);
        for (before, after) in stretches.iter().zip(stretches.iter().skip(1)).chain(around) {
            let (Some(reaches), Some(leaves)) = (before.reaches, after.leaves) else {
                continue;
            };
            let across = reaches[0] * leaves[1] - reaches[1] * leaves[0];
            let along = reaches[0] * leaves[0] + reaches[1] * leaves[1];
            let turn = across.atan2(along).to_degrees().abs();
            if turn >= CORNER {
                found.push((before.end, turn));
            }
        }
    }
    found
}

/// Returns how many times larger a transform draws what it holds.
fn enlargement(transform: &str) -> f64 {
    let mut factor = 1.0;
    for step in transform.split(')') {
        let Some((name, inside)) = step.split_once('(') else {
            continue;
        };
        let values = inside
            .split(|letter: char| letter == ',' || letter.is_whitespace())
            .filter(|piece| !piece.is_empty())
            .map(|piece| piece.parse().expect("A number of a transform parses."))
            .collect::<Vec<f64>>();
        factor *= match (name.trim(), values.as_slice()) {
            ("scale", [both]) => both.abs(),
            ("scale", [across, upright]) => (across * upright).abs().sqrt(),
            ("matrix", [first, second, third, fourth, ..]) => {
                (first * fourth - second * third).abs().sqrt()
            }
            _ => 1.0,
        };
    }
    factor
}

/// Adds to `found` every corner that an element of a drawing and what it
/// holds show, drawn `factor` times larger than its numbers say. A filled
/// shape and a wide line show their corners, and a wide line of ink shows
/// one more wherever it bends tighter than leaves its inner side a radius.
/// A clip path, what a drawing only defines, and a point or a centre line
/// it names for a scene show none, and neither does a part that bears the name
/// of a drawing of [`FREE`] or a rectangle that a clip path cuts, the level of
/// a liquid.
fn shown(drawing: &str, element: &Element, factor: f64, cut: bool, found: &mut Vec<String>) {
    let marker =
        element.id().is_some_and(|id| id.starts_with("anchor-") || id.starts_with("spine-"));
    let free = element
        .id()
        .and_then(|id| id.strip_prefix("part-"))
        .is_some_and(|part| FREE.contains(&part));
    if marker || free || matches!(element.name.as_str(), "clipPath" | "defs" | "mask") {
        return;
    }
    let factor = factor * element.get("transform").map_or(1.0, enlargement);
    let cut = cut || element.get("clip-path").is_some();
    let fill = element.get("fill").unwrap_or("black");
    let width = element
        .get("stroke-width")
        .filter(|_| element.get("stroke").is_some_and(|stroke| stroke != "none"))
        .map_or(0.0, |width| width.parse().expect("A width parses."));
    let line = fill == "none";
    let held = !line || width * factor >= WIDE - NEAR;
    let ink = element.get("stroke").is_some_and(|stroke| !stroke.contains("paper"));
    let least = if line && ink { width / 2.0 + INSIDE } else { NEAR };
    if held && element.name == "path" {
        let outline = element.get("d").expect("A path has an outline.");
        for (place, turn) in corners(outline) {
            if !(POINTED.contains(&drawing) && turn > POINT) {
                let kind = if line { "line" } else { "shape" };
                found.push(format!(
                    "{drawing}: a {kind} turns by {turn:.0} degrees at {:.1} {:.1}",
                    place[0], place[1]
                ));
            }
        }
        let tightest = subpaths(outline)
            .iter()
            .flat_map(|(stretches, _)| stretches)
            .map(|stretch| stretch.tightest)
            .fold(f64::INFINITY, f64::min);
        if line && tightest < least {
            found.push(format!("{drawing}: a line {width} wide bends within {tightest:.1}"));
        }
    }
    if held && !cut && element.name == "rect" {
        let radius =
            element.get("rx").map_or(0.0, |radius| radius.parse().expect("A radius parses."));
        if radius < least {
            found.push(format!(
                "{drawing}: a rectangle at {} {} bends within {radius}",
                element.get("x").unwrap_or("0"),
                element.get("y").unwrap_or("0")
            ));
        }
    }
    for child in element.elements() {
        shown(drawing, child, factor, cut, found);
    }
}

#[test]
fn made_things_show_no_corner() {
    let folder =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../plans/animations/collection/assets");
    let mut names = Vec::new();
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).expect("The drawings are listed.") {
        let path = entry.expect("A drawing is listed.").path();
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .expect("A drawing has a name.")
            .to_owned();
        if !FREE.contains(&name.as_str()) && !BRACKETS.contains(&name.as_str()) {
            let text = std::fs::read_to_string(&path).expect("A drawing is read.");
            let root = Element::parse(&text).expect("A drawing parses.");
            shown(&name, &root, 1.0, false, &mut found);
        }
        names.push(name);
    }
    found.sort();
    assert!(found.is_empty(), "{} corners are left\n{}", found.len(), found.join("\n"));
    for kept in FREE.iter().chain(&POINTED).chain(&BRACKETS) {
        assert!(names.iter().any(|name| name == kept), "{kept} names no drawing");
    }
}

/// Adds to `found` every corner that an element of the kind icon `icon` and
/// what it holds show. A filled shape and a shell line show their corners,
/// and a shell line shows one more wherever it bends tighter than leaves its
/// inner side a radius. A thin line shows none. Neither does a shape of the
/// class `free`, a drop, a piece, a glint or a bracket, and a shape of the
/// class `pointed`, a blade, keeps its point.
fn drawn(icon: &str, element: &Element, found: &mut Vec<String>) {
    let classes: Vec<&str> = element.get("class").unwrap_or("").split_whitespace().collect();
    let line = classes.contains(&"shell");
    let held = !classes.is_empty()
        && !classes.contains(&"free")
        && !classes.iter().any(|class| ICON_THIN.contains(class));
    let least = if line { ICON_WIDE / 2.0 + ICON_INSIDE } else { NEAR };
    if held && element.name == "path" {
        let outline = element.get("d").expect("A path has an outline.");
        for (place, turn) in corners(outline) {
            if !(classes.contains(&"pointed") && turn > POINT) {
                found.push(format!(
                    "{icon}: an outline turns by {turn:.0} degrees at {:.1} {:.1}",
                    place[0], place[1]
                ));
            }
        }
        let tightest = subpaths(outline)
            .iter()
            .flat_map(|(stretches, _)| stretches)
            .map(|stretch| stretch.tightest)
            .fold(f64::INFINITY, f64::min);
        if line && tightest < least {
            found.push(format!("{icon}: a shell line bends within {tightest:.2}"));
        }
    }
    if held && element.name == "rect" {
        let radius =
            element.get("rx").map_or(0.0, |radius| radius.parse().expect("A radius parses."));
        if radius < least {
            found.push(format!(
                "{icon}: a rectangle at {} {} bends within {radius}",
                element.get("x").unwrap_or("0"),
                element.get("y").unwrap_or("0")
            ));
        }
    }
    for child in element.elements() {
        drawn(icon, child, found);
    }
}

#[test]
fn kind_icons_show_no_corner() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../icons/kinds");
    let mut found = Vec::new();
    let mut read = 0;
    for entry in std::fs::read_dir(folder).expect("The icons are listed.") {
        let path = entry.expect("An icon is listed.").path();
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .expect("An icon has a name.")
            .to_owned();
        let text = std::fs::read_to_string(&path).expect("An icon is read.");
        let root = Element::parse(&text).expect("An icon parses.");
        for child in root.elements() {
            drawn(&name, child, &mut found);
        }
        read += 1;
    }
    found.sort();
    assert_eq!(read, 18, "{read} kind icons are read");
    assert!(found.is_empty(), "{} corners are left\n{}", found.len(), found.join("\n"));
}
