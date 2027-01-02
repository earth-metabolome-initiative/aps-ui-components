//! The scenes of the lab, which open on where the balls, the powder and the
//! pellet came to rest in the scene before.
//!
//! Finding that takes about ten seconds on a recent phone, so the organization
//! stores it in `drawing_poses` by a digest of the drawings. A device that
//! lacks the record requests it and computes it itself in a worker, one digest
//! at a time. [`Scenes::lab`](crate::scenes::Scenes::lab) shows a scene as soon
//! as the part it opens on is there.

use std::sync::Arc;

use aps::{
    DrawingPoseRequest,
    aps_asset_models::{
        SetDrawingPoseRequestBallModelKey, SetDrawingPoseRequestCentrifugeModelKey,
        SetDrawingPoseRequestDispenserModelKey, SetDrawingPoseRequestKey,
        SetDrawingPoseRequestMillModelKey, SetDrawingPoseRequestOrganizationKey,
        SetDrawingPoseRequestRackModelKey, SetDrawingPoseRequestSampleModelKey,
        SetDrawingPoseRequestSolventModelKey, SetDrawingPoseRequestVialModelKey,
    },
    drawing_pose_requests, drawing_poses,
};
use aps_animations::scenes::{LabScene, Poses};
use diesel::{
    BoolExpressionMethods, ExpressionMethods, OptionalExtension, QueryDsl, QueryResult,
    RunQueryDsl, SelectableHelper, SqliteConnection,
};
use diesel_builders::{BuildableTable, Insert};
use leptos::prelude::*;

use crate::{
    drawings::{DrawingsError, Rows, SceneError},
    keys::{AssetModelKey, DrawingPoseRequestKey, OrganizationKey},
    scenes::{SceneEvent, SceneEvents},
};

mod desk;
mod web;

pub use desk::{Computed, Desk, Device, Digest, Resting, compute};
pub use web::{Answers, Browser, aps_lab_poses_answer};

/// The models that every scene of the lab is played with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LabModels {
    /// The milling balls.
    pub balls: AssetModelKey,
    /// The centrifuge.
    pub centrifuge: AssetModelKey,
    /// The dispenser of the solvent.
    pub dispenser: AssetModelKey,
    /// The ball mill.
    pub mill: AssetModelKey,
    /// The rack of the vials.
    pub rack: AssetModelKey,
    /// The sample that is milled.
    pub sample: AssetModelKey,
    /// The solvent.
    pub solvent: AssetModelKey,
    /// The vial.
    pub vial: AssetModelKey,
}

impl LabModels {
    /// Returns each model beside the key it fills.
    #[must_use]
    pub const fn keyed(&self) -> [(&'static str, AssetModelKey); 8] {
        [
            ("balls", self.balls),
            ("centrifuge", self.centrifuge),
            ("dispenser", self.dispenser),
            ("mill", self.mill),
            ("rack", self.rack),
            ("sample", self.sample),
            ("solvent", self.solvent),
            ("vial", self.vial),
        ]
    }
}

/// A request for the poses that an organization lacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoseRequest {
    /// The organization they are stored for.
    pub organization: OrganizationKey,
    /// The models the scenes show.
    pub models: LabModels,
}

impl PoseRequest {
    /// Writes the request under `key`, whose namespace is that of the user.
    ///
    /// # Errors
    /// What the insertion fails with.
    pub fn insert(
        &self,
        key: DrawingPoseRequestKey,
        connection: &mut SqliteConnection,
    ) -> QueryResult<DrawingPoseRequest> {
        let models = self.models;
        let row = SetDrawingPoseRequestKey::key(drawing_pose_requests::table::builder(), key)
            .organization_key(self.organization)
            .ball_model_key(models.balls)
            .centrifuge_model_key(models.centrifuge)
            .dispenser_model_key(models.dispenser)
            .mill_model_key(models.mill)
            .rack_model_key(models.rack)
            .sample_model_key(models.sample)
            .solvent_model_key(models.solvent)
            .vial_model_key(models.vial);
        Ok(row.insert(connection)?)
    }

