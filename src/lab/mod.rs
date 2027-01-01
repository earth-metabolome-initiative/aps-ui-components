//! The scenes of the lab, which open on where the balls, the powder and the
//! pellet came to rest in the scene before.
//!
//! Finding that takes the better part of a minute, so the organization stores
//! it in `drawing_poses` by a digest of the drawings. A device that lacks the
//! record requests it and computes it itself in a worker, one digest at a time,
//! and [`LabPoses`] shows the scene as soon as either is done.

use std::sync::Arc;

use aps::{
    DrawingPoseRequest,
    aps_drawing_pose_requests::{
        SetDrawingPoseRequestBallModelKey, SetDrawingPoseRequestCentrifugeModelKey,
        SetDrawingPoseRequestDispenserModelKey, SetDrawingPoseRequestKey,
        SetDrawingPoseRequestMillModelKey, SetDrawingPoseRequestOrganizationKey,
        SetDrawingPoseRequestRackModelKey, SetDrawingPoseRequestSampleModelKey,
        SetDrawingPoseRequestSolventModelKey, SetDrawingPoseRequestVialModelKey,
    },
    drawing_pose_requests, drawing_poses,
};
use aps_animations::{
    scenes::{Lab, Poses, Stage},
    theme,
};
use diesel::{
    BoolExpressionMethods, ExpressionMethods, OptionalExtension, QueryDsl, QueryResult,
    RunQueryDsl, SelectableHelper, SqliteConnection,
};
use diesel_builders::{BuildableTable, Insert};
use leptos::prelude::*;
use svgoat::{BuildError, Built, Cast, Registry, StandardScene};

use crate::{
    drawings::{DrawingsError, Rows, SceneError},
    keys::{AssetModelKey, DrawingPoseRequestKey, OrganizationKey},
};

mod desk;
mod web;

pub use desk::{Desk, Device, Digest, Resting, compute};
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
    rows: Rows,
    /// The drawings the rows make.
    registry: Registry,
    /// The model that fills each key.
    cast: Cast,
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
        Ok(Self { request, rows, registry, cast, digest, stored, requested })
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

/// The poses the page knows or computes, shared by all its steps. The
/// application makes one at its root.
#[derive(Debug)]
pub struct LabPoses<D: 'static> {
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
    /// Returns poses computed by `device`, which sets `answers` to what it
    /// finds for a digest.
    pub fn with_device(
        device: D,
        answers: RwSignal<Option<(Digest, Result<String, String>)>>,
    ) -> Self {
        let poses =
            Self { desk: StoredValue::new_local(Desk::new(device)), changed: ArcTrigger::new() };
        let answered = poses.clone();
        Effect::new(move || {
            if let Some((digest, answer)) = answers.get() {
                answered.desk.update_value(|desk| desk.answered(digest, answer));
                answered.changed.notify();
            }
        });
        poses
    }

    /// Returns the scene that `scene` composes from `lab`, for
    /// [`ScenePlayer`](crate::components::ScenePlayer). It is
    /// [`SceneError::Computing`] until the poses are there.
    ///
    /// `request` is called at most once for a digest, when the organization
    /// lacks its poses and `writes` says that the user writes in one of its
    /// projects.
    pub fn scene(
        &self,
        lab: Signal<Result<Arc<LabDrawings>, Arc<SceneError>>>,
        writes: Signal<bool>,
        request: Callback<PoseRequest>,
        scene: impl Fn(Lab<'_>) -> Result<Built<StandardScene>, BuildError> + Send + Sync + 'static,
    ) -> Signal<Result<Arc<StandardScene>, Arc<SceneError>>> {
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

        // A scene that plays is composed again only when its drawings change.
        // The arrival of the record of the organization changes none.
        let drawn = Memo::new_with_compare(
            move |_| lab.get(),
            |before, after| before.map(rows) != after.map(rows),
        );
        let changed = self.changed.clone();
        let resting = Memo::new(move |_| {
            changed.track();
            drawn.get().map(|lab| desk.with_value(|desk| desk.resting(lab.digest))).ok()
        });
        Memo::new_with_compare(
            move |_| {
                let lab = drawn.get()?;
                match resting.get() {
                    Some(Resting::Known(poses)) => composed(&lab, &poses, &scene),
                    Some(Resting::Failed(why)) => Err(Arc::new(SceneError::Poses(why))),
                    Some(Resting::Computing) | None => Err(Arc::new(SceneError::Computing)),
                }
            },
            |_, _| true,
        )
        .into()
    }

    /// Deletes all that the device keeps and stops what it computes, for when
    /// the user logs out.
    pub fn forget(&self) {
        self.desk.update_value(Desk::forget);
        self.changed.notify();
    }
}

/// Returns the rows of `read`, none when it failed.
fn rows(read: &Read) -> Option<&Rows> {
    read.as_ref().ok().map(|lab| &lab.rows)
}

/// Returns the scene that `scene` composes from `lab`, opened on `poses`.
///
/// # Errors
/// [`SceneError::Build`] when the drawings do not make the scene.
fn composed(
    lab: &LabDrawings,
    poses: &Poses,
    scene: impl Fn(Lab<'_>) -> Result<Built<StandardScene>, BuildError>,
) -> Result<Arc<StandardScene>, Arc<SceneError>> {
    let stage = Stage { registry: &lab.registry, theme: theme(), cast: &lab.cast };
    scene(Lab { stage, poses })
        .map(|built| Arc::new(built.output))
        .map_err(|error| Arc::new(SceneError::Build(error)))
}
