# aps-ui-components

[![CI](https://github.com/earth-metabolome-initiative/aps-ui-components/actions/workflows/ci.yml/badge.svg)](https://github.com/earth-metabolome-initiative/aps-ui-components/actions/workflows/ci.yml)
[![Codecov](https://codecov.io/gh/earth-metabolome-initiative/aps-ui-components/branch/main/graph/badge.svg)](https://codecov.io/gh/earth-metabolome-initiative/aps-ui-components)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](Cargo.toml)
[![Leptos 0.8](https://img.shields.io/badge/leptos-0.8-orange.svg)](https://leptos.dev)
[![APS](https://img.shields.io/badge/APS-procedure--slot--model-green.svg)](https://github.com/earth-metabolome-initiative/asset-procedure-schema/pull/8)

Leptos components that show a published APS procedure template. `TemplateGraph` draws its steps, slots and bindings, and `RunLauncher` offers the published templates to plan or start a run of. The `dispatch` module gives the steps forming a whole match of a registered pattern, a small DAG of step kinds, to the UI registered with it.

The components colour themselves through the semantic tokens of `style/theme.css`, which also defines the `button`, `button-primary`, `field` and `field-label` utilities their controls use, and which the crate declares under `[package.metadata.tailwind]`. An application's Trunk `pre_build` hook runs `cargo xtask tailwind <output>`, as in this repository's `xtask/`, to write a stylesheet importing that theme and pointing Tailwind's `@source` at the components, and imports it after `tailwindcss`.

`EditorMarker` shows who is editing a field as a badge hashed from the editor's uuid, an animal for a user and a tool for an app, on one of the twelve colours `--color-editor-1` to `--color-editor-12`. Those are a default palette, and an application recolours them by redefining the tokens, light and dark, after importing the theme. The icons are [Font Awesome Free](https://fontawesome.com) by Fonticons, Inc., under [CC BY 4.0](https://fontawesome.com/license/free).

```rust
use std::sync::Arc;

use aps_test_utils::{Replica, Tenant};
use aps_ui_components::components::SlotList;
use leptos::prelude::*;
use procedure_template_visitor::ProcedureTemplateGraph;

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
let template = graph.root().template().key();
let slots = view! { <SlotList graph template model_names=Arc::default() /> };
assert!(slots.to_html().contains("Produced"));
```
