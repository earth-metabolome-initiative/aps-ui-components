//! Step forms rendered over replica runs.

use std::{collections::BTreeMap, sync::Arc};

use aps::{
    aps_assets::AssetKey,
    aps_procedures::ProcedureKey,
    aps_resources::{AssetModelKey, ProcedureTemplateSlotKey},
    procedure_template_slots,
};
use aps_traits::{ProcedureTemplateNode, SlotRole};
use aps_ui_components::{
    components::{AssetChoice, EditClaim, Editor, StepIntent, StepPanel},
    run::{ColumnValue, Run, plan},
};
use diesel::{SqliteConnection, connection::SimpleConnection};
use diesel_builders::{GetModel, prelude::*};
use leptos::{prelude::*, view};
use procedure_template_visitor::ProcedureTemplateGraph;
use rosetta_utc::TimestampUTC;
use rosetta_uuid::Uuid;

#[expect(dead_code, reason = "the run-model tests use the rest of the bench")]
#[path = "run_model/bench.rs"]
mod bench;

/// The replica holding the run.
use aps_test_utils::Replica as Store;
use bench::{Bench, PREPARE};

/// The replica connection.
type StoreConnection = SqliteConnection;

/// Host rows supplied to the panel.
#[derive(Default)]
struct Rows {
    /// Per-slot choices.
    candidates: BTreeMap<ProcedureTemplateSlotKey, Vec<AssetChoice>>,
    /// Names of bound assets.
    names: BTreeMap<AssetKey, String>,
    /// Model tables used by produced assets.
    model_tables: BTreeMap<AssetModelKey, String>,
    /// Current measurements.
    measurements: Vec<(&'static str, Option<ColumnValue>)>,
    /// Holding and presence claims.
    claims: Vec<EditClaim>,
}

/// Renders one procedure with host rows.
fn render(bench: &Bench, run: Run, procedure: ProcedureKey, rows: Rows) -> String {
    let graph = Arc::clone(&bench.graph);
    let me = Editor::User(bench.scope.author.user);
    Owner::new().with(move || {
        let run = Signal::stored(run);
        let candidates = Signal::stored(rows.candidates);
        let asset_names = Signal::stored(rows.names);
        let model_tables = Signal::stored(rows.model_tables);
        let measurements = Signal::stored(rows.measurements);
        let claims = Signal::stored(rows.claims);
        let on_intent = Callback::new(|_: (ProcedureKey, StepIntent)| ());
        let on_claim = Callback::new(|_: ProcedureKey| ());
        let on_release = Callback::new(|_: ProcedureKey| ());
        view! { <StepPanel graph run procedure candidates asset_names model_tables measurements claims me on_intent on_claim on_release/> }.to_html()
    })
}

/// A template whose root can complete without mandatory data.
fn completable() -> Bench {
    Bench::with(|tenant, conn| {
        let model = tenant.asset_model("Sample", None, conn);
        let template = tenant.procedure_template("Inspect", conn);
        template
            .slot(tenant.namespace(), "sample", &model, SlotRole::Input, 0, None, conn)
            .unwrap();
        template.publish(conn)?;
        ProcedureTemplateGraph::new(&template, conn)
    })
}

/// The actions visible in the panel.
fn assert_actions(html: &str, expected: &[&str]) {
    for action in ["start", "complete", "abort", "retry", "skip", "schedule", "edit-note"] {
        assert_eq!(
            html.contains(&format!("data-action=\"{action}\"")),
            expected.contains(&action),
            "{action} in {html}"
        );
    }
}

#[test]
/// Readiness controls starting while blockers explain the wait.
fn ready_and_blocked_steps_offer_only_their_actions() {
    let mut bench = Bench::new(&["Add basil"]);
    let root = bench.start();
    let ready = bench.procedure(root, PREPARE);
    let blocked = bench.procedure(root, "Add basil");
    let run = bench.run(root);
    let html = render(&bench, run.clone(), ready, Rows::default());
    assert_actions(&html, &["start", "abort", "skip", "schedule", "edit-note"]);
    assert!(html.contains("data-situation=\"ready\""));
    let html = render(&bench, run, blocked, Rows::default());
    assert_actions(&html, &["abort", "skip", "schedule", "edit-note"]);
    assert!(html.contains(&format!("waiting on {PREPARE}")));
}

#[test]
/// Closing a procedure removes actions that mutate its run data.
fn running_and_closed_procedures_offer_only_their_actions() {
    let mut bench = completable();
    let root = bench.start();
    let run = bench.run(root);
    assert_actions(
        &render(&bench, run, root, Rows::default()),
        &["complete", "abort", "schedule", "edit-note"],
    );
    bench.act(root, |run, conn| run.complete(root, TimestampUTC::now(), conn)).unwrap();
    let run = bench.run(root);
    let html = render(&bench, run, root, Rows::default());
    assert_actions(&html, &["edit-note"]);
    assert!(html.contains("data-situation=\"completed\""));
    assert!(html.contains("This procedure is read-only"));
    let root = bench.start();
    bench.act(root, |run, conn| run.abort(root, TimestampUTC::now(), conn)).unwrap();
    let run = bench.run(root);
    assert_actions(&render(&bench, run, root, Rows::default()), &["retry", "edit-note"]);
}

#[test]
/// Notes remain editable after skipping and roots cannot be skipped.
fn a_skipped_step_keeps_note_editing_and_a_planned_root_cannot_skip() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let procedure = bench.procedure(root, PREPARE);
    bench
        .act(root, |run, conn| {
            run.skip(procedure, TimestampUTC::now(), Some("Already prepared"), conn)
        })
        .unwrap();
    let run = bench.run(root);
    let html = render(&bench, run, procedure, Rows::default());
    assert_actions(&html, &["edit-note"]);
    assert!(html.contains("Already prepared"));
    let (graph, scope) = (Arc::clone(&bench.graph), bench.scope);
    let root = bench.write(|conn| plan(&graph, scope, conn)).unwrap();
    let run = bench.run(root);
    assert_actions(
        &render(&bench, run, root, Rows::default()),
        &["start", "abort", "schedule", "edit-note"],
    );
}

