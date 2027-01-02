//! The scenes by name, which can be sent where a function cannot.

use serde::{Deserialize, Serialize};
use svgoat::{BuildError, Built, StandardScene};

use super::{
    Carried, Holder, Lab, Part, Polarity, Seat, Solvents, Stage, VialBox, balls_drop,
    bark_cut_gouge, beads_sonicate, beads_wash, blade_clean, box_freeze, box_preserve,
    box_retrieve, centrifuge_spin, detail_photo_flower, detail_photo_herbivory, detail_photo_leaf,
    detail_photo_refuge, ecosystem_photo, ethanol_dose, extract_store, extract_take, extract_weigh,
    flower_cut_scalpel, fraction_weigh, fruit_cut_scalpel, fruit_cut_scissors, holder_dock,
    insect_catch, insect_place, label_photo, labelled_sample_photo, leaf_cut_scalpel,
    leaf_cut_scissors, leaf_wrap, packet_return, packet_weigh, root_cut_scalpel, root_cut_scissors,
    sample_photo, sample_video, sequence_start, site_video, splat_recording, system_scan,
    tube_dried, tube_dry, tube_retrieve, tube_scan, vial_box_freeze, vial_box_retrieve, vial_clamp,
    vial_grind, vial_place, wet_grind,
};
use crate::displays::Displays;

/// A scene composed from a [`Stage`] alone, with what else it shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[expect(missing_docs, reason = "each is the function of its name")]
pub enum StageScene {
    BarkCutGouge,
    BeadsSonicate,
    BladeClean,
    BoxFreeze(Displays),
    BoxPreserve,
    BoxRetrieve(Displays),
    DetailPhotoFlower,
    DetailPhotoHerbivory,
    DetailPhotoLeaf,
    DetailPhotoRefuge,
    EcosystemPhoto,
    FlowerCutScalpel,
    FruitCutScalpel,
    FruitCutScissors,
    HolderDock { held: Holder, solvents: Solvents },
    InsectCatch,
    LabelPhoto,
    LabelledSamplePhoto,
    LeafCutScalpel,
    LeafCutScissors,
    LeafWrap,
    PacketWeigh,
    RootCutScalpel,
    RootCutScissors,
    SamplePhoto,
    SampleVideo,
    SequenceStart { polarity: Polarity, held: Holder, solvents: Solvents, injected: Seat },
    SiteVideo,
    SplatRecording,
    SystemScan(Solvents),
    TubeDried(Displays),
    TubeDry(Displays),
    TubeRetrieve,
    TubeScan,
    VialBoxFreeze(Displays),
    VialBoxRetrieve(Displays),
    VialPlace { boxed: VialBox, held: Holder, vial: Carried },
}

