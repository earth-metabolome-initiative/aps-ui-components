//! How a device finds, requests and computes where the balls and the powder lie
//! in the scenes of the lab.

use std::{cell::Cell, collections::BTreeMap, fs, path::Path, sync::Arc};

use aps::{DrawingPoseRequest, drawing_pose_requests, drawing_poses};
use aps_animations::scenes::{LabScene, Poses};
use aps_test_utils::{Replica, Tenant};
use aps_ui_components::{
    drawings::{Rows, SceneError},
    keys::{DrawingPoseRequestKey, OrganizationKey},
    lab::{
        Computed, Desk, Device, Digest, LabDrawings, LabModels, PoseRequest, Resting,
        aps_lab_poses_answer, compute,
    },
    scenes::{Job, SceneDigest, SceneText, StoreError},
    worker::JobError,
};
use diesel::{
    ExpressionMethods, QueryDsl, QueryResult, RunQueryDsl, SelectableHelper, SqliteConnection,
    insert_into,
};
use rosetta_uuid::Uuid;

#[expect(dead_code, reason = "other test targets use the rest of the bench")]
mod bench;
use bench::drawn;

/// A device whose worker answers on command.
#[derive(Default)]
struct Bench {
    /// What it keeps.
    kept: BTreeMap<String, String>,
    /// What it started to compute, in order.
    started: Vec<Digest>,
    /// How many computations were stopped.
    stopped: usize,
    /// Whether it refuses to start.
    refuses: Cell<bool>,
    /// Whether its storage is full.
    full: Cell<bool>,
}

impl Device for Bench {
    fn kept(&self, name: &str) -> Option<String> {
        self.kept.get(name).cloned()
    }

    fn keep(&mut self, name: &str, text: &str) -> Result<(), StoreError> {
        if self.full.get() {
            return Err(StoreError::Absent);
        }
        self.kept.insert(name.to_owned(), text.to_owned());
        Ok(())
    }

    fn delete(&mut self, start: &str) {
        self.kept.retain(|name, _| !name.starts_with(start));
    }

    fn start(&mut self, digest: Digest, _: &Rows) -> Result<(), JobError> {
        if self.refuses.get() {
            return Err(refusal("no worker"));
        }
        self.started.push(digest);
        Ok(())
    }

    fn stop(&mut self) {
        self.stopped += 1;
    }
}

/// The digest of 32 times `byte`.
fn digest(byte: u8) -> Digest {
    serde_json::from_value(vec![byte; 32].into()).expect("A digest.")
}