#[test]
/// A required step cannot submit a skip without a reason.
fn a_required_planned_step_requests_a_skip_reason() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let procedure = bench.procedure(root, PREPARE);
    let run = bench.run(root);
    let html = render(&bench, run, procedure, Rows::default());
    assert!(html.contains("Reason required to skip this step"), "{html}");
    let input = html.split("name=\"skip-reason\"").nth(1).unwrap().split('>').next().unwrap();
    assert!(input.contains("required"), "{html}");
}

#[test]
/// Candidate lists are isolated by slot.
fn each_picker_lists_only_its_slots_candidates() {
    let mut bench = Bench::new(&[]);
    let root = bench.start();
    let slots = bench.graph.root().slots();
    let first = &slots[0];
    let other = &slots[1];
    let choice = |name: &str, model| {
        AssetChoice {
            key: AssetKey { namespace_id: bench.scope.author.namespace, id: Uuid::new_v4() },
            model,
            name: name.to_owned(),
        }
    };
    let candidates = BTreeMap::from([
        (first.key(), vec![choice("First candidate", first.asset_model_key())]),
        (other.key(), vec![choice("Other candidate", other.asset_model_key())]),
    ]);
    let first_key = first.key();
    let run = bench.run(root);
    let html = render(&bench, run, root, Rows { candidates, ..Rows::default() });
    let slot = html
        .split(&format!("data-slot=\"{}\"", first_key.id))
        .nth(1)
        .unwrap()
        .split("</section>")
        .next()
        .unwrap();
    assert!(slot.contains("First candidate"), "{slot}");
    assert!(!slot.contains("Other candidate"), "{slot}");
}

