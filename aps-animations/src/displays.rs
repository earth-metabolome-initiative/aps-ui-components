//! The values the displays of the instruments read, which the app gives.

use core::fmt;

use serde::{Deserialize, Serialize};

/// A temperature in whole degrees Celsius, as a display reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Celsius(i8);

impl Celsius {
    /// Returns the temperature of `degrees` degrees Celsius.
    #[must_use]
    pub const fn new(degrees: i8) -> Self {
        Self(degrees)
    }
}

impl fmt::Display for Celsius {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "−" } else { "" };
        write!(formatter, "{sign}{}°", self.0.unsigned_abs())
    }
}

/// A duration in whole hours, as a display reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hours(u16);

impl Hours {
    /// Returns the duration of `hours` hours.
    #[must_use]
    pub const fn new(hours: u16) -> Self {
        Self(hours)
    }

    /// Returns `quarters` quarters of the duration, to the nearest hour and
    /// half an hour up.
    pub(crate) fn quarters(self, quarters: u16) -> Self {
        let rounded = (u32::from(self.0) * u32::from(quarters) + 2) / 4;
        Self(u16::try_from(rounded).unwrap_or(u16::MAX))
    }
}

impl fmt::Display for Hours {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}h", self.0)
    }
}

/// What the displays of the instruments read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Displays {
    /// The temperature the freezer of the samples keeps.
    pub freezer: Celsius,
    /// The temperature the deep freezer of the extracts keeps.
    pub deep_freezer: Celsius,
    /// The cold the freeze dryer holds.
    pub dryer_cold: Celsius,
    /// How long the freeze dryer runs.
    pub drying: Hours,
}

impl Default for Displays {
    /// Returns the readings of the approved scenes.
    fn default() -> Self {
        Self {
            freezer: Celsius::new(-70),
            deep_freezer: Celsius::new(-80),
            dryer_cold: Celsius::new(-70),
            drying: Hours::new(24),
        }
    }
}
