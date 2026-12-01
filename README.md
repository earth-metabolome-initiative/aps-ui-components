# aps-ui-components

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](Cargo.toml)
[![Leptos 0.8](https://img.shields.io/badge/leptos-0.8-orange.svg)](https://leptos.dev)
[![APS](https://img.shields.io/badge/APS-procedure--slot--model-green.svg)](https://github.com/earth-metabolome-initiative/asset-procedure-schema/pull/8)

Leptos components that show a published APS procedure template and follow a run of it. The `components` module draws a template's steps, slots and bindings. The `run` module creates a run whole and derives, for each of its procedures, the situation that decides which actions it offers, leaving every rule to the schema, which refuses a breaking write on the client's replica as on the server.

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