#[test]
/// A foreign holding claim locks the form and identifies its editor.
fn another_editors_holding_claim_locks_fields_and_names_the_holder() {
    let mut bench = completable();
    let root = bench.start();
    let claim = EditClaim {
        ownable: root,
        column: None,
        editor: Editor::User(Uuid::new_v4()),
        name: "Ada".to_owned(),
        started_at: TimestampUTC::now(),
    };
    let run = bench.run(root);
    let html = render(&bench, run, root, Rows { claims: vec![claim], ..Rows::default() });
    assert!(html.contains("data-claim=\"held\""), "{html}");
    assert!(html.contains("aria-label=\"Ada\""), "{html}");
    assert!(html.contains("disabled"), "{html}");
    let note = html.split("name=\"note\"").nth(1).unwrap().split('>').next().unwrap();
    assert!(note.contains("readonly"), "{html}");
}

#[test]
/// Presence appears beside its named field without holding the form.
fn presence_marks_its_field_without_locking_the_panel() {
    let mut bench = completable();
    let root = bench.start();
    let claim = EditClaim {
        ownable: root,
        column: Some("note".to_owned()),
        editor: Editor::User(Uuid::new_v4()),
        name: "Grace".to_owned(),
        started_at: TimestampUTC::now(),
    };
    let run = bench.run(root);
    let html = render(&bench, run, root, Rows { claims: vec![claim], ..Rows::default() });
    assert!(html.contains("data-claim=\"free\""), "{html}");
    let field = html.split("data-field=\"note\"").nth(1).unwrap().split("</label>").next().unwrap();
    assert!(field.contains("aria-label=\"Grace\""), "{field}");
    assert!(!field.contains("readonly"), "{field}");
}

#[test]
/// Produced assets expose their common and typed required fields.
fn produced_slots_offer_name_description_and_known_typed_columns() {
    let mut bench = Bench::fridge_builder();
    let root = bench.start();
    let slot = &bench.graph.root().slots()[0];
    assert_eq!(slot.get_column::<procedure_template_slots::role_id>(), "produced");
    let model_tables = BTreeMap::from([(slot.asset_model_key(), "container_models".to_owned())]);
    let run = bench.run(root);
    let html = render(&bench, run, root, Rows { model_tables, ..Rows::default() });
    assert!(html.contains("name=\"asset-name\""), "{html}");
    assert!(html.contains("name=\"asset-description\""), "{html}");
    for column in aps::asset_model_shape("container_models").unwrap().required {
        assert!(html.contains(&format!("name=\"{}\"", column.name)), "{html}");
    }
}

/// Encodes a namespaced key for replica fixture statements.
fn pair(namespace: Uuid, identifier: Uuid) -> String {
    format!("x'{}', x'{}'", namespace.simple(), identifier.simple())
}

/// A step that fixes a parameter above its template default.
fn fixed_parameter_bench() -> Bench {
    Bench::with(|tenant, conn| {
        let namespace = tenant.namespace();
        let model = tenant.asset_model("Sample", None, conn);
        let child = tenant.procedure_template("Heat", conn);
        child.slot(namespace, "sample", &model, SlotRole::Input, 0, None, conn).unwrap();
        let child_key = GetModel::<aps::procedure_templates::table>::get_model_ref(&child).key();
        let parameter = Uuid::new_v4();
        let organization = tenant.organization();
        conn.batch_execute(&format!(
            "INSERT INTO procedure_template_parameters
             (namespace_id, id, organization_namespace_id, organization_id,
              procedure_template_namespace_id, procedure_template_id, name, value_kind_id,
              quantity_kind_id, default_number)
             VALUES ({}, {}, {}, 'temperature', 'number', 'temperature', 480.0);",
            pair(namespace, parameter),
            pair(organization.namespace_id, organization.id),
            pair(child_key.namespace_id, child_key.id),
        ))?;
        child.publish(conn)?;
        let parent = tenant.procedure_template("Prepare sample", conn);
        let step = parent.step(namespace, &child, "heat sample", 0, conn).unwrap();
        let step_key = step.key();
        let parent_key = GetModel::<aps::procedure_templates::table>::get_model_ref(&parent).key();
        conn.batch_execute(&format!(
            "INSERT INTO procedure_template_step_parameters
             (step_namespace_id, step_id, parameter_namespace_id, parameter_id,
              parent_template_namespace_id, parent_template_id, child_template_namespace_id,
              child_template_id, value_kind_id, organization_namespace_id, organization_id,
              number_value)
             VALUES ({}, {}, {}, {}, 'number', {}, 500.0);",
            pair(step_key.namespace_id, step_key.id),
            pair(namespace, parameter),
            pair(parent_key.namespace_id, parent_key.id),
            pair(child_key.namespace_id, child_key.id),
            pair(organization.namespace_id, organization.id),
        ))?;
        parent.publish(conn)?;
        ProcedureTemplateGraph::new(&parent, conn)
    })
}

