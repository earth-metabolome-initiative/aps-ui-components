//! Which scenes a page looks up, composes and keeps, with a device that answers
//! on command.

use std::{
    cell::Cell,
    sync::{Arc, LazyLock},
};

use aps_animations::scenes::StageScene;
use aps_ui_components::{
    drawings::Rows,
    scenes::{
        Job, Making, SceneDesk, SceneDevice, SceneDigest, SceneEvent, SceneText, StoreError,
        aps_scene_answer,
    },
    worker::JobError,
};

/// A device that notes what it is asked.
#[derive(Default)]
struct Bench {
    /// The scenes it looked for.
    looked: Vec<SceneDigest>,
    /// The scenes it keeps.
    kept: Vec<SceneDigest>,
    /// The scenes it started to compose.
    started: Vec<SceneDigest>,
    /// How many it stopped.
    stopped: usize,
    /// How often it deleted everything.
    cleared: usize,
    /// Whether it refuses to start.
    refuses: Cell<bool>,
}

impl SceneDevice for Bench {
    fn look(&mut self, digest: SceneDigest) {
        self.looked.push(digest);
    }

    fn keep(&mut self, digest: SceneDigest, _: &SceneText) {
        self.kept.push(digest);
    }

    fn clear(&mut self) {
        self.cleared += 1;
    }

    fn start(&mut self, digest: SceneDigest, _: &Job) -> Result<(), JobError> {
        if self.refuses.get() {
            return Err(JobError::Start("none".to_owned()));
        }
        self.started.push(digest);
        Ok(())
    }

    fn stop(&mut self) {
        self.stopped += 1;
    }
}

/// The digest of 32 times `byte`.
fn digest(byte: u8) -> SceneDigest {
    serde_json::from_value(vec![byte; 32].into()).expect("A digest.")
}

/// A scene whose text is `text`.
fn scene(text: &str) -> SceneText {
    serde_json::from_value(text.into()).expect("A text.")
}