impl StageScene {
    /// Composes the scene from `stage`.
    ///
    /// # Errors
    /// [`BuildError`] as the function of the scene says.
    pub fn compose(&self, stage: Stage<'_>) -> Result<Built<StandardScene>, BuildError> {
        match self {
            Self::BarkCutGouge => bark_cut_gouge(stage),
            Self::BeadsSonicate => beads_sonicate(stage),
            Self::BladeClean => blade_clean(stage),
            Self::BoxFreeze(displays) => box_freeze(stage, *displays),
            Self::BoxPreserve => box_preserve(stage),
            Self::BoxRetrieve(displays) => box_retrieve(stage, *displays),
            Self::DetailPhotoFlower => detail_photo_flower(stage),
            Self::DetailPhotoHerbivory => detail_photo_herbivory(stage),
            Self::DetailPhotoLeaf => detail_photo_leaf(stage),
            Self::DetailPhotoRefuge => detail_photo_refuge(stage),
            Self::EcosystemPhoto => ecosystem_photo(stage),
            Self::FlowerCutScalpel => flower_cut_scalpel(stage),
            Self::FruitCutScalpel => fruit_cut_scalpel(stage),
            Self::FruitCutScissors => fruit_cut_scissors(stage),
            Self::HolderDock { held, solvents } => holder_dock(stage, held, *solvents),
            Self::InsectCatch => insect_catch(stage),
            Self::LabelPhoto => label_photo(stage),
            Self::LabelledSamplePhoto => labelled_sample_photo(stage),
            Self::LeafCutScalpel => leaf_cut_scalpel(stage),
            Self::LeafCutScissors => leaf_cut_scissors(stage),
            Self::LeafWrap => leaf_wrap(stage),
            Self::PacketWeigh => packet_weigh(stage),
            Self::RootCutScalpel => root_cut_scalpel(stage),
            Self::RootCutScissors => root_cut_scissors(stage),
            Self::SamplePhoto => sample_photo(stage),
            Self::SampleVideo => sample_video(stage),
            Self::SequenceStart { polarity, held, solvents, injected } => {
                sequence_start(stage, *polarity, held, *solvents, *injected)
            }
            Self::SiteVideo => site_video(stage),
            Self::SplatRecording => splat_recording(stage),
            Self::SystemScan(solvents) => system_scan(stage, *solvents),
            Self::TubeDried(displays) => tube_dried(stage, *displays),
            Self::TubeDry(displays) => tube_dry(stage, *displays),
            Self::TubeRetrieve => tube_retrieve(stage),
            Self::TubeScan => tube_scan(stage),
            Self::VialBoxFreeze(displays) => vial_box_freeze(stage, *displays),
            Self::VialBoxRetrieve(displays) => vial_box_retrieve(stage, *displays),
            Self::VialPlace { boxed, held, vial } => vial_place(stage, boxed, held, *vial),
        }
    }
}

/// A scene that shows where the balls or the powder lie, so that it needs the
/// poses of a [`Lab`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[expect(missing_docs, reason = "each is the function of its name")]
pub enum LabScene {
    BallsDrop,
    BeadsWash,
    CentrifugeSpin,
    EthanolDose,
    ExtractStore,
    ExtractTake,
    ExtractWeigh,
    FractionWeigh,
    InsectPlace,
    PacketReturn,
    VialClamp,
    VialGrind,
    WetGrind,
}

impl LabScene {
    /// The scenes that [`Poses::played`](super::Poses::played) composes on its
    /// way, in order. They show the assets of
    /// [`Poses::KEYS`](super::Poses::KEYS) alone.
    pub const PLAYED: [Self; 4] =
        [Self::VialGrind, Self::EthanolDose, Self::WetGrind, Self::CentrifugeSpin];

    /// Returns the last part of the poses that the scene is composed from.
    #[must_use]
    pub const fn opens_on(self) -> Part {
        match self {
            Self::BallsDrop
            | Self::FractionWeigh
            | Self::InsectPlace
            | Self::PacketReturn
            | Self::VialClamp
            | Self::VialGrind => Part::Dropped,
            Self::EthanolDose => Part::Ground,
            Self::WetGrind => Part::Dosed,
            Self::CentrifugeSpin => Part::Mixed,
            Self::BeadsWash | Self::ExtractStore | Self::ExtractTake | Self::ExtractWeigh => {
                Part::Packed
            }
        }
    }

    /// Composes the scene from `lab`.
    ///
    /// # Errors
    /// [`BuildError`] as the function of the scene says.
    pub fn compose(self, lab: Lab<'_>) -> Result<Built<StandardScene>, BuildError> {
        match self {
            Self::BallsDrop => balls_drop(lab),
            Self::BeadsWash => beads_wash(lab),
            Self::CentrifugeSpin => centrifuge_spin(lab),
            Self::EthanolDose => ethanol_dose(lab),
            Self::ExtractStore => extract_store(lab),
            Self::ExtractTake => extract_take(lab),
            Self::ExtractWeigh => extract_weigh(lab),
            Self::FractionWeigh => fraction_weigh(lab),
            Self::InsectPlace => insect_place(lab),
            Self::PacketReturn => packet_return(lab),
            Self::VialClamp => vial_clamp(lab),
            Self::VialGrind => vial_grind(lab),
            Self::WetGrind => wet_grind(lab),
        }
    }
}