#[test]
/// Step-fixed values take precedence over template defaults.
fn a_parameter_starts_from_the_steps_fixed_value() {
    let mut bench = fixed_parameter_bench();
    let root = bench.start();
    let procedure = bench.procedure(root, "heat sample");
    let run = bench.run(root);
    let html = render(&bench, run, procedure, Rows::default());
    let input = html.split("name=\"temperature\"").nth(1).unwrap().split('>').next().unwrap();
    assert!(input.contains("value=\"500\""), "{html}");
    assert!(!input.contains("value=\"480\""), "{html}");
}

/// A replica holding a typed weighing template and both slot models.
fn weighing_bench() -> Bench {
    Bench::with(|tenant, conn| {
        let namespace = tenant.namespace();
        let organization = tenant.organization();
        let project = tenant.project();
        let sample = tenant.physical_asset_model("Sample", conn);
        let balance = aps::weighing_device_models::table::try_builder()
            .unwrap()
            .set_column::<aps::resources::namespace_id>(namespace)
            .set_column::<aps::resources::id>(Uuid::new_v4())
            .set_column::<aps::resources::organization_namespace_id>(organization.namespace_id)
            .set_column::<aps::resources::organization_id>(organization.id)
            .set_column::<aps::resources::parent_namespace_id>(Some(project.namespace_id))
            .set_column::<aps::resources::parent_id>(Some(project.id))
            .set_column::<aps::resources::created_by_id>(Some(tenant.user()))
            .set_column::<aps::asset_models::organization_namespace_id>(organization.namespace_id)
            .set_column::<aps::asset_models::organization_id>(organization.id)
            .set_column::<aps::asset_models::project_namespace_id>(project.namespace_id)
            .set_column::<aps::asset_models::project_id>(project.id)
            .set_column::<aps::asset_models::table_name_id>("weighing_device_models".to_owned())
            .set_column::<aps::physical_asset_models::organization_namespace_id>(
                organization.namespace_id,
            )
            .set_column::<aps::physical_asset_models::organization_id>(organization.id)
            .set_column::<aps::weighing_device_models::organization_namespace_id>(
                organization.namespace_id,
            )
            .set_column::<aps::weighing_device_models::organization_id>(organization.id)
            .try_set_column::<aps::asset_models::name>("Balance".to_owned())
            .unwrap()
            .insert_nested(conn)
            .unwrap();
        let template = aps::procedure_templates::table::try_builder()
            .unwrap()
            .set_column::<aps::resources::namespace_id>(namespace)
            .set_column::<aps::resources::id>(Uuid::new_v4())
            .set_column::<aps::resources::organization_namespace_id>(organization.namespace_id)
            .set_column::<aps::resources::organization_id>(organization.id)
            .set_column::<aps::resources::parent_namespace_id>(Some(project.namespace_id))
            .set_column::<aps::resources::parent_id>(Some(project.id))
            .set_column::<aps::resources::created_by_id>(Some(tenant.user()))
            .set_column::<aps::procedure_templates::organization_namespace_id>(
                organization.namespace_id,
            )
            .set_column::<aps::procedure_templates::organization_id>(organization.id)
            .set_column::<aps::procedure_templates::project_namespace_id>(project.namespace_id)
            .set_column::<aps::procedure_templates::project_id>(project.id)
            .set_column::<aps::procedure_templates::table_name_id>(
                "weighing_procedure_templates".to_owned(),
            )
            .try_set_column::<aps::procedure_templates::name>("Weigh".to_owned())
            .unwrap()
            .insert_nested(conn)
            .unwrap();
        let weighed = template
            .slot(namespace, "weighed_asset", &sample, SlotRole::Input, 1, Some(1), conn)
            .unwrap();
        let instrument = template
            .slot(namespace, "weighed_with", &balance, SlotRole::Instrument, 1, Some(1), conn)
            .unwrap();
        let template_key =
            GetModel::<aps::procedure_templates::table>::get_model_ref(&template).key();
        let sample_key = GetModel::<aps::asset_models::table>::get_model_ref(&sample).key();
        let balance_key = GetModel::<aps::asset_models::table>::get_model_ref(&balance).key();
        conn.batch_execute(&format!(
            "INSERT INTO weighing_procedure_templates
             (namespace_id, id, organization_namespace_id, organization_id,
              weighed_asset_slot_namespace_id, weighed_asset_slot_id,
              weighed_asset_model_namespace_id, weighed_asset_model_id,
              weighed_with_slot_namespace_id, weighed_with_slot_id,
              weighed_with_model_namespace_id, weighed_with_model_id)
             VALUES ({}, {}, {}, {}, {}, {});",
            pair(template_key.namespace_id, template_key.id),
            pair(organization.namespace_id, organization.id),
            pair(weighed.key().namespace_id, weighed.key().id),
            pair(sample_key.namespace_id, sample_key.id),
            pair(instrument.key().namespace_id, instrument.key().id),
            pair(balance_key.namespace_id, balance_key.id),
        ))?;
        template.publish(conn)?;
        ProcedureTemplateGraph::new(&template, conn)
    })
}

