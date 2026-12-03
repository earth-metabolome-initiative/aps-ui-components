//! The run launcher over the templates of a tenant holding the pizza of
//! `aps-test-utils`, all published, and one draft.

use aps::{ProcedureTemplate, procedure_templates};
use aps_test_utils::{Replica, Tenant};
use aps_ui_components::components::RunLauncher;
use diesel::RunQueryDsl;
use diesel_builders::GetColumnExt;
use leptos::prelude::*;

/// Every template row of a replica holding a pizza with basil and the draft
/// "Draft protocol".
fn templates() -> Vec<ProcedureTemplate> {
    let mut replica = Replica::new();
    let tenant = replica.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
    replica.act_as(Some(tenant.user()));
    replica
        .write(|conn| {
            tenant.pizza(&["Add basil"], conn);
            tenant.procedure_template("Draft protocol", conn);
            Ok(())
        })
        .unwrap();
    procedure_templates::table.load(replica.connection()).unwrap()
}

/// The HTML [`RunLauncher`] renders over `templates`.
fn render(templates: Vec<ProcedureTemplate>) -> String {
    Owner::new().with(|| {
        let templates = Signal::stored(templates);
        let on_launch = Callback::new(|_| ());
        view! { <RunLauncher templates on_launch /> }.to_html()
    })
}

#[test]
fn only_published_templates_are_offered_by_name_each_to_plan_or_start() {
    let templates = templates();
    let draft = templates
        .iter()
        .find(|template| template.get_column_ref::<procedure_templates::name>() == "Draft protocol")
        .unwrap()
        .key();
    let html = render(templates);
    assert!(!html.contains("Draft protocol"), "{html}");
    assert!(!html.contains(&draft.id.to_string()), "{html}");
    let offsets: Vec<usize> = ["Add basil", "Bake pizza", "Make a pizza", "Prepare dough"]
        .iter()
        .map(|name| html.find(&format!(">{name}<")).unwrap_or_else(|| panic!("{name} in {html}")))
        .collect();
    assert!(offsets.is_sorted(), "{html}");
    assert_eq!(html.matches(r#"data-launch="plan""#).count(), 4, "{html}");
    assert_eq!(html.matches(r#"data-launch="start""#).count(), 4, "{html}");
}

#[test]
fn without_a_published_template_the_launcher_says_so() {
    let html = render(Vec::new());
    assert!(html.contains("No published template"), "{html}");
    assert!(!html.contains("data-launch="), "{html}");
}
