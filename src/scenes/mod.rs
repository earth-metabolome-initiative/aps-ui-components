//! The animated scenes of the steps, composed in a worker and kept on the
//! device.
//!
//! Composing a scene takes seconds, and nothing else on a page moves meanwhile.
//! [`Scenes`] has a worker do it, one scene after the other and that of the
//! step opened last first. Each scene is kept by a digest of all it is composed
//! from.

use std::{fmt, sync::Arc};

use aps_animations::{
    scenes::{Lab, LabScene, Poses, Stage, StageScene},
    theme,
};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use svgoat::{RenderCtx, Scene, StandardScene};

use crate::{
    drawings::{Rows, SceneError},
    lab::{Answers, Browser, Device, Digest, LabDrawings, LabPoses, PoseRequest},
    worker::JobError,
};

mod desk;
mod store;
mod web;

pub use desk::{Making, SceneDesk, SceneDevice, SceneEvent};
pub use store::StoreError;
pub use web::{Studio, aps_scene_answer};

/// What every name in a [`SceneText`] begins with, which no drawing contains.
const PREFIX: &str = "aps-scene-";

/// The text of the SVG of a scene.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SceneText(Arc<str>);

impl SceneText {
    /// Returns the text of `scene`.
    #[must_use]
    pub fn of(scene: &StandardScene) -> Self {
        let options =
            RenderCtx { captions: false, prefix: PREFIX.to_owned(), ..RenderCtx::default() };
        Self(scene.render(&options).into_string().into())
    }

    /// Returns the scene whose text the device kept.
    fn kept(text: String) -> Self {
        Self(text.into())
    }

    /// Returns the text.
    fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the SVG whose names all begin with `prefix`. They hold for the
    /// whole page, so two SVGs in one page need two prefixes.
    #[must_use]
    pub fn with_prefix(&self, prefix: &str) -> String {
        self.0.replace(PREFIX, prefix)
    }
}

impl fmt::Debug for SceneText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "SceneText({} bytes)", self.0.len())
    }
}

/// The SHA-256 of all that a scene is composed from, and of the module of the
/// application that composes it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SceneDigest(Digest);

impl SceneDigest {
    /// Returns the digest of `scene` with `rows` and, in the lab, `poses`.
    fn of(
        module: &str,
        scene: &impl Serialize,
        rows: &impl Serialize,
        poses: Option<impl Serialize>,
    ) -> Self {
        let mut sha = <Sha256 as sha2::Digest>::new();
        // A digest refuses no bytes, and every key of these is a text.
        serde_json::to_writer(&mut sha, &(module, scene, rows, poses))
            .expect("All that a scene is composed from is written as JSON.");
        Self(Digest::from_bytes(sha2::Digest::finalize(sha).into()))
    }

    /// Returns the digest of `scene` of the lab with `rows` and `poses`, of
    /// which the parts after the one it opens on take no part. They may not be
    /// there yet.
    ///
    /// The scenes of [`LabScene::PLAYED`] show the assets of [`Poses::KEYS`]
    /// alone, so the other models a step reads take no part either.
    pub(crate) fn of_lab(module: &str, scene: LabScene, rows: &Rows, poses: &Poses) -> Self {
        let poses = Some(poses.up_to(scene.opens_on()));
        if LabScene::PLAYED.contains(&scene) {
            Self::of(module, &scene, &rows.only(&Poses::KEYS), poses)
        } else {
            Self::of(module, &scene, rows, poses)
        }
    }
}

impl fmt::Display for SceneDigest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, formatter)
    }
}

impl fmt::Debug for SceneDigest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

/// A scene with all it is composed from, which can be sent to a worker.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Job {
    /// A scene composed from drawings alone.
    Stage {
        /// The scene.
        scene: StageScene,
        /// The rows of its models.
        rows: Arc<Rows>,
    },
    /// A scene that shows where the balls or the powder lie.
    Lab {
        /// The scene.
        scene: LabScene,
        /// The rows of its models.
        rows: Arc<Rows>,
        /// Where the lab leaves the sample, up to the part the scene opens on
        /// or further.
        poses: Arc<Poses>,
    },
}

impl Job {
    /// Returns what the scene is found by, as the application of the module
    /// `module` composes it.
    #[must_use]
    pub fn digest(&self, module: &str) -> SceneDigest {
        match self {
            Self::Stage { scene, rows } => SceneDigest::of(module, scene, rows, None::<()>),
            Self::Lab { scene, rows, poses } => SceneDigest::of_lab(module, *scene, rows, poses),
        }
    }

    /// Composes the scene, which takes seconds.
    ///
    /// # Errors
    /// [`JobError::Refused`] when the rows lack a drawing or do not make the
    /// scene.
    pub fn compose(&self) -> Result<SceneText, JobError> {
        let (Self::Stage { rows, .. } | Self::Lab { rows, .. }) = self;
        let (registry, cast) = rows.cast().map_err(JobError::refused)?;
        let stage = Stage { registry: &registry, theme: theme(), cast: &cast };
        let built = match self {
            Self::Stage { scene, .. } => scene.compose(stage),
            Self::Lab { scene, poses, .. } => scene.compose(Lab { stage, poses }),
        };
        built.map(|built| SceneText::of(&built.output)).map_err(JobError::refused)
    }
}

/// What a device found, in order, until the desk takes it in.
pub type SceneEvents = RwSignal<Vec<SceneEvent>>;

/// What [`ScenePlayer`](crate::components::ScenePlayer) shows.
pub type Shown = Result<SceneText, Arc<SceneError>>;