#[test]
/// Typed measurements show one input per column and preserve loaded values.
fn measurements_render_each_shaped_column_with_its_current_value() {
    let mut bench = weighing_bench();
    let root = bench.start();
    bench
        .act(root, |run, conn| {
            run.measure(root, &[("mass_kg", Some(ColumnValue::DoublePrecision(0.125)))], conn)
        })
        .unwrap();
    let run = bench.run(root);
    let measurements = run.measurements(root, bench.store.connection()).unwrap();
    let shape = run.measurement_shape(root).unwrap();
    let html = render(&bench, run, root, Rows { measurements, ..Rows::default() });
    for column in shape.measurements {
        assert_eq!(html.matches(&format!("name=\"{}\"", column.name)).count(), 1, "{html}");
    }
    let input = html.split("name=\"mass_kg\"").nth(1).unwrap().split('>').next().unwrap();
    assert!(input.contains("value=\"0.125\""), "{html}");
    assert!(input.contains("aria-required=\"true\""), "{html}");
    assert!(!input.contains(" required"), "{html}");
}

/// Scheduling starts from the caller's current performer assignment.
#[test]
fn schedule_checkbox_reflects_the_current_performer() {
    let mut bench = completable();
    let (graph, scope) = (Arc::clone(&bench.graph), bench.scope);
    let root = bench.write(|conn| plan(&graph, scope, conn)).unwrap();
    bench.act(root, |run, conn| run.schedule(root, None, Some(scope.author.user), conn)).unwrap();
    let run = bench.run(root);
    let html = render(&bench, run, root, Rows::default());
    let checkbox = html.split("name=\"performer\"").nth(1).unwrap().split('>').next().unwrap();
    assert!(checkbox.contains("checked"), "{html}");
    assert!(html.contains("I perform it"), "{html}");
    bench.act(root, |run, conn| run.schedule(root, None, None, conn)).unwrap();
    let run = bench.run(root);
    let html = render(&bench, run, root, Rows::default());
    let checkbox = html.split("name=\"performer\"").nth(1).unwrap().split('>').next().unwrap();
    assert!(!checkbox.contains("checked"), "{html}");
}
