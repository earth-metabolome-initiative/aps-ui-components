//! The drawings of the scenes that stand for no asset of the procedure, so no
//! row of the database holds them.

use svgoat::{Registry, SvgAsset};

/// Pairs each name with the text of its drawing in the folder `assets`.
macro_rules! drawings {
    ($($name:literal),+ $(,)?) => {
        &[$(($name, include_str!(concat!("../assets/", $name, ".svg")))),+]
    };
}

/// Each drawing by its name in the registry.
const DRAWINGS: &[(&str, &str)] = drawings![
    "bee",
    "bird",
    "broad-tree",
    "card",
    "check",
    "cloud",
    "code-plate",
    "conifer",
    "dandelion",
    "directions",
    "drop",
    "droplet",
    "eggs",
    "fern",
    "film-card",
    "fine-bracket",
    "fragment-spectrum",
    "frame",
    "glint",
    "grasses",
    "habitat-back",
    "habitat-front",
    "hedgehog",
    "hills",
    "horsetail",
    "ion-negative",
    "ion-positive",
    "lizard",
    "log",
    "monarch",
    "name-plate",
    "near-grass",
    "open-vial-box",
    "outlined-bracket",
    "peak-spectrum",
    "perch",
    "place-mark",
    "powder-grain",
    "precursor-stick",
    "reading",
    "recording",
    "reeds",
    "rising-bubble",
    "sample-ground",
    "scan-bar",
    "scan-bracket",
    "scan-line",
    "shimmer-falling",
    "shimmer-rising",
    "sign-0",
    "sign-1",
    "sign-2",
    "sign-3",
    "sign-4",
    "sign-5",
    "sign-6",
    "sign-7",
    "sign-8",
    "sign-9",
    "sign-degree",
    "sign-h",
    "sign-minus",
    "site-ground",
    "sky-cloud",
    "snail",
    "snowflake",
    "soap-bubbles",
    "spectrum-base",
    "survey-spectrum",
    "tree",
    "warm-air",
    "water-waves",
];

/// Registers every drawing of the crate.
pub(crate) fn register(registry: &mut Registry) {
    for &(name, text) in DRAWINGS {
        registry
            .register_asset(name, SvgAsset::parse(text).expect("A drawing of the crate parses."));
    }
}
