//! What a record says of the vials of a vial box and of a holder, which the
//! scenes of the injection show.

use std::collections::BTreeMap;

/// The places of the holder of the sampler, nine columns in six rows.
pub type Holder = Places<9, 6>;
/// A place of the holder of the sampler.
pub type Seat = Place<9, 6>;
/// The cells of a vial box, nine columns in nine rows.
pub type VialBox = Places<9, 9>;
/// A cell of a vial box.
pub type Cell = Place<9, 9>;

/// What a vial holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place<const COLUMNS: u8, const ROWS: u8> {
    /// The row, from zero at the back.
    row: u8,
    /// The column, from zero at the left.
    column: u8,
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
#[derive(Clone, Debug, Default)]
pub struct Places<const COLUMNS: u8, const ROWS: u8>(BTreeMap<Place<COLUMNS, ROWS>, Content>);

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