/// The scenes of an application, shared by all its steps. The application makes
/// one at its root.
#[derive(Debug)]
pub struct Scenes<P: 'static, S: 'static> {
    /// The poses of the scenes of the lab.
    poses: LabPoses<P>,
    /// What decides on the scenes.
    desk: StoredValue<SceneDesk<S>, LocalStorage>,
    /// Tells the steps that the desk knows more.
    changed: ArcTrigger,
    /// The module of the application.
    module: Arc<str>,
}

impl<P: 'static, S: 'static> Clone for Scenes<P, S> {
    fn clone(&self) -> Self {
        Self {
            poses: self.poses.clone(),
            desk: self.desk,
            changed: self.changed.clone(),
            module: Arc::clone(&self.module),
        }
    }
}

impl Scenes<Browser, Studio> {
    /// Returns the scenes of an application whose JavaScript module, as
    /// `wasm-bindgen` wrote it, is at the absolute URL `module`. Its
    /// WebAssembly is beside it, and its name changes with its contents.
    ///
    /// The workers load the same module, and with it run the `main` of the
    /// application, which has to return at once when
    /// [`is_worker`](crate::worker::is_worker).
    #[must_use]
    pub fn new(module: &str) -> Self {
        let (answers, events) = (RwSignal::new(Vec::new()), RwSignal::new(Vec::new()));
        let (lab, studio) = (Browser::new(module.to_owned(), answers), Studio::new(module, events));
        Self::with_devices(module, (lab, answers), (studio, events))
    }
}

impl<P: Device + 'static, S: SceneDevice + 'static> Scenes<P, S> {
    /// Returns the scenes that `studio` composes on poses that `lab` computes,
    /// each beside where it says what it finds.
    pub fn with_devices(
        module: &str,
        (lab, answers): (P, Answers),
        (studio, events): (S, SceneEvents),
    ) -> Self {
        let scenes = Self {
            poses: LabPoses::with_device(lab, answers, events),
            desk: StoredValue::new_local(SceneDesk::new(studio)),
            changed: ArcTrigger::new(),
            module: module.into(),
        };
        let (desk, changed) = (scenes.desk, scenes.changed.clone());
        Effect::new(move || {
            events.track();
            let heard = events.try_update_untracked(std::mem::take).unwrap_or_default();
            if !heard.is_empty() {
                desk.update_value(|desk| heard.into_iter().for_each(|event| desk.heard(event)));
                changed.notify();
            }
        });
        scenes
    }

    /// Returns `scene` with the models of `rows`. It is
    /// [`SceneError::Composing`] until the scene is there.
    #[must_use]
    pub fn stage(
        &self,
        rows: Signal<Result<Arc<Rows>, Arc<SceneError>>>,
        scene: Signal<StageScene>,
    ) -> Signal<Shown> {
        self.shown(move || Ok(Job::Stage { rows: rows.get()?, scene: scene.get() }))
    }

    /// Returns `scene` of the lab with the drawings of `lab`. It is
    /// [`SceneError::Computing`] until the poses it opens on are there, and
    /// then [`SceneError::Composing`] until the scene is.
    ///
    /// `request` is called at most once for a digest, when the organization
    /// lacks its poses and `writes` says that the user writes in one of its
    /// projects.
    #[must_use]
    pub fn lab(
        &self,
        lab: Signal<Result<Arc<LabDrawings>, Arc<SceneError>>>,
        writes: Signal<bool>,
        request: Callback<PoseRequest>,
        scene: Signal<LabScene>,
    ) -> Signal<Shown> {
        let resting = self.poses.resting(lab, writes, request, scene);
        self.shown(move || {
            let (rows, poses) = resting.get()?;
            Ok(Job::Lab { rows, poses, scene: scene.get() })
        })
    }

    /// Returns the scene of `job`.
    fn shown(
        &self,
        job: impl Fn() -> Result<Job, Arc<SceneError>> + Send + Sync + 'static,
    ) -> Signal<Shown> {
        let (desk, module) = (self.desk, Arc::clone(&self.module));
        let wanted = Memo::new_with_compare(
            move |_| job().map(|job| (job.digest(&module), job)),
            |before, after| !matches!((before, after), (Some(Ok((one, _))), Some(Ok((other, _)))) if one == other),
        );
        let shown = StoredValue::new(None::<SceneDigest>);
        let opens = self.changed.clone();
        Effect::new(move || {
            let wanted = wanted.get().ok();
            let digest = wanted.as_ref().map(|(digest, _)| *digest);
            let before = shown.get_value();
            if before == digest {
                return;
            }
            desk.update_value(|desk| {
                if let Some((digest, job)) = &wanted {
                    desk.opened(*digest, job);
                }
                if let Some(before) = before {
                    desk.replaced(before);
                }
            });
            shown.set_value(digest);
            opens.notify();
        });
        on_cleanup(move || {
            if let Some(digest) = shown.try_get_value().flatten() {
                desk.try_update_value(|desk| desk.closed(digest));
            }
        });
        let changed = self.changed.clone();
        Memo::new_with_compare(
            move |_| {
                changed.track();
                let (digest, _) = wanted.get()?;
                match desk.with_value(|desk| desk.making(digest)) {
                    Making::Made(text) => Ok(text),
                    Making::Failed(why) => Err(Arc::new(SceneError::Scene(why))),
                    Making::Pending => Err(Arc::new(SceneError::Composing)),
                }
            },
            |before, after| {
                match (before, after) {
                    (Some(Ok(one)), Some(Ok(other))) => one != other,
                    (Some(Err(one)), Some(Err(other))) => {
                        !(Arc::ptr_eq(one, other) || one.is_pending() && other.is_pending())
                    }
                    _ => true,
                }
            },
        )
        .into()
    }

    /// Deletes all that the device keeps and stops what it makes, for when the
    /// user logs out.
    pub fn forget(&self) {
        self.poses.forget();
        self.desk.update_value(SceneDesk::forget);
        self.changed.notify();
    }
}
