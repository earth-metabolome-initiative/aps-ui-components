# aps-ui-components

[![CI](https://github.com/earth-metabolome-initiative/aps-ui-components/actions/workflows/ci.yml/badge.svg)](https://github.com/earth-metabolome-initiative/aps-ui-components/actions/workflows/ci.yml)
[![Codecov](https://codecov.io/gh/earth-metabolome-initiative/aps-ui-components/branch/main/graph/badge.svg)](https://codecov.io/gh/earth-metabolome-initiative/aps-ui-components)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](Cargo.toml)
[![Leptos 0.8](https://img.shields.io/badge/leptos-0.8-orange.svg)](https://leptos.dev)
[![APS](https://img.shields.io/badge/APS-procedure--slot--model-green.svg)](https://github.com/earth-metabolome-initiative/asset-procedure-schema/pull/8)

Leptos components that show a published APS procedure template and follow a run of it. The `components` module draws a template's steps, slots and bindings. The `run` module creates a run whole and derives, for each of its procedures, the situation that decides which actions it offers, leaving every rule to the schema, which refuses a breaking write on the client's replica as on the server.

`RunLauncher` offers the published templates to plan or start a run of, `RunView` draws one level of a run, each step as a card of its situation, and `StepPanel` shows one procedure's slots, parameters, measurements and offered actions, reporting each action to the host as a `StepIntent`. The `dispatch` module gives the steps forming a whole match of a registered pattern, a small DAG of step kinds, to the UI registered with it, which then stands in place of their cards.

The components colour themselves through the semantic tokens of `style/theme.css`, which also defines the `button`, `button-primary`, `field` and `field-label` utilities their controls use, and which the crate declares under `[package.metadata.tailwind]`. An application's Trunk `pre_build` hook runs `cargo xtask tailwind <output>`, as in this repository's `xtask/`, to write a stylesheet importing that theme and pointing Tailwind's `@source` at the components, and imports it after `tailwindcss`.

`EditorMarker` shows who is editing a field as a badge hashed from the editor's uuid, an animal for a user and a tool for an app, on one of the twelve colours `--color-editor-1` to `--color-editor-12`. Those are a default palette, and an application recolours them by redefining the tokens, light and dark, after importing the theme. The icons are [Font Awesome Free](https://fontawesome.com) by Fonticons, Inc., under [CC BY 4.0](https://fontawesome.com/license/free).

```rust
use std::sync::Arc;

use aps_test_utils::{Replica, Tenant};
use aps_ui_components::run::{Author, Run, RunScope, Situation, start};
use procedure_template_visitor::ProcedureTemplateGraph;
use rosetta_utc::TimestampUTC;

let mut replica = Replica::new();
let tenant = replica.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
replica.act_as(Some(tenant.user()));
let graph = Arc::new(
    replica
        .write(|conn| {
            let pizza = tenant.pizza(&["basil"], conn);
            ProcedureTemplateGraph::new(pizza.template(), conn)
        })
        .unwrap(),
);
let scope = RunScope {
    organization: tenant.organization(),
    project: tenant.project(),
    author: Author { user: tenant.user(), namespace: tenant.namespace() },
};
let root = replica
    .write(|conn| Ok(start(&graph, scope, TimestampUTC::now(), conn)))
    .unwrap()
    .unwrap();
let run = Run::load(graph, root, replica.connection()).unwrap();
let ready = run.procedures().keys().filter(|id| run.situation(**id) == Situation::Ready);
assert_eq!(ready.count(), 1);
```