    /// Returns whether the replica holds a request for the same.
    ///
    /// # Errors
    /// What the query fails with.
    fn is_open(&self, connection: &mut SqliteConnection) -> QueryResult<bool> {
        let (organization, sample) = (self.organization, self.models.sample);
        let open = drawing_pose_requests::table
            .filter(
                drawing_pose_requests::organization_namespace_id
                    .eq(organization.namespace_id)
                    .and(drawing_pose_requests::organization_id.eq(organization.id))
                    .and(drawing_pose_requests::sample_model_namespace_id.eq(sample.namespace_id))
                    .and(drawing_pose_requests::sample_model_id.eq(sample.id)),
            )
            .select(DrawingPoseRequest::as_select())
            .load(connection)?;
        Ok(open.iter().any(|row| {
            self.models
                == LabModels {
                    balls: row.ball_model_key(),
                    centrifuge: row.centrifuge_model_key(),
                    dispenser: row.dispenser_model_key(),
                    mill: row.mill_model_key(),
                    rack: row.rack_model_key(),
                    sample: row.sample_model_key(),
                    solvent: row.solvent_model_key(),
                    vial: row.vial_model_key(),
                }
        }))
    }
}

/// What a scene of the lab is composed from, as the replica holds it.
pub struct LabDrawings {
    /// The request that gets the poses when they are absent.
    request: PoseRequest,
    /// The rows of every model of the scene.
    rows: Arc<Rows>,
    /// What the poses are found by.
    digest: Digest,
    /// The record of the organization.
    stored: Option<String>,
    /// Whether the replica holds a request for the poses.
    requested: bool,
}

impl LabDrawings {
    /// Reads what a scene with `models`, and with `others` in the place of the
    /// keys they stand beside, needs from the replica. The poses are those of
    /// `organization`.
    ///
    /// # Errors
    /// [`SceneError`] when the replica refuses a query, a drawing is missing or
    /// cannot show its model, or a model of `models` has no drawing.
    pub fn read(
        connection: &mut SqliteConnection,
        organization: OrganizationKey,
        models: LabModels,
        others: &[(&str, AssetModelKey)],
    ) -> Result<Self, SceneError> {
        let filled: Vec<_> = models.keyed().into_iter().chain(others.iter().copied()).collect();
        let rows = Rows::read(connection, &filled).map_err(DrawingsError::from)?;
        let (registry, cast) = rows.cast()?;
        let digest = Digest::of(&registry, &cast)?;
        let request = PoseRequest { organization, models };
        let stored = drawing_poses::table
            .filter(
                drawing_poses::organization_namespace_id
                    .eq(organization.namespace_id)
                    .and(drawing_poses::organization_id.eq(organization.id))
                    .and(drawing_poses::inputs_digest.eq(digest.bytes())),
            )
            .select(drawing_poses::record)
            .first(connection)
            .optional()
            .map_err(DrawingsError::from)?;
        let requested = request.is_open(connection).map_err(DrawingsError::from)?;
        Ok(Self { request, rows: Arc::new(rows), digest, stored, requested })
    }

    /// Returns what the poses are found by.
    #[must_use]
    pub const fn digest(&self) -> Digest {
        self.digest
    }

    /// Returns the record of the organization.
    #[must_use]
    pub fn stored(&self) -> Option<&str> {
        self.stored.as_deref()
    }

    /// Returns whether the replica holds a request for the poses.
    #[must_use]
    pub const fn is_requested(&self) -> bool {
        self.requested
    }
}

/// What a scene of the lab is read from.
type Read = Result<Arc<LabDrawings>, Arc<SceneError>>;

/// The rows of the lab and the poses its scenes open on.
type Opened = Result<(Arc<Rows>, Arc<Poses>), Arc<SceneError>>;

