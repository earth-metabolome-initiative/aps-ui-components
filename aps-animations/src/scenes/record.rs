//! What a record says of the vials of a vial box and of a holder, and of the
//! solvents on the chromatograph, which the scenes of the injection show.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The places of the holder of the sampler, nine columns in six rows.
pub type Holder = Places<9, 6>;
/// A place of the holder of the sampler.
pub type Seat = Place<9, 6>;
/// The cells of a vial box, nine columns in nine rows.
pub type VialBox = Places<9, 9>;
/// A cell of a vial box.
pub type Cell = Place<9, 9>;

/// Share of a full solvent bottle one sequence draws, 4 units of the 19 its
/// inside is deep.
const DRAWN: f64 = 4.0 / 19.0;

/// How full each of the four solvent bottles on the chromatograph is, from
/// the left, as shares of a full bottle.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "[f64; 4]", into = "[f64; 4]")]
pub struct Solvents([f64; 4]);

impl TryFrom<[f64; 4]> for Solvents {
    type Error = &'static str;

    fn try_from(shares: [f64; 4]) -> Result<Self, Self::Error> {
        Self::new(shares).ok_or("a bottle is filled to a share from 0 to 1")
    }
}

impl From<Solvents> for [f64; 4] {
    fn from(solvents: Solvents) -> Self {
        solvents.0
    }
}

impl Solvents {
    /// The bottles 9, 13, 6 and 11 parts of 19 full, as the drawing
    /// `liquid-chromatograph` shows them.
    pub const STOCKED: Self = Self([9.0 / 19.0, 13.0 / 19.0, 6.0 / 19.0, 11.0 / 19.0]);

    /// Returns the bottles filled to `shares` of a full bottle, from the
    /// left, when every share lies from 0 to 1.
    #[must_use]
    pub fn new(shares: [f64; 4]) -> Option<Self> {
        shares.iter().all(|share| (0.0..=1.0).contains(share)).then_some(Self(shares))
    }

    /// Returns the bottles after one sequence has drawn from each, an empty
    /// one staying empty.
    #[must_use]
    pub fn after_sequence(self) -> Self {
        Self(self.0.map(|share| (share - DRAWN).max(0.0)))
    }

    /// Returns how full each bottle is, from the left.
    pub(super) const fn shares(self) -> [f64; 4] {
        self.0
    }
}

/// What a vial holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Content {
    /// An extract.
    Sample,
    /// A liquid with no extract in it.
    Blank,
}

impl Content {
    /// Returns the role of a vial that holds this.
    pub(super) const fn role(self) -> &'static str {
        match self {
            Self::Sample => "second",
            Self::Blank => "bloom",
        }
    }

    /// Returns the role of this in a vial seen from its side.
    pub(super) const fn held(self) -> &'static str {
        match self {
            Self::Sample => "sample",
            Self::Blank => "accent",
        }
    }
}

/// A place of a container with `COLUMNS` columns of places in `ROWS` rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "(u8, u8)", into = "(u8, u8)")]
pub struct Place<const COLUMNS: u8, const ROWS: u8> {
    /// The row, from zero at the back.
    row: u8,
    /// The column, from zero at the left.
    column: u8,
}

impl<const COLUMNS: u8, const ROWS: u8> TryFrom<(u8, u8)> for Place<COLUMNS, ROWS> {
    type Error = &'static str;

    fn try_from((column, row): (u8, u8)) -> Result<Self, Self::Error> {
        Self::new(column, row).ok_or("the container has no such place")
    }
}

impl<const COLUMNS: u8, const ROWS: u8> From<Place<COLUMNS, ROWS>> for (u8, u8) {
    fn from(place: Place<COLUMNS, ROWS>) -> Self {
        (place.column, place.row)
    }
}

impl<const COLUMNS: u8, const ROWS: u8> Place<COLUMNS, ROWS> {
    /// The place of the first column in the first row.
    pub const FIRST: Self = Self { row: 0, column: 0 };

    /// Returns the place of `column` in `row`, both counted from zero, when
    /// the container has it.
    #[must_use]
    pub const fn new(column: u8, row: u8) -> Option<Self> {
        if column < COLUMNS && row < ROWS { Some(Self { row, column }) } else { None }
    }

    /// Returns every place, row after row.
    pub(super) fn every() -> impl Iterator<Item = Self> {
        (0..ROWS).flat_map(|row| (0..COLUMNS).map(move |column| Self { row, column }))
    }

    /// Returns the name of the place, the letter of its row before the
    /// number of its column, as `c5`.
    pub(super) fn name(self) -> String {
        format!("{}{}", char::from(b'a' + self.row), self.column + 1)
    }

    /// Returns where the place stands from `first`, the first one, with
    /// `pitch` units from a column to the next and from a row to the next.
    pub(super) fn stands(self, first: [f64; 2], pitch: [f64; 2]) -> [f64; 2] {
        [
            f64::from(self.column).mul_add(pitch[0], first[0]),
            f64::from(self.row).mul_add(pitch[1], first[1]),
        ]
    }
}

/// The vials of a container with `COLUMNS` columns of places in `ROWS` rows,
/// each at its place.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Vec<Standing<COLUMNS, ROWS>>", into = "Vec<Standing<COLUMNS, ROWS>>")]
pub struct Places<const COLUMNS: u8, const ROWS: u8>(BTreeMap<Place<COLUMNS, ROWS>, Content>);

/// A vial of a container, by its place and what it holds.
type Standing<const COLUMNS: u8, const ROWS: u8> = (Place<COLUMNS, ROWS>, Content);

impl<const COLUMNS: u8, const ROWS: u8> From<Vec<Standing<COLUMNS, ROWS>>>
    for Places<COLUMNS, ROWS>
{
    fn from(vials: Vec<Standing<COLUMNS, ROWS>>) -> Self {
        Self(vials.into_iter().collect())
    }
}

impl<const COLUMNS: u8, const ROWS: u8> From<Places<COLUMNS, ROWS>>
    for Vec<Standing<COLUMNS, ROWS>>
{
    fn from(places: Places<COLUMNS, ROWS>) -> Self {
        places.0.into_iter().collect()
    }
}

impl<const COLUMNS: u8, const ROWS: u8> Places<COLUMNS, ROWS> {
    /// Returns the container with a vial of `content` at `place`, in the
    /// stead of the vial that stood there.
    #[must_use]
    pub fn with(mut self, place: Place<COLUMNS, ROWS>, content: Content) -> Self {
        self.0.insert(place, content);
        self
    }

    /// Returns what the vial at `place` holds, when one stands there.
    pub(super) fn at(&self, place: Place<COLUMNS, ROWS>) -> Option<Content> {
        self.0.get(&place).copied()
    }

    /// Returns every vial, row after row, as its place and what it holds.
    pub(super) fn vials(&self) -> impl Iterator<Item = (Place<COLUMNS, ROWS>, Content)> {
        self.0.iter().map(|(&place, &content)| (place, content))
    }
}