/// Rows of no model, which the desk only hands on.
fn no_rows() -> Rows {
    serde_json::from_str(r#"{"filled": [], "texts": [], "materials": []}"#).expect("The rows.")
}

/// The poses of the plant in the collection.
fn plant() -> Poses {
    let file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("plans/animations/collection/poses/plant.toml");
    toml::from_str(&fs::read_to_string(file).expect("The file of the poses.")).expect("The poses.")
}

/// The record of the plant in the collection.
fn record() -> String {
    serde_json::to_string(&plant()).expect("The record.")
}

/// The refusal of a job for the reason `why`.
fn refusal(why: &str) -> JobError {
    JobError::Refused(why.to_owned())
}

/// What a worker computes that finds the plant, with one scene.
fn computed() -> Computed {
    let digest: SceneDigest = serde_json::from_value(vec![7; 32].into()).expect("A digest.");
    let scene: SceneText = serde_json::from_value("grind".into()).expect("A text.");
    Computed { record: record(), scenes: vec![(digest, scene)] }
}

/// A desk with an open step for each of `digests`, none of them stored.
fn desk(device: Bench, digests: &[Digest]) -> Desk<Bench> {
    let mut desk = Desk::new(device);
    for digest in digests {
        desk.opened(*digest);
        desk.read(*digest, &no_rows(), None);
    }
    desk
}

/// Whether `desk` knows the poses of `digest`.
fn knows(desk: &Desk<Bench>, digest: Digest) -> bool {
    matches!(desk.resting(digest), Resting::Known(_))
}

/// Digests are computed one at a time and in order, and one that two steps need
/// only once.
#[test]
fn poses_are_computed_one_digest_after_the_other() {
    let (one, two) = (digest(1), digest(2));
    let mut desk = desk(Bench::default(), &[one, two, one, two]);
    assert_eq!(desk.device().started, [one]);
    assert_eq!(desk.resting(one), Resting::Computing);
    assert_eq!(desk.resting(two), Resting::Computing);

    let dropped = desk.answered(two, Ok(computed()));
    assert!(dropped.is_empty() && !knows(&desk, two), "an answer nobody waits for is taken");

    assert_eq!(desk.answered(one, Ok(computed())), computed().scenes);
    assert_eq!(desk.device().started, [one, two]);
    assert!(matches!(desk.resting(one), Resting::Known(poses) if *poses == plant()));
    assert_eq!(desk.resting(one), desk.resting(one));
    desk.answered(two, Ok(computed()));
    assert!(knows(&desk, two));
}

/// What was computed is there when the application opens again.
#[test]
fn computed_poses_survive_a_reload() {
    let one = digest(1);
    let mut first = desk(Bench::default(), &[one]);
    first.answered(one, Ok(computed()));
    let kept = first.device().kept.clone();

    let second = desk(Bench { kept, ..Bench::default() }, &[one]);
    assert!(knows(&second, one));
    assert_eq!(second.device().started, [] as [Digest; 0]);
}

/// Poses that cannot be kept are shown all the same.
#[test]
fn a_full_storage_keeps_no_poses_from_being_shown() {
    let one = digest(1);
    let mut desk = desk(Bench { full: true.into(), ..Bench::default() }, &[one]);
    desk.answered(one, Ok(computed()));
    assert!(knows(&desk, one));
    assert!(desk.device().kept.is_empty());
}

/// The record of the organization ends the computation of the same and takes
/// the place of a kept one. Those shown already stay as they are.
#[test]
fn the_record_of_the_organization_goes_first() {
    let (one, two, three) = (digest(1), digest(2), digest(3));
    let mut desk = desk(Bench::default(), &[one, two, three]);
    desk.read(three, &no_rows(), Some(&record()));
    assert!(knows(&desk, three));
    assert_eq!(desk.device().stopped, 0);
    desk.read(one, &no_rows(), Some(&record()));
    assert!(knows(&desk, one));
    assert_eq!(desk.device().stopped, 1);
    assert_eq!(desk.device().started, [one, two]);

    desk.answered(two, Ok(computed()));
    assert_eq!(desk.device().started, [one, two], "a stored record is computed");
    let shown = desk.resting(two);
    assert_eq!(desk.device().kept.len(), 1);
    desk.read(two, &no_rows(), Some(&record()));
    assert!(desk.device().kept.is_empty());
    assert_eq!(desk.resting(two), shown);
}

/// A stored record of another version counts as absent.
#[test]
fn a_record_that_cannot_be_read_is_computed() {
    let one = digest(1);
    let mut desk = Desk::new(Bench::default());
    desk.opened(one);
    desk.read(one, &no_rows(), Some("{}"));
    desk.read(one, &no_rows(), Some("{}"));
    assert_eq!(desk.device().started, [one]);
    assert_eq!(desk.device().stopped, 0);
    desk.answered(one, Ok(computed()));
    desk.read(one, &no_rows(), Some("{}"));
    assert!(knows(&desk, one));
    assert_eq!(desk.device().kept.len(), 1);
}

/// What fails is not tried again, the next one starts, and a stored record
/// still helps.
#[test]
fn a_failed_computation_is_not_repeated() {
    let (one, two) = (digest(1), digest(2));
    let mut desk = desk(Bench::default(), &[one, two]);
    desk.answered(one, Err(refusal("broken")));
    assert_eq!(desk.resting(one), Resting::Failed(refusal("broken")));
    assert_ne!(desk.resting(one), desk.resting(two));
    assert_eq!(desk.device().started, [one, two]);
    desk.closed(one);
    desk.opened(one);
    desk.read(one, &no_rows(), None);
    desk.answered(two, Ok(Computed { record: "{}".to_owned(), ..computed() }));
    assert!(matches!(desk.resting(two), Resting::Failed(_)));
    assert_eq!(desk.device().started, [one, two]);

    desk.read(one, &no_rows(), Some(&record()));
    assert!(knows(&desk, one));
}

/// A device without a worker fails each digest in turn.
#[test]
fn a_worker_that_cannot_start_fails() {
    let (one, two) = (digest(1), digest(2));
    let desk = desk(Bench { refuses: true.into(), ..Bench::default() }, &[one, two]);
    for digest in [one, two] {
        assert_eq!(desk.resting(digest), Resting::Failed(refusal("no worker")));
    }
}

/// A closed step leaves the running computation alone and drops the one that
/// waits. Another open step keeps both.
#[test]
fn a_closed_step_drops_what_waits() {
    let (one, two, three) = (digest(1), digest(2), digest(3));
    let mut desk = desk(Bench::default(), &[one, two, three, three]);
    desk.closed(one);
    desk.closed(two);
    desk.closed(three);
    assert_eq!(desk.device().stopped, 0);
    desk.answered(one, Ok(computed()));
    assert!(knows(&desk, one));
    assert_eq!(desk.device().started, [one, three]);
}

/// Changed drawings stop the computation for the former ones, unless another
/// open step needs it.
#[test]
fn changed_drawings_stop_what_nobody_needs() {
    let (one, two) = (digest(1), digest(2));
    let mut desk = desk(Bench::default(), &[one, one, two]);
    desk.replaced(one);
    assert_eq!(desk.device().stopped, 0);
    desk.replaced(one);
    assert_eq!(desk.device().stopped, 1);
    assert_eq!(desk.device().started, [one, two]);
}

/// A device requests a digest once for an organization, also after a reload,
/// and not at all when it cannot note that it did.
#[test]
fn a_digest_is_requested_once() {
    let (one, two) = (digest(1), digest(2));
    let organization = || OrganizationKey { namespace_id: Uuid::new_v4(), id: Uuid::new_v4() };
    let (here, there) = (organization(), organization());
    let mut first = Desk::new(Bench::default());
    assert!(first.requests(one, here));
    assert!(!first.requests(one, here));
    assert!(first.requests(two, here));
    assert!(first.requests(one, there));

    let kept = first.device().kept.clone();
    let mut second = Desk::new(Bench { kept, ..Bench::default() });
    assert!(!second.requests(one, here));
    let mut full = Desk::new(Bench { full: true.into(), ..Bench::default() });
    assert!(!full.requests(one, here));
}

/// After a logout nothing is known or kept, and nothing runs.
#[test]
fn a_logout_leaves_nothing_on_the_device() {
    let (one, two, three) = (digest(1), digest(2), digest(3));
    let mut device = Bench::default();
    device.kept.insert("another".to_owned(), String::new());
    let mut desk = desk(device, &[one, two, three]);
    desk.answered(one, Ok(computed()));
    desk.forget();
    assert_eq!(desk.resting(one), Resting::Computing);
    assert_eq!(desk.device().kept.keys().collect::<Vec<_>>(), ["another"]);
    assert_eq!(desk.device().stopped, 1);
    desk.answered(two, Ok(computed()));
    assert!(!knows(&desk, two));
    assert_eq!(desk.device().started, [one, two]);
    desk.forget();
    assert_eq!(desk.device().stopped, 1, "a second logout stops what does not run");
}

/// A digest reads as its bytes in hexadecimal, also in the report of a failure.
#[test]
fn a_digest_reads_as_hexadecimal() {
    let text = "0a".repeat(32);
    assert_eq!([digest(10).to_string(), format!("{:?}", digest(10))], [text.clone(), text]);
}

/// A replica holding the drawings of the lab, and its tenant.
fn lab() -> (Replica, Tenant) {
    let mut replica = Replica::new();
    let tenant = replica.deliver(|connection| Ok(Tenant::insert(connection))).expect("The tenant.");
    replica.act_as(Some(tenant.user()));
    (replica, tenant)
}

/// Inserts the models of the lab and returns those for the leaf and those for
/// the insect.
fn models(connection: &mut SqliteConnection, tenant: &Tenant) -> QueryResult<[LabModels; 2]> {
    let ([balls, centrifuge, dispenser, mill, rack, solvent, vial], samples) =
        drawn::lab(tenant, connection)?;
    Ok(samples.map(|sample| {
        LabModels { balls, centrifuge, dispenser, mill, rack, sample, solvent, vial }
    }))
}

/// The replica gives the record of the organization by the digest of the
/// drawings. Without it, a request for the same models is told from others.
#[test]
fn the_replica_gives_the_stored_poses_and_the_open_requests() {
    let (mut replica, tenant) = lab();
    let [plant, insect] =
        replica.write(|connection| models(connection, &tenant)).expect("The models.");
    let organization = tenant.organization();
    let read = |replica: &mut Replica| {
        LabDrawings::read(replica.connection(), organization, plant, &[]).expect("The lab.")
    };
    let before = read(&mut replica);
    assert_eq!((before.stored(), before.is_requested()), (None, false));

    let mut request = |models| {
        let key = DrawingPoseRequestKey { namespace_id: tenant.namespace(), id: Uuid::new_v4() };
        let row = replica
            .write(|connection| PoseRequest { organization, models }.insert(key, connection))
            .expect("The request.");
        assert_eq!(row.key(), key);
        read(&mut replica).is_requested()
    };
    assert!(!request(insect), "a request for another sample counts");
    let other = LabModels { rack: plant.mill, ..plant };
    assert!(!request(other), "a request for another rack counts");
    assert!(request(plant));
    let rows = drawing_pose_requests::table
        .filter(drawing_pose_requests::rack_model_id.eq(plant.rack.id))
        .filter(drawing_pose_requests::sample_model_id.eq(plant.sample.id))
        .select(DrawingPoseRequest::as_select())
        .load(replica.connection())
        .expect("The requests.");
    let [row] = rows.as_slice() else { panic!("{rows:?}") };
    assert_eq!(row.organization_key(), organization);
    assert_eq!(row.vial_model_key(), plant.vial);

    let digest = before.digest();
    replica
        .deliver(|connection| {
            insert_into(drawing_poses::table)
                .values((
                    drawing_poses::organization_namespace_id.eq(organization.namespace_id),
                    drawing_poses::organization_id.eq(organization.id),
                    drawing_poses::inputs_digest.eq(digest.bytes()),
                    drawing_poses::record.eq(record()),
                ))
                .execute(connection)
        })
        .expect("The record arrives.");
    assert_eq!(read(&mut replica).stored(), Some(record().as_str()));
    let insect = LabDrawings::read(replica.connection(), organization, insect, &[]);
    assert_eq!(insect.expect("The lab.").stored(), None);
}

/// A lab with a model that has no drawing has no digest, so nothing is computed
/// for it.
#[test]
fn a_lab_without_a_drawing_is_refused() {
    let (mut replica, tenant) = lab();
    let (plant, bare) = replica
        .write(|connection| {
            let [plant, _] = models(connection, &tenant)?;
            Ok((plant, drawn::insert_model(connection, &tenant, "bare", None, None, &[])?))
        })
        .expect("The models.");
    let lab = LabModels { solvent: bare, ..plant };
    let refused = LabDrawings::read(replica.connection(), tenant.organization(), lab, &[]).err();
    assert!(matches!(refused, Some(SceneError::Build(_))), "{refused:?}");
}

/// The rows give the very poses of the collection. The scenes that come along
/// are those composed on these poses by their own, and a step finds them that
/// reads one more model. Rows that lack what the scenes need give a reason.
#[test]
fn a_worker_computes_the_poses_of_the_rows_it_gets() {
    let (mut replica, tenant) = lab();
    let [plant_models, _] =
        replica.write(|connection| models(connection, &tenant)).expect("The models.");
    let mut rows = |models: LabModels, others: &[_]| {
        let filled: Vec<_> = models.keyed().into_iter().chain(others.iter().copied()).collect();
        Rows::read(replica.connection(), &filled).expect("The rows.")
    };
    let flat = LabModels { vial: plant_models.balls, ..plant_models };
    assert!(compute(&rows(flat, &[]), "here").is_err(), "a ball stands in for the vial");

    let more = Arc::new(rows(plant_models, &[("balance", plant_models.mill)]));
    let found = compute(&rows(plant_models, &[]), "here").expect("The poses.");
    let poses: Arc<Poses> = serde_json::from_str(&found.record).expect("The record.");
    assert!(*poses == plant(), "the poses are not those of the collection");
    let job = |scene| Job::Lab { scene, rows: Arc::clone(&more), poses: Arc::clone(&poses) };
    assert_eq!(found.scenes.len(), LabScene::PLAYED.len());
    for (scene, (digest, text)) in LabScene::PLAYED.into_iter().zip(&found.scenes) {
        assert_eq!(job(scene).digest("here"), *digest, "{scene:?} is not found");
        assert!(job(scene).compose().as_ref() == Ok(text), "{scene:?} is another scene");
    }
    let drop = Job::Lab {
        scene: LabScene::BallsDrop,
        rows: Arc::new(rows(plant_models, &[])),
        poses: Arc::clone(&poses),
    };
    assert_ne!(job(LabScene::BallsDrop).digest("here"), drop.digest("here"));
}

/// The worker answers with the digest of its job, and refuses what is no job.
#[test]
fn an_answer_repeats_the_digest_of_its_job() {
    let one = serde_json::to_string(&digest(1)).expect("The text of a digest.");
    let answer = aps_lab_poses_answer(&format!(
        r#"{{"digest": {one}, "module": "", "rows": {{"filled": [], "texts": [], "materials": []}}}}"#
    ));
    let answer = answer.expect("An answer.");
    assert!(answer.contains(&one) && answer.contains("Refused"), "{answer}");
    assert!(aps_lab_poses_answer("").is_err());
}
