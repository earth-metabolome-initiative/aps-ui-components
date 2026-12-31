//! The sample a tube is filled with in the field, which every scene that
//! shows the tube afterwards shows in it.

use svgoat::{BuildError, InstanceSpec, Placeholder};

use super::Stage;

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

    /// Whether this looks otherwise once it is dried. The filter hides the
    /// parts of the plant, so it shows as it did.
    pub(super) const fn shrinks(self) -> bool {
        matches!(self, Self::Insect)
    }

    /// Returns the name in a scene of this.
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

    /// Returns this as it was collected.
    pub(super) fn collected(self) -> Placeholder {
        let asset = Placeholder::new(self.key());
        match self {
            Self::Filter => asset.view("shut"),
            Self::Insect => asset,
        }
    }

    /// Returns `shown`, this as it was collected or dried, at rest in the tube
    /// `tube` and as wide in its lines as the tube shows it.
    pub(super) fn held(self, shown: Placeholder) -> InstanceSpec {
        let thing = InstanceSpec::placeholder(self.thing(), shown, [0.0, 0.0])
            .inside("tube")
            .strokes_follow_size();
        match self {
            Self::Filter => thing.role("accent"),
            Self::Insect => thing,
        }
    }

    /// Returns this dried.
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
    /// at `mouth`, the tube at the size of its drawing, for the scene `scene`.
    ///
    /// # Errors
    /// [`BuildError`] when what fills the key of the tube lacks its mouth or
    /// the place inside it.
    pub(super) fn rests(
        stage: Stage<'_>,
        scene: &str,
        mouth: [f64; 2],
    ) -> Result<[f64; 2], BuildError> {
        let [across, down] = stage.reach(scene, "container", ["pivot-vessel", "inside"])?;
        Ok([mouth[0] + across, mouth[1] + down])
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
