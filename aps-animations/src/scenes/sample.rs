//! The sample a tube is filled with in the field, which every scene that
//! shows the tube afterwards shows in it.

use svgoat::{InstanceSpec, Placeholder};

/// Units from the mouth of a tube down to the middle of the sample in it.
const RESTS: f64 = 100.0;

/// A sample as it goes into its tube.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Sample {
    /// Parts of a plant, wrapped in a coffee filter.
    #[default]
    Filter,
    /// A whole insect, caught in the tube.
    Insect,
}

impl Sample {
    /// Every sample.
    pub const ALL: [Self; 2] = [Self::Filter, Self::Insect];

    /// Returns the state of `loaded-tube` and of `packed-box` that shows this
    /// as it was collected.
    pub(super) const fn state(self) -> &'static str {
        match self {
            Self::Filter => "filter",
            Self::Insect => "insect",
        }
    }

    /// Returns the state of `loaded-tube` that shows this once it is dried.
    /// The filter hides the parts of the plant, so it shows as it did.
    pub(super) const fn dried(self) -> &'static str {
        match self {
            Self::Filter => "filter",
            Self::Insect => "dried-insect",
        }
    }

    /// Returns the name in a scene of this outside its tube.
    pub(super) const fn thing(self) -> &'static str {
        match self {
            Self::Filter => "packet",
            Self::Insect => "insect",
        }
    }

    /// Returns the key of the asset that shows of this in its tube. The filter
    /// hides the parts of the plant.
    pub(super) const fn key(self) -> &'static str {
        match self {
            Self::Filter => "wrap",
            Self::Insect => "sample",
        }
    }

    /// Returns the drawing of that asset which `loaded-tube` and `packed-box`
    /// are true of.
    pub(super) const fn fits(self) -> &'static str {
        match self {
            Self::Filter => "filter",
            Self::Insect => "insect",
        }
    }

    /// Returns this dried, outside its tube.
    pub(super) fn drawn(self) -> Placeholder {
        Placeholder::new(self.key()).view(match self {
            Self::Filter => "shut",
            Self::Insect => "dried",
        })
    }

    /// Returns the role of what the lab grinds of this.
    pub(super) const fn ground(self) -> &'static str {
        match self {
            Self::Filter => "sample",
            Self::Insect => "bark",
        }
    }

    /// Returns where the middle of a sample rests in a tube whose mouth stands
    /// at `mouth`, the tube at the size of its drawing.
    pub(super) const fn rests(mouth: [f64; 2]) -> [f64; 2] {
        [mouth[0], mouth[1] + RESTS]
    }

    /// Returns the paint of the powder of this that a liquid carries.
    pub(super) fn powder(self) -> String {
        format!("role:{}", self.ground())
    }

    /// Returns the paint of what ethanol takes out of the powder of this. An
    /// insect gives a brown one, its powder holding no pigment of a leaf.
    pub(super) fn tint(self) -> String {
        let role = match self {
            Self::Filter => "bloom",
            Self::Insect => self.ground(),
        };
        format!("role:{role}")
    }

    /// Returns this dried at `at` from where it rests in what holds it.
    pub(super) fn placed(self, at: [f64; 2]) -> InstanceSpec {
        let thing = InstanceSpec::placeholder(self.thing(), self.drawn(), at);
        match self {
            Self::Filter => thing.role("accent"),
            Self::Insect => thing.strokes_follow_size(),
        }
    }
}