/// The poses the page knows or computes, shared by all its steps.
#[derive(Debug)]
pub(crate) struct LabPoses<D: 'static> {
    /// What decides on them.
    desk: StoredValue<Desk<D>, LocalStorage>,
    /// Tells the steps that the desk knows more.
    changed: ArcTrigger,
}

impl<D: 'static> Clone for LabPoses<D> {
    fn clone(&self) -> Self {
        Self { desk: self.desk, changed: self.changed.clone() }
    }
}

impl<D: Device + 'static> LabPoses<D> {
    /// Returns poses computed by `device`, which adds what it finds to
    /// `answers`. The scenes composed on the way go to `scenes`.
    pub(crate) fn with_device(device: D, answers: Answers, scenes: SceneEvents) -> Self {
        let poses =
            Self { desk: StoredValue::new_local(Desk::new(device)), changed: ArcTrigger::new() };
        let answered = poses.clone();
        Effect::new(move || {
            answers.track();
            let heard = answers.try_update_untracked(std::mem::take).unwrap_or_default();
            if heard.is_empty() {
                return;
            }
            let composed: Vec<_> = heard
                .into_iter()
                .filter_map(|(digest, answer)| {
                    answered.desk.try_update_value(|desk| desk.answered(digest, answer)).flatten()
                })
                .collect();
            answered.changed.notify();
            scenes.update(|events| {
                events.extend(
                    composed.into_iter().map(|(digest, text)| SceneEvent::CameAlong(digest, text)),
                );
            });
        });
        poses
    }

    /// Returns the rows of `lab` and the poses `scene` opens on. It is
    /// [`SceneError::Computing`] until these are there.
    ///
    /// `request` is called at most once for a digest, when the organization
    /// lacks its poses and `writes` says that the user writes in one of its
    /// projects.
    pub(crate) fn resting(
        &self,
        lab: Signal<Read>,
        writes: Signal<bool>,
        request: Callback<PoseRequest>,
        scene: Signal<LabScene>,
    ) -> Signal<Opened> {
        let poses = self.clone();
        let shown = StoredValue::new(None::<Digest>);
        Effect::new(move || {
            let lab = lab.get();
            let writes = writes.get();
            let digest = lab.as_ref().ok().map(|lab| lab.digest);
            let due = poses.desk.try_update_value(|desk| {
                let before = shown.get_value();
                if before != digest {
                    if let Some(digest) = digest {
                        desk.opened(digest);
                    }
                    if let Some(before) = before {
                        desk.replaced(before);
                    }
                    shown.set_value(digest);
                }
                lab.as_ref().is_ok_and(|lab| {
                    desk.read(lab.digest, &lab.rows, lab.stored.as_deref());
                    writes
                        && lab.stored.is_none()
                        && !lab.requested
                        && desk.requests(lab.digest, lab.request.organization)
                })
            });
            poses.changed.notify();
            if let Ok(lab) = lab
                && due == Some(true)
            {
                request.run(lab.request);
            }
        });
        let desk = self.desk;
        on_cleanup(move || {
            if let Some(digest) = shown.try_get_value().flatten() {
                desk.try_update_value(|desk| desk.closed(digest));
            }
        });

        let changed = self.changed.clone();
        Signal::derive(move || {
            changed.track();
            let lab = lab.get()?;
            let part = scene.get().opens_on();
            match desk.with_value(|desk| desk.resting(lab.digest, part)) {
                Resting::Known(poses) => Ok((Arc::clone(&lab.rows), poses)),
                Resting::Failed(why) => Err(Arc::new(SceneError::Poses(why))),
                Resting::Computing => Err(Arc::new(SceneError::Computing)),
            }
        })
    }

    /// Deletes all that the device keeps and stops what it computes.
    pub(crate) fn forget(&self) {
        self.desk.update_value(Desk::forget);
        self.changed.notify();
    }
}
