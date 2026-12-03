//! The cells whose refusal the server judges, each a test the
//! `server_judged_cell!` of the including target marks for its store.

use aps::{assets, procedure_assets, procedures};
use aps_ui_components::run::{Action, Holding, NewAsset, RunError, Situation};
use diesel::{ExpressionMethods, QueryDsl, RunQueryDsl};
use diesel_builders::prelude::*;
use rosetta_utc::TimestampUTC;

use crate::bench::{Bench, PREPARE, refused_by_schema};

/// Declares a test running each named cell, through the including target's
/// `server_judged_cell!`.
macro_rules! tests {
    ($($cell:ident),+ $(,)?) => {
        mod tests {
            $(
                server_judged_cell! {
                    #[test]
                    fn $cell() {
                        super::$cell();
                    }
                }
            )+
        }
    };
}

tests! {
    skipping_a_required_step_needs_a_reason_and_closes_it_for_its_successors,
    completing_a_step_with_an_empty_slot_is_refused_by_the_schema,
    a_closed_step_keeps_its_schedule_and_its_note_stays_editable,
    a_step_inherits_what_its_parent_binds_and_cannot_pick_its_own,
    a_refused_binding_takes_its_produced_asset_back_with_it,
}

fn skipping_a_required_step_needs_a_reason_and_closes_it_for_its_successors() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let (prepare, bake) = (bench.procedure(root, PREPARE), bench.procedure(root, "bake"));
    refused_by_schema(
        bench.act(root, |run, conn| run.skip(prepare, TimestampUTC::now(), None, conn)),
        "without a reason",
    );
    bench
        .act(root, |run, conn| run.skip(prepare, TimestampUTC::now(), Some("no flour"), conn))
        .unwrap();
    let run = bench.run(root);
    assert_eq!(run.situation(prepare), Situation::Skipped);
    assert_eq!(
        run.procedures()[&prepare].get_column_ref::<procedures::note>().as_deref(),
        Some("no flour")
    );
    assert_eq!(run.situation(bake), Situation::Ready);
}

fn completing_a_step_with_an_empty_slot_is_refused_by_the_schema() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let prepare = bench.procedure(root, PREPARE);
    let author = bench.scope.author;
    assert!(matches!(
        bench.act(root, |run, conn| run.complete(prepare, TimestampUTC::now(), conn)),
        Err(RunError::Refused { action: Action::Complete, situation: Situation::Ready })
    ));
    bench
        .act(root, |run, conn| run.start(prepare, TimestampUTC::now(), author.user, conn))
        .unwrap();
    refused_by_schema(
        bench.act(root, |run, conn| run.complete(prepare, TimestampUTC::now(), conn)),
        "below its minimum count",
    );
}

fn a_closed_step_keeps_its_schedule_and_its_note_stays_editable() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let prepare = bench.procedure(root, PREPARE);
    let (author, at) = (bench.scope.author, TimestampUTC::now());
    bench.act(root, |run, conn| run.schedule(prepare, Some(at), Some(author.user), conn)).unwrap();
    assert_eq!(
        bench.run(root).procedures()[&prepare]
            .get_column::<procedures::planned_for>()
            .map(|planned| planned.as_microsecond()),
        Some(at.as_microsecond())
    );
    bench.act(root, |run, conn| run.skip(prepare, at, Some("no flour"), conn)).unwrap();
    assert!(matches!(
        bench.act(root, |run, conn| run.schedule(prepare, None, None, conn)),
        Err(RunError::Refused { action: Action::Schedule, situation: Situation::Skipped })
    ));
    bench.act(root, |run, conn| run.edit_note(prepare, Some("flour ran out"), conn)).unwrap();
    refused_by_schema(
        bench.act(root, |run, conn| run.edit_note(prepare, None, conn)),
        "without a reason",
    );
}

fn a_step_inherits_what_its_parent_binds_and_cannot_pick_its_own() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let prepare = bench.procedure(root, PREPARE);
    let author = bench.scope.author;
    let (root_flour, flour) = bench.slot(root, root, "flour");
    let binding =
        bench.act(root, |run, conn| run.bind(root, root_flour, flour, author, conn)).unwrap();
    let (prepare_flour, _) = bench.slot(root, prepare, "flour");
    assert_eq!(bench.run(root).inheritable(prepare, prepare_flour), Some(vec![binding]));
    refused_by_schema(
        bench.act(root, |run, conn| run.bind(prepare, prepare_flour, flour, author, conn)),
        "must bind the asset its parent binds",
    );
    let inherited = bench
        .act(root, |run, conn| run.inherit(prepare, prepare_flour, binding, author, conn))
        .unwrap();
    let run = bench.run(root);
    let inherited = &run.bindings()[&inherited];
    assert_eq!(
        (
            inherited.get_column::<procedure_assets::parent_procedure_asset_namespace_id>(),
            inherited.get_column::<procedure_assets::parent_procedure_asset_id>(),
        ),
        (Some(binding.namespace_id), Some(binding.id))
    );
    assert!(matches!(
        bench.act(root, |run, conn| run.unbind(binding, conn)),
        Err(RunError::Diesel(_))
    ));
}

fn a_refused_binding_takes_its_produced_asset_back_with_it() {
    let mut bench = Bench::fridge_builder();
    let root = bench.start();
    let author = bench.scope.author;
    let (slot, Holding { model, .. }) = bench.slot(root, root, "fridge");
    let fridge = |name: &str| {
        NewAsset { model, name: name.to_owned(), description: None, values: Vec::new() }
    };
    bench.act(root, |run, conn| run.produce(root, slot, fridge("Fridge 1"), author, conn)).unwrap();
    let run = bench.run(root);
    let refused = bench
        .store
        .write(|conn| Ok(run.produce(root, slot, fridge("Fridge 2"), author, conn)))
        .unwrap();
    assert!(matches!(refused, Err(RunError::Diesel(_))), "got {refused:?}");
    let names: Vec<String> = assets::table
        .filter(assets::model_namespace_id.eq(model.namespace_id))
        .filter(assets::model_id.eq(model.id))
        .select(assets::name)
        .load(bench.store.connection())
        .unwrap();
    assert_eq!(names, ["Fridge 1"]);
}