/// A job of no models, which the desk only hands on.
static JOB: LazyLock<Job> = LazyLock::new(|| {
    let rows: Rows =
        serde_json::from_str(r#"{"filled": [], "texts": [], "materials": []}"#).expect("The rows.");
    Job::Stage { scene: StageScene::LeafWrap, rows: Arc::new(rows) }
});

/// A desk with an open step for each of `digests`, none of which is kept.
fn desk(digests: &[SceneDigest]) -> SceneDesk<Bench> {
    let mut desk = SceneDesk::new(Bench::default());
    for digest in digests {
        desk.opened(*digest, &JOB);
        desk.heard(SceneEvent::Looked(*digest, None));
    }
    desk
}

/// The step opened last goes first, one that opens again moves to the front,
/// and each scene is composed once.
#[test]
fn the_step_opened_last_goes_first() {
    let [one, two, three, four] = [1, 2, 3, 4].map(digest);
    let mut desk = desk(&[one, two, three, four]);
    desk.opened(two, &JOB);
    desk.opened(one, &JOB);
    for (ends, next) in [(one, two), (two, four), (four, three)] {
        desk.heard(SceneEvent::Composed(ends, Ok(scene("made"))));
        assert_eq!(desk.making(ends), Making::Made(scene("made")));
        assert_eq!(desk.making(next), Making::Pending);
        assert_eq!(desk.device().started.last(), Some(&next));
    }
    desk.heard(SceneEvent::Composed(three, Ok(scene("made"))));
    assert_eq!(desk.device().started, [one, two, four, three]);
    assert_eq!(desk.device().kept, [one, two, four, three]);
    assert_eq!(desk.device().looked, [one, two, three, four]);
}

/// A kept scene is shown without being composed. An answer that comes after
/// the time limit changes nothing.
#[test]
fn a_kept_scene_is_not_composed() {
    let [one, two] = [1, 2].map(digest);
    let mut desk = desk(&[two]);
    desk.opened(one, &JOB);
    desk.opened(one, &JOB);
    assert_eq!(desk.device().looked, [two, one]);
    desk.heard(SceneEvent::Looked(one, Some(scene("kept"))));
    desk.heard(SceneEvent::Looked(one, None));
    assert_eq!(desk.making(one), Making::Made(scene("kept")));
    desk.heard(SceneEvent::Looked(two, Some(scene("late"))));
    assert_eq!(desk.making(two), Making::Pending);
    assert_eq!(desk.device().started, [two]);
    assert_eq!(desk.device().kept, [] as [SceneDigest; 0]);
}

/// A step that closes while the device looks for its scene needs it no more.
#[test]
fn a_step_closed_while_its_scene_is_looked_up_composes_nothing() {
    let [one, two] = [1, 2].map(digest);
    let mut desk = SceneDesk::new(Bench::default());
    for (digest, kept) in [(one, None), (two, Some(scene("kept")))] {
        desk.opened(digest, &JOB);
        desk.closed(digest);
        desk.heard(SceneEvent::Looked(digest, kept));
        assert_eq!(desk.making(digest), Making::Pending);
        desk.opened(digest, &JOB);
    }
    assert_eq!(desk.device().started, [] as [SceneDigest; 0]);
    assert_eq!(desk.device().looked, [one, one, two, two]);
}

/// A scene that fails is not tried again, and the next one starts. It is shown
/// all the same when it comes along with the poses.
#[test]
fn a_failed_scene_is_not_repeated() {
    let [one, two] = [1, 2].map(digest);
    let mut desk = desk(&[one, two]);
    desk.heard(SceneEvent::Composed(one, Err(JobError::Expired)));
    assert_eq!(desk.making(one), Making::Failed(JobError::Expired));
    desk.closed(one);
    desk.opened(one, &JOB);
    assert_eq!(desk.making(one), Making::Failed(JobError::Expired));
    assert_eq!(desk.device().started, [one, two]);
    desk.heard(SceneEvent::CameAlong(one, scene("along")));
    assert_eq!(desk.making(one), Making::Made(scene("along")));
    assert_eq!(desk.device().stopped, 0);
}

/// A device without a worker fails each scene in turn.
#[test]
fn a_worker_that_cannot_start_fails_the_scene() {
    let one = digest(1);
    let mut desk = SceneDesk::new(Bench { refuses: true.into(), ..Bench::default() });
    desk.opened(one, &JOB);
    desk.heard(SceneEvent::Looked(one, None));
    assert_eq!(desk.making(one), Making::Failed(JobError::Start("none".to_owned())));
}

/// A closed step drops the scene that waits and lets the one being composed
/// finish. What the device keeps then leaves the memory.
#[test]
fn a_closed_step_lets_its_scene_finish() {
    let [one, two, three] = [1, 2, 3].map(digest);
    let mut desk = desk(&[one, two, three, three]);
    desk.closed(one);
    desk.closed(two);
    desk.closed(three);
    assert_eq!(desk.device().stopped, 0);
    desk.heard(SceneEvent::Composed(one, Ok(scene("made"))));
    assert_eq!(desk.device().started, [one, three]);
    assert_eq!(desk.making(one), Making::Made(scene("made")));
    desk.heard(SceneEvent::Stored(one, Ok(())));
    assert_eq!(desk.making(one), Making::Pending);
    desk.heard(SceneEvent::Stored(one, Ok(())));
    desk.opened(one, &JOB);
    assert_eq!(desk.device().looked.last(), Some(&one));
}

/// A scene the device refuses stays in memory, one it keeps leaves it with the
/// last step that shows it.
#[test]
fn a_scene_that_is_not_kept_stays_in_memory() {
    let [one, two] = [1, 2].map(digest);
    let mut desk = desk(&[one, two]);
    for (digest, stored) in [(one, Err(StoreError::Absent)), (two, Ok(()))] {
        desk.heard(SceneEvent::Composed(digest, Ok(scene("made"))));
        desk.heard(SceneEvent::Stored(digest, stored));
        assert_eq!(desk.making(digest), Making::Made(scene("made")));
        desk.closed(digest);
    }
    assert_eq!(desk.making(one), Making::Made(scene("made")));
    assert_eq!(desk.making(two), Making::Pending);
}

/// A scene that comes along with the poses takes the place of its own
/// composition, whatever its situation.
#[test]
fn a_scene_that_comes_along_is_not_composed() {
    let [unknown, looking, waiting, composing, made] = [1, 2, 3, 4, 5].map(digest);
    let mut desk = desk(&[made]);
    desk.heard(SceneEvent::Composed(made, Ok(scene("made"))));
    for digest in [composing, waiting] {
        desk.opened(digest, &JOB);
        desk.heard(SceneEvent::Looked(digest, None));
    }
    desk.opened(looking, &JOB);
    for digest in [unknown, looking, waiting] {
        desk.heard(SceneEvent::CameAlong(digest, scene("along")));
        assert_eq!(desk.making(digest), Making::Made(scene("along")));
    }
    assert_eq!(desk.device().stopped, 0);
    desk.heard(SceneEvent::CameAlong(composing, scene("along")));
    assert_eq!(desk.making(composing), Making::Made(scene("along")));
    assert_eq!(desk.device().stopped, 1);
    desk.heard(SceneEvent::CameAlong(made, scene("along")));
    assert_eq!(desk.making(made), Making::Made(scene("made")));

    desk.heard(SceneEvent::Looked(looking, None));
    desk.heard(SceneEvent::Composed(composing, Ok(scene("late"))));
    assert_eq!(desk.making(composing), Making::Made(scene("along")));
    assert_eq!(desk.device().started, [made, composing]);
    assert_eq!(desk.device().kept, [made, unknown, looking, waiting, composing]);
}

/// Changed drawings stop the scene of the former ones, unless another open step
/// shows it.
#[test]
fn changed_drawings_stop_a_scene_nobody_shows() {
    let [one, two] = [1, 2].map(digest);
    let mut desk = desk(&[one, one, two]);
    desk.replaced(one);
    assert_eq!(desk.device().stopped, 0);
    desk.replaced(one);
    assert_eq!(desk.device().stopped, 1);
    assert_eq!(desk.device().started, [one, two]);
    desk.opened(one, &JOB);
    assert_eq!(desk.device().looked.last(), Some(&one), "the stopped scene is not made again");
}

/// After a logout nothing is known or kept, and nothing runs.
#[test]
fn a_logout_forgets_the_scenes() {
    let [one, two, three] = [1, 2, 3].map(digest);
    let mut desk = desk(&[one, two, three]);
    desk.heard(SceneEvent::Composed(one, Ok(scene("made"))));
    desk.forget();
    assert_eq!((desk.device().stopped, desk.device().cleared), (1, 1));
    for digest in [one, two, three] {
        desk.heard(SceneEvent::Looked(digest, Some(scene("late"))));
        desk.heard(SceneEvent::Composed(digest, Ok(scene("late"))));
        desk.heard(SceneEvent::Stored(digest, Ok(())));
        assert_eq!(desk.making(digest), Making::Pending);
    }
    assert_eq!(desk.device().started, [one, three]);
    desk.forget();
    assert_eq!(desk.device().stopped, 1, "a second logout stops what does not run");
}

/// The worker answers with the digest of its order, and refuses what is none.
#[test]
fn an_answer_repeats_the_digest_of_its_order() {
    let one = serde_json::to_string(&digest(1)).expect("The text of a digest.");
    let job = serde_json::to_string(&*JOB).expect("The text of a job.");
    let answer = aps_scene_answer(&format!(r#"{{"digest": {one}, "job": {job}}}"#));
    let answer = answer.expect("An answer.");
    assert!(answer.contains(&one) && answer.contains("Refused"), "{answer}");
    assert!(aps_scene_answer("").is_err());
}

/// A scene is found by its name, its rows and the module that composes it.
#[test]
fn a_scene_is_found_by_all_it_is_composed_from() {
    let Job::Stage { rows, .. } = &*JOB else { panic!("The job is of a stage.") };
    let other: Rows =
        serde_json::from_str(r#"{"filled": [["vial", []]], "texts": [], "materials": []}"#)
            .expect("The rows.");
    let found = JOB.digest("one");
    assert_eq!(found, JOB.clone().digest("one"));
    let scene = Job::Stage { scene: StageScene::TubeScan, rows: Arc::clone(rows) };
    let drawn = Job::Stage { scene: StageScene::LeafWrap, rows: Arc::new(other) };
    for digest in [JOB.digest("two"), scene.digest("one"), drawn.digest("one")] {
        assert_ne!(digest, found);
    }
    assert_eq!(format!("{found:?}"), found.to_string());
    assert_eq!(format!("{:?}", self::scene("made")), "SceneText(4 bytes)");
}
