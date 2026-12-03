//! A procedure form that reports intents to its host.

use std::{collections::BTreeMap, sync::Arc};

use aps::{
    ProcedureAsset, ProcedureTemplateParameter, ProcedureTemplateSlot,
    aps_assets::{AssetKey, ProcedureAssetKey},
    aps_procedure_template_parameters::ProcedureTemplateParameterKey,
    aps_procedures::ProcedureKey,
    aps_resources::{AssetModelKey, ProcedureTemplateSlotKey},
    procedure_template_parameters, procedure_template_slots, procedure_template_steps,
    procedure_templates, procedures,
};
use diesel_builders::GetColumnExt;
use leptos::{prelude::*, wasm_bindgen::JsCast};
use procedure_like::shape::{ColumnShape, SqlType, Unit};
use procedure_template_visitor::ProcedureTemplateGraph;
use rosetta_utc::TimestampUTC;
use rosetta_uuid::Uuid;
use sqlitegis::{
    diesel::GeographyValue,
    geo::{Geometry, Point},
};

use super::{
    Editor, EditorMarker, count_label,
    situation::{situation_label, situation_style},
};
use crate::run::{Action, ColumnValue, Holding, NewAsset, ParameterValue, Run, keys};

/// An asset the host offers for a slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetChoice {
    /// The tracked asset.
    pub key: AssetKey,
    /// The asset's model.
    pub model: AssetModelKey,
    /// The displayed asset name.
    pub name: String,
}

/// A holding or field-presence claim supplied by the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditClaim {
    /// The procedure whose form is claimed.
    pub ownable: ProcedureKey,
    /// The versioned column, absent for a holding claim.
    pub column: Option<String>,
    /// The caller editing the form.
    pub editor: Editor,
    /// The caller's display name.
    pub name: String,
    /// When the claim began.
    pub started_at: TimestampUTC,
}

/// A user action for the host to apply through the run model.
#[derive(Debug, Clone, PartialEq)]
pub enum StepIntent {
    /// Start a ready procedure.
    Start,
    /// Complete a procedure in progress.
    Complete,
    /// Abort an open procedure.
    Abort,
    /// Plan another attempt of an aborted procedure.
    Retry,
    /// Skip a planned step.
    Skip {
        /// Why the step is skipped.
        reason: Option<String>,
    },
    /// Set the planned time and performer.
    Schedule {
        /// The planned time, absent to clear it.
        planned_for: Option<TimestampUTC>,
        /// The performer, absent to clear the assignment.
        performer: Option<Uuid>,
    },
    /// Bind an asset or an untracked model.
    Bind {
        /// The receiving slot.
        slot: ProcedureTemplateSlotKey,
        /// The selected asset or model.
        holding: Holding,
    },
    /// Inherit a parent binding.
    Inherit {
        /// The receiving slot.
        slot: ProcedureTemplateSlotKey,
        /// The parent's binding.
        binding: ProcedureAssetKey,
    },
    /// Replace the asset held by a binding.
    Rebind {
        /// The existing binding.
        binding: ProcedureAssetKey,
        /// The replacement asset or model.
        holding: Holding,
    },
    /// Remove a binding.
    Unbind {
        /// The binding to remove.
        binding: ProcedureAssetKey,
    },
    /// Create and bind an asset.
    Produce {
        /// The produced slot.
        slot: ProcedureTemplateSlotKey,
        /// The asset to create.
        asset: NewAsset,
    },
    /// Record a parameter.
    Record {
        /// The parameter to record.
        parameter: ProcedureTemplateParameterKey,
        /// The entered value.
        value: ParameterValue,
    },
    /// Clear a recorded parameter.
    Clear {
        /// The parameter to clear.
        parameter: ProcedureTemplateParameterKey,
    },
    /// Set or clear typed measurements.
    Measure {
        /// Values keyed by the generated column names.
        values: Vec<(&'static str, Option<ColumnValue>)>,
    },
    /// Set or clear the procedure's note.
    EditNote {
        /// The note, absent to clear it.
        note: Option<String>,
    },
}

impl StepIntent {
    /// The run-model action that governs this intent.
    #[must_use]
    pub const fn action(&self) -> Action {
        match self {
            Self::Start => Action::Start,
            Self::Complete => Action::Complete,
            Self::Abort => Action::Abort,
            Self::Retry => Action::Retry,
            Self::Skip { .. } => Action::Skip,
            Self::Schedule { .. } => Action::Schedule,
            Self::Bind { .. }
            | Self::Inherit { .. }
            | Self::Rebind { .. }
            | Self::Produce { .. } => Action::Bind,
            Self::Unbind { .. } => Action::Unbind,
            Self::Record { .. } | Self::Clear { .. } | Self::Measure { .. } => Action::Record,
            Self::EditNote { .. } => Action::EditNote,
        }
    }
}

/// Signals and callbacks shared by fields of one procedure.
#[derive(Clone, Copy)]
struct Panel {
    /// The host's current run.
    run: Signal<Run>,
    /// The procedure being shown.
    procedure: ProcedureKey,
    /// The host's live claims.
    claims: Signal<Vec<EditClaim>>,
    /// The current editor.
    me: Editor,
    /// The action callback.
    on_intent: Callback<(ProcedureKey, StepIntent)>,
    /// The most recent input conversion error.
    error: RwSignal<Option<&'static str>>,
}

impl Panel {
    /// Whether a holding claim belongs to another editor.
    fn held(self) -> bool {
        self.claims.with(|claims| {
            claims.iter().any(|claim| {
                claim.ownable == self.procedure && claim.column.is_none() && claim.editor != self.me
            })
        })
    }

    /// Whether this editor holds the form.
    fn mine(self) -> bool {
        !self.held()
            && self.claims.with(|claims| {
                claims.iter().any(|claim| {
                    claim.ownable == self.procedure
                        && claim.column.is_none()
                        && claim.editor == self.me
                })
            })
    }

    /// Whether the run model offers an action on this procedure.
    fn offers(self, action: Action) -> bool {
        self.run.with(|run| run.offers(action, self.procedure))
    }

    /// Whether the action's controls must be disabled.
    fn locked(self, action: Action) -> bool {
        self.held() || !self.offers(action)
    }

    /// Sends an intent only while its situation and claim permit it.
    fn send(self, intent: StepIntent) {
        let allowed = !self.locked(intent.action());
        if allowed {
            self.error.set(None);
            self.on_intent.run((self.procedure, intent));
        }
    }

    /// Delivers valid form input or exposes its conversion error.
    fn submit(self, intent: Result<StepIntent, &'static str>) {
        match intent {
            Ok(intent) => self.send(intent),
            Err(error) => self.error.set(Some(error)),
        }
    }

    /// Shows presence claims beside the column they name.
    fn presence(self, column: String) -> impl IntoView {
        move || {
            self.claims.with(|claims| {
                claims
                    .iter()
                    .filter(|claim| {
                        claim.ownable == self.procedure
                            && claim.column.as_deref() == Some(column.as_str())
                    })
                    .map(claim_marker)
                    .collect_view()
            })
        }
    }
}

/// A field draft that follows host values until edited locally.
#[derive(Clone, Copy)]
struct Draft {
    /// Current host text.
    source: Signal<String>,
    /// Unsent local text.
    edited: RwSignal<Option<String>>,
}

impl Draft {
    /// Creates a draft over live host text.
    fn new(source: Signal<String>) -> Self {
        Self { source, edited: RwSignal::new(None) }
    }

    /// Creates an initially empty draft.
    fn empty() -> Self {
        Self::new(Signal::stored(String::new()))
    }

    /// Reads the draft without discarding unsent input.
    fn text(self) -> String {
        self.edited.get().unwrap_or_else(|| self.source.get())
    }

    /// Replaces the unsent text.
    fn set(self, text: String) {
        self.edited.set(Some(text));
    }
}

/// Shows a procedure's fields and reports actions without writing rows.
#[component]
pub fn StepPanel(
    graph: Arc<ProcedureTemplateGraph>,
    run: Signal<Run>,
    procedure: ProcedureKey,
    candidates: Signal<BTreeMap<ProcedureTemplateSlotKey, Vec<AssetChoice>>>,
    asset_names: Signal<BTreeMap<AssetKey, String>>,
    model_tables: Signal<BTreeMap<AssetModelKey, String>>,
    measurements: Signal<Vec<(&'static str, Option<ColumnValue>)>>,
    claims: Signal<Vec<EditClaim>>,
    me: Editor,
    on_intent: Callback<(ProcedureKey, StepIntent)>,
    on_claim: Callback<ProcedureKey>,
    on_release: Callback<ProcedureKey>,
) -> impl IntoView {
    let panel = Panel { run, procedure, claims, me, on_intent, error: RwSignal::new(None) };
    Effect::new(move |previous: Option<bool>| {
        let open = panel.offers(Action::Record);
        if previous == Some(true) && !open && panel.mine() {
            on_release.run(procedure);
        }
        open
    });
    let template_key =
        run.with_untracked(|run| run.procedures()[&procedure].procedure_template_key());
    let template = graph.template(template_key);
    let parent_key = run.with_untracked(|run| keys::parent_template(&run.procedures()[&procedure]));
    let parent = parent_key.map(|key| graph.template(key));
    let step_key = run.with_untracked(|run| keys::step(&run.procedures()[&procedure]));
    let step = parent.and_then(|parent| {
        parent.task_graph().steps().iter().find(|step| Some(step.step().key()) == step_key)
    });
    let step_name = step.map(|step| step.step().get_column::<procedure_template_steps::name>());
    let description =
        step.and_then(|step| step.step().get_column::<procedure_template_steps::description>());
    let optional =
        step.is_some_and(|step| step.step().get_column::<procedure_template_steps::optional>());
    let name = template.template().get_column::<procedure_templates::name>();
    let instruction = template.template().get_column::<procedure_templates::instruction>();
    let slots = template
        .slots()
        .iter()
        .map(|slot| slot_form(panel, slot, candidates, asset_names, model_tables))
        .collect_view();
    let has_parameters = run.with_untracked(|run| !run.parameters(procedure).is_empty());
    let parameters = run.with_untracked(|run| {
        run.parameters(procedure)
            .iter()
            .map(|parameter| parameter_form(panel, parameter))
            .collect_view()
    });
    let measurement_columns =
        run.with_untracked(|run| run.measurement_shape(procedure).map(|shape| shape.measurements));
    let measurement_form =
        measurement_columns.map(|columns| measurement_form(panel, columns, measurements));
    let state = move || {
        run.with(|run| {
            situation_label(&run.situation(procedure), parent_key.map(|key| graph.template(key)))
        })
    };
    let section = NodeRef::<leptos::html::Section>::new();
    view! {
        <section node_ref=section class=move || run.with(|run| format!("flex flex-col gap-4 rounded border-2 bg-surface p-4 text-text {}", situation_style(&run.situation(procedure)).1))
            data-procedure=procedure.id.to_string()
            data-situation=move || run.with(|run| situation_style(&run.situation(procedure)).0)
            data-claim=move || if panel.held() { "held" } else if panel.mine() { "mine" } else { "free" }
            on:focusin=move |_| { if !panel.held() && !panel.mine() { on_claim.run(procedure); } }
            on:focusout=move |event| {
                let inside = event.related_target().and_then(|target| target.dyn_into::<leptos::web_sys::Node>().ok()).is_some_and(|target| section.get().is_some_and(|section| section.contains(Some(&target))));
                if !inside && panel.mine() { on_release.run(procedure); }
            }
        >
            <header>
                {step_name.map(|name| view! { <h2 class="font-semibold">{name}</h2> })}
                <p class="font-medium">{name}</p>
                {description.map(|description| view! { <p>{description}</p> })}
                {instruction.map(|instruction| view! { <p class="whitespace-pre-wrap">{instruction}</p> })}
                <p>{state}</p>
                {move || panel.claims.with(|claims| claims.iter().filter(|claim| claim.ownable == procedure && claim.column.is_none()).map(claim_marker).collect_view())}
                {move || panel.mine().then(|| view! { <button type="button" class="button" on:click=move |_| on_release.run(procedure)>"Release editing"</button> })}
            </header>
            {move || (!panel.offers(Action::Record)).then(|| view! { <p role="status" class="text-sm text-muted">"This procedure is read-only. Notes remain editable."</p> })}
            {move || panel.error.get().map(|error| view! { <p role="alert" class="text-sm text-situation-aborted">{error}</p> })}
            <div class="flex flex-col gap-4">{slots}</div>
            {has_parameters.then(|| view! { <section class="flex flex-col gap-2"><h3 class="font-semibold">"Parameters"</h3>{parameters}</section> })}
            {measurement_form}
            {actions(panel, optional)}
            {note_form(panel)}
        </section>
    }
}

/// Identifies an editor and when their claim began.
fn claim_marker(claim: &EditClaim) -> impl IntoView + use<> {
    view! { <span data-started-at=claim.started_at.to_string()><EditorMarker editor=claim.editor name=claim.name.clone()/></span> }
}

/// Names a tracked binding or its untracked model.
fn binding_name(binding: &ProcedureAsset, names: Signal<BTreeMap<AssetKey, String>>) -> String {
    keys::bound_asset(binding).map_or_else(
        || format!("Untracked model {}", keys::bound_model(binding).id),
        |asset| {
            names.with(|names| names.get(&asset).cloned()).unwrap_or_else(|| asset.id.to_string())
        },
    )
}

/// Shows a slot's bindings, choices and produced-asset fields.
fn slot_form(
    panel: Panel,
    slot: &ProcedureTemplateSlot,
    candidates: Signal<BTreeMap<ProcedureTemplateSlotKey, Vec<AssetChoice>>>,
    names: Signal<BTreeMap<AssetKey, String>>,
    model_tables: Signal<BTreeMap<AssetModelKey, String>>,
) -> impl IntoView + use<> {
    let key = slot.key();
    let model = slot.asset_model_key();
    let name = slot.get_column::<procedure_template_slots::name>();
    let role = slot.get_column::<procedure_template_slots::role_id>();
    let count = count_label(
        slot.get_column::<procedure_template_slots::minimum_count>(),
        slot.get_column::<procedure_template_slots::maximum_count>(),
    );
    let selection = RwSignal::new(String::new());
    let selected = move || {
        selection.with(|selection| {
            candidates.with(|candidates| {
                selected_holding(selection, candidates.get(&key).map_or(&[], Vec::as_slice))
            })
        })
    };
    let bindings = move || {
        panel.run.with(|run| run.bindings().values().filter(|binding| keys::bound_procedure(binding) == panel.procedure && keys::bound_slot(binding) == key).map(|binding| {
        let binding_key = binding.key();
        let name = binding_name(binding, names);
        view! { <li class="flex flex-wrap items-center gap-2">
            <span class="grow">{name}</span>
            <button type="button" class="button" disabled=move || panel.locked(Action::Unbind) on:click=move |_| panel.send(StepIntent::Unbind { binding: binding_key })>"Unbind"</button>
            <button type="button" class="button" disabled=move || panel.locked(Action::Bind) || selected().is_none() on:click=move |_| { if let Some(holding) = selected() { panel.send(StepIntent::Rebind { binding: binding_key, holding }); } }>"Rebind to selection"</button>
        </li> }
    }).collect_view())
    };
    let inherited = move || {
        panel.run.with(|run| run.inheritable(panel.procedure, key).unwrap_or_default().into_iter().map(|binding| {
        let name = binding_name(&run.bindings()[&binding], names);
        view! { <li class="flex flex-wrap items-center gap-2"><span class="grow">{name}</span><button type="button" class="button" disabled=move || panel.locked(Action::Bind) on:click=move |_| panel.send(StepIntent::Inherit { slot: key, binding })>"Inherit"</button></li> }
    }).collect_view())
    };
    let options = move || {
        candidates.with(|candidates| candidates.get(&key).into_iter().flatten().map(|choice| view! { <option value=asset_option(choice.key)>{choice.name.clone()}</option> }).collect_view())
    };
    let production = (role == "produced").then(|| produce_form(panel, key, model, model_tables));
    let role_label = role.clone();
    view! {
        <section data-slot=key.id.to_string() data-role=role class="flex flex-col gap-2 rounded border border-border p-2">
            <header><h3 class="font-semibold">{name}</h3><p class="text-sm text-muted">{role_label}" · "{count}</p></header>
            <ul class="flex flex-col gap-1">{bindings}</ul>
            <div class="flex flex-wrap items-end gap-2">
                <label class="field-label grow">"Asset"
                    <select class="field" disabled=move || panel.locked(Action::Bind) on:change=move |event| selection.set(event_target_value(&event))>
                        <option value="">"Choose an asset"</option>{options}
                    </select>
                </label>
                <button type="button" class="button-primary" disabled=move || panel.locked(Action::Bind) || selected().is_none() on:click=move |_| { if let Some(holding) = selected() { panel.send(StepIntent::Bind { slot: key, holding }); } }>"Bind"</button>
                <button type="button" class="button" disabled=move || panel.locked(Action::Bind) on:click=move |_| panel.send(StepIntent::Bind { slot: key, holding: Holding { model, asset: None } })>"Bind untracked model"</button>
            </div>
            <ul class="flex flex-col gap-1">{inherited}</ul>
            {production}
        </section>
    }
}

/// Offers creation of an asset with the model's required columns.
fn produce_form(
    panel: Panel,
    slot: ProcedureTemplateSlotKey,
    model: AssetModelKey,
    tables: Signal<BTreeMap<AssetModelKey, String>>,
) -> impl IntoView {
    let name = Draft::empty();
    let description = Draft::empty();
    let drafts = RwSignal::new(BTreeMap::<&'static str, String>::new());
    let columns = move || {
        tables.with(|tables| {
            tables
                .get(&model)
                .and_then(|table| aps::asset_model_shape(table))
                .map_or(&[][..], |shape| shape.required)
        })
    };
    let fields = move || {
        columns()
            .iter()
            .map(|column| {
                let column = *column;
                let text = Signal::derive(move || {
                    drafts.with(|drafts| drafts.get(column.name).cloned().unwrap_or_default())
                });
                typed_input(
                    panel,
                    Action::Bind,
                    column,
                    column.required,
                    text,
                    Callback::new(move |text| {
                        drafts.update(|drafts| {
                            drafts.insert(column.name, text);
                        });
                    }),
                )
            })
            .collect_view()
    };
    view! {
        <form class="flex flex-col gap-2 border-t border-border pt-2" on:submit=move |event| { event.prevent_default(); panel.submit(drafts.with_untracked(|drafts| produced_values(columns(), drafts)).map(|values| StepIntent::Produce { slot, asset: NewAsset { model, name: name.text(), description: nonempty(description.text()), values } })); }>
            <label class="field-label">"Asset name"<input name="asset-name" class="field" required readonly=move || panel.locked(Action::Bind) value=move || name.text() prop:value=move || name.text() on:input=move |event| name.set(event_target_value(&event))/></label>
            <label class="field-label">"Description"<textarea name="asset-description" class="field" readonly=move || panel.locked(Action::Bind) prop:value=move || description.text() on:input=move |event| description.set(event_target_value(&event))>{move || description.text()}</textarea></label>
            {fields}
            <button type="submit" class="button-primary self-start" disabled=move || panel.locked(Action::Bind)>"Produce"</button>
        </form>
    }
}

/// Shows a parameter with its recorded, fixed or default value.
fn parameter_form(panel: Panel, parameter: &ProcedureTemplateParameter) -> impl IntoView + use<> {
    let key = parameter.key();
    let name = parameter.get_column::<procedure_template_parameters::name>();
    let kind = parameter.get_column::<procedure_template_parameters::value_kind_id>();
    let required = parameter.get_column::<procedure_template_parameters::required>();
    let text = Draft::new(Signal::derive(move || {
        panel.run.with(|run| {
            run.starting_value(panel.procedure, key).map_or_else(String::new, |value| {
                match value {
                    ParameterValue::Number(number) => number.to_string(),
                    ParameterValue::Text(text) => text,
                    ParameterValue::Boolean(boolean) => boolean.to_string(),
                }
            })
        })
    }));
    let input = if kind == "boolean" {
        view! { <select name=name.clone() class="field" required=required disabled=move || panel.locked(Action::Record) prop:value=move || text.text() on:change=move |event| text.set(event_target_value(&event))>
            <option value="" selected=move || text.text().is_empty()>"Choose a value"</option>
            <option value="true" selected=move || text.text() == "true">"True"</option>
            <option value="false" selected=move || text.text() == "false">"False"</option>
        </select> }.into_any()
    } else {
        let input_type = if kind == "number" { "number" } else { "text" };
        view! { <input name=name.clone() class="field" type=input_type step="any" required=required readonly=move || panel.locked(Action::Record) value=move || text.text() prop:value=move || text.text() on:input=move |event| text.set(event_target_value(&event))/> }.into_any()
    };
    let field_name = name.clone();
    let presence = panel.presence(name.clone());
    view! {
        <form data-parameter=key.id.to_string() class="flex flex-wrap items-end gap-2" on:submit=move |event| { event.prevent_default(); panel.submit(parameter_value(&kind, &text.text()).map(|value| StepIntent::Record { parameter: key, value }).ok_or("Enter a value of the parameter's type")); }>
            <label data-field=field_name class="field-label grow">{name}{input}{presence}</label>
            <button type="submit" class="button-primary" disabled=move || panel.locked(Action::Record)>"Record"</button>
            <button type="button" class="button" disabled=move || panel.locked(Action::Record) || panel.run.with(|run| run.recorded(panel.procedure, key).is_none()) on:click=move |_| panel.send(StepIntent::Clear { parameter: key })>"Clear"</button>
        </form>
    }
}

/// Shows every generated measurement column.
fn measurement_form(
    panel: Panel,
    columns: &'static [ColumnShape],
    measurements: Signal<Vec<(&'static str, Option<ColumnValue>)>>,
) -> impl IntoView {
    let fields = columns
        .iter()
        .map(|column| {
            let column = *column;
            let draft = Draft::new(Signal::derive(move || {
                measurements.with(|values| {
                    values
                        .iter()
                        .find(|(name, _)| *name == column.name)
                        .and_then(|(_, value)| value.as_ref())
                        .map_or_else(String::new, column_text)
                })
            }));
            (column, draft)
        })
        .collect::<Vec<_>>();
    let inputs = fields
        .iter()
        .map(|(column, draft)| {
            let draft = *draft;
            typed_input(
                panel,
                Action::Record,
                *column,
                false,
                Signal::derive(move || draft.text()),
                Callback::new(move |text| draft.set(text)),
            )
        })
        .collect_view();
    view! {
        <form data-section="measurements" class="flex flex-col gap-2" on:submit=move |event| { event.prevent_default(); panel.submit(measurement_values(fields.iter().map(|(column, draft)| (column, draft.text()))).map(|values| StepIntent::Measure { values })); }>
            <h3 class="font-semibold">"Measurements"</h3>{inputs}
            <button type="submit" class="button-primary self-start" disabled=move || panel.locked(Action::Record)>"Save measurements"</button>
        </form>
    }
}

/// Renders a generated column using the same conversion for assets and
/// measurements.
fn typed_input(
    panel: Panel,
    action: Action,
    column: ColumnShape,
    required: bool,
    text: Signal<String>,
    on_input: Callback<String>,
) -> impl IntoView {
    let input_type = match column.sql_type {
        SqlType::DoublePrecision | SqlType::SmallInt => "number",
        SqlType::GeographyPoint | SqlType::Uuid => "text",
    };
    let step = if column.sql_type == SqlType::SmallInt { "1" } else { "any" };
    let hint = (column.sql_type == SqlType::GeographyPoint).then_some("longitude, latitude");
    view! {
        <label data-field=column.name class="field-label">
            <span>{column.label}{column.unit.map(unit_label)}</span>
            <input name=column.name class="field" type=input_type step=step placeholder=hint required=required aria-required=if column.required { "true" } else { "false" } readonly=move || panel.locked(action) value=move || text.get() prop:value=move || text.get() on:input=move |event| on_input.run(event_target_value(&event))/>
            {panel.presence(column.name.to_owned())}
        </label>
    }
}

/// Converts text according to a generated column's type.
fn parse_column(column: &ColumnShape, text: &str) -> Result<Option<ColumnValue>, &'static str> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let value = match column.sql_type {
        SqlType::DoublePrecision => {
            text.parse::<f64>()
                .ok()
                .filter(|number| number.is_finite())
                .map(ColumnValue::DoublePrecision)
        }
        SqlType::SmallInt => text.parse().ok().map(ColumnValue::SmallInt),
        SqlType::Uuid => text.parse().ok().map(ColumnValue::Uuid),
        SqlType::GeographyPoint => {
            text.split_once(',').and_then(|(longitude, latitude)| {
                let longitude = longitude.trim().parse::<f64>().ok()?;
                let latitude = latitude.trim().parse::<f64>().ok()?;
                ((-180.0..=180.0).contains(&longitude) && (-90.0..=90.0).contains(&latitude)).then(
                    || {
                        ColumnValue::GeographyPoint(GeographyValue(Geometry::Point(Point::new(
                            longitude, latitude,
                        ))))
                    },
                )
            })
        }
    };
    value.map(Some).ok_or("Enter a value matching the field's type")
}

/// Formats a typed value for an editable field.
fn column_text(value: &ColumnValue) -> String {
    match value {
        ColumnValue::DoublePrecision(number) => number.to_string(),
        ColumnValue::SmallInt(number) => number.to_string(),
        ColumnValue::Uuid(identifier) => identifier.to_string(),
        ColumnValue::GeographyPoint(point) => {
            match &point.0 {
                Geometry::Point(point) => format!("{}, {}", point.x(), point.y()),
                _ => unreachable!("a geography point column holds a point"),
            }
        }
    }
}

/// Formats the generated unit for a field label.
const fn unit_label(unit: Unit) -> &'static str {
    match unit {
        Unit::Kilogram => " kg",
        Unit::Liter => " L",
        Unit::Kelvin => " K",
        Unit::Second => " s",
        Unit::Pascal => " Pa",
        Unit::Hertz => " Hz",
        Unit::RevolutionsPerMinute => " rpm",
        Unit::Percentage => " %",
        Unit::Count => " count",
    }
}

/// Offers lifecycle actions in the situations that admit them.
fn actions(panel: Panel, optional: bool) -> impl IntoView {
    let reason = Draft::empty();
    let schedule = Draft::new(Signal::derive(move || {
        panel.run.with(|run| {
            run.procedures()[&panel.procedure]
                .get_column::<procedures::planned_for>()
                .map_or_else(String::new, |time| time.to_string())
        })
    }));
    let user = match panel.me {
        Editor::User(user) | Editor::Delegated { user, .. } => Some(user),
        Editor::App(_) => None,
    };
    let current_performer = move || {
        panel.run.with(|run| {
            run.procedures()[&panel.procedure].get_column::<procedures::performed_by_id>()
        })
    };
    let performing = RwSignal::new(None::<bool>);
    let checked =
        move || performing.get().unwrap_or_else(|| user.is_some() && current_performer() == user);
    let lifecycle = move || {
        [
            ("start", "Start", "button-primary", StepIntent::Start),
            ("complete", "Complete", "button-primary", StepIntent::Complete),
            ("abort", "Abort", "button", StepIntent::Abort),
            ("retry", "Retry", "button-primary", StepIntent::Retry),
        ].into_iter().filter(|(_, _, _, intent)| panel.offers(intent.action()))
            .map(|(action, label, class, intent)| {
                let permission = intent.action();
                view! { <button type="button" class=class data-action=action disabled=move || panel.locked(permission) on:click=move |_| panel.send(intent.clone())>{label}</button> }
            }).collect_view()
    };
    view! {
        <div class="flex flex-col gap-3">
            <div class="flex flex-wrap gap-2">{lifecycle}</div>
            {move || panel.offers(Action::Skip).then(|| view! {
                <form class="flex flex-wrap items-end gap-2" on:submit=move |event| { event.prevent_default(); panel.send(StepIntent::Skip { reason: nonempty(reason.text()) }); }>
                    <label class="field-label grow">{if optional { "Skip reason" } else { "Reason required to skip this step" }}
                        <input name="skip-reason" class="field" required=!optional readonly=move || panel.locked(Action::Skip) value=move || reason.text() prop:value=move || reason.text() on:input=move |event| reason.set(event_target_value(&event))/>
                    </label>
                    <button type="submit" class="button" data-action="skip" disabled=move || panel.locked(Action::Skip)>"Skip"</button>
                </form>
            })}
            {move || panel.offers(Action::Schedule).then(|| view! {
                <form class="flex flex-wrap items-end gap-2" on:submit=move |event| { event.prevent_default(); panel.submit(schedule_intent(schedule.text(), checked(), user, current_performer())); }>
                    <label data-field="planned_for" class="field-label grow">"Planned for (UTC)"
                        <input name="planned_for" class="field" readonly=move || panel.locked(Action::Schedule) value=move || schedule.text() prop:value=move || schedule.text() on:input=move |event| schedule.set(event_target_value(&event))/>
                        {panel.presence("planned_for".to_owned())}
                    </label>
                    {user.map(|_| view! {
                        <label data-field="performed_by_id" class="flex items-center gap-2 py-1 text-sm">
                            <input name="performer" type="checkbox" class="accent-accent" checked=checked prop:checked=checked disabled=move || panel.locked(Action::Schedule) on:change=move |event| performing.set(Some(event_target_checked(&event)))/>
                            "I perform it"
                            {panel.presence("performed_by_id".to_owned())}
                        </label>
                    })}
                    <button type="submit" class="button" data-action="schedule" disabled=move || panel.locked(Action::Schedule)>"Schedule"</button>
                </form>
            })}
        </div>
    }
}

/// Keeps note editing available after a procedure closes.
fn note_form(panel: Panel) -> impl IntoView {
    let note = Draft::new(Signal::derive(move || {
        panel.run.with(|run| {
            run.procedures()[&panel.procedure].get_column::<procedures::note>().unwrap_or_default()
        })
    }));
    view! {
        <form class="flex flex-col gap-2" on:submit=move |event| { event.prevent_default(); panel.send(StepIntent::EditNote { note: nonempty(note.text()) }); }>
            <label data-field="note" class="field-label">"Note"
                <textarea name="note" class="field" readonly=move || panel.locked(Action::EditNote) prop:value=move || note.text() on:input=move |event| note.set(event_target_value(&event))>{move || note.text()}</textarea>
                {panel.presence("note".to_owned())}
            </label>
            <button type="submit" class="button self-start" data-action="edit-note" disabled=move || panel.locked(Action::EditNote)>"Save note"</button>
        </form>
    }
}

/// Converts an empty optional field to an absent value.
fn nonempty(text: String) -> Option<String> {
    (!text.trim().is_empty()).then_some(text)
}

/// Keeps candidate identifiers distinct across namespaces.
fn asset_option(asset: AssetKey) -> String {
    format!("{}/{}", asset.namespace_id, asset.id)
}

/// Converts a parameter draft according to its declared kind.
fn parameter_value(kind: &str, text: &str) -> Option<ParameterValue> {
    match kind {
        "number" => {
            text.parse::<f64>().ok().filter(|number| number.is_finite()).map(ParameterValue::Number)
        }
        "boolean" => text.parse().ok().map(ParameterValue::Boolean),
        _ => Some(ParameterValue::Text(text.to_owned())),
    }
}

/// Requires a valid value for every column needed to create an asset.
fn produced_values(
    columns: &[ColumnShape],
    drafts: &BTreeMap<&'static str, String>,
) -> Result<Vec<(&'static str, ColumnValue)>, &'static str> {
    columns
        .iter()
        .map(|column| {
            let text = drafts.get(column.name).map_or("", String::as_str);
            parse_column(column, text)?
                .map(|value| (column.name, value))
                .ok_or("Fill every required asset field")
        })
        .collect()
}

/// Converts measurement drafts while retaining explicit clears.
fn measurement_values<'column>(
    fields: impl IntoIterator<Item = (&'column ColumnShape, String)>,
) -> Result<Vec<(&'static str, Option<ColumnValue>)>, &'static str> {
    fields
        .into_iter()
        .map(|(column, text)| parse_column(column, &text).map(|value| (column.name, value)))
        .collect()
}

/// Converts a planned time and caller-specific performer choice into an intent.
fn schedule_intent(
    text: String,
    checked: bool,
    user: Option<Uuid>,
    current_performer: Option<Uuid>,
) -> Result<StepIntent, &'static str> {
    let planned_for = nonempty(text)
        .map(|text| text.parse::<TimestampUTC>().map_err(|_| "Enter a UTC timestamp"))
        .transpose()?;
    let performer = user.map_or(current_performer, |user| checked.then_some(user));
    Ok(StepIntent::Schedule { planned_for, performer })
}

/// Resolves a namespaced selection only among the slot's current candidates.
fn selected_holding(selection: &str, candidates: &[AssetChoice]) -> Option<Holding> {
    let (namespace, identifier) = selection.split_once('/')?;
    let selected = AssetKey { namespace_id: namespace.parse().ok()?, id: identifier.parse().ok()? };
    candidates
        .iter()
        .find(|choice| choice.key == selected)
        .map(|choice| Holding { model: choice.model, asset: Some(choice.key) })
}

#[cfg(test)]
mod tests {
    use aps_test_utils::{Replica, Tenant};

    use super::*;
    use crate::run::{Author, RunScope, start};

    /// Loads a run whose first child is ready and whose root is in progress.
    fn run_fixture()
    -> (Replica, Arc<ProcedureTemplateGraph>, Run, ProcedureKey, ProcedureKey, Author) {
        let mut store = Replica::new();
        let tenant = store.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
        store.act_as(Some(tenant.user()));
        let graph = store
            .write(|conn| {
                let pizza = tenant.pizza(&[], conn);
                ProcedureTemplateGraph::new(pizza.template(), conn)
            })
            .unwrap();
        let graph = Arc::new(graph);
        let author = Author { user: tenant.user(), namespace: tenant.namespace() };
        let scope =
            RunScope { organization: tenant.organization(), project: tenant.project(), author };
        let root = store
            .write(|conn| Ok(start(&graph, scope, TimestampUTC::now(), conn).unwrap()))
            .unwrap();
        let run = Run::load(Arc::clone(&graph), root, store.connection()).unwrap();
        let child = run
            .procedures()
            .keys()
            .copied()
            .find(|key| *key != root && run.offers(Action::Start, *key))
            .unwrap();
        (store, graph, run, root, child, author)
    }

    /// Holding claims and live situations gate every intent before host
    /// delivery.
    #[test]
    fn sends_only_offered_intents_while_the_procedure_is_not_held() {
        let (mut store, graph, ready, root, child, author) = run_fixture();
        let slot = &graph.template(ready.procedures()[&child].procedure_template_key()).slots()[0];
        let holding = Holding { model: slot.asset_model_key(), asset: None };
        let parent_slot = &graph.root().slots()[0];
        let parent_holding = Holding { model: parent_slot.asset_model_key(), asset: None };
        let binding = store
            .write(|conn| {
                Ok(ready.bind(root, parent_slot.key(), parent_holding, author, conn).unwrap())
            })
            .unwrap();
        store
            .write(|conn| {
                ready.abort(child, TimestampUTC::now(), conn).unwrap();
                Ok(())
            })
            .unwrap();
        let aborted = Run::load(Arc::clone(&graph), root, store.connection()).unwrap();
        let parameter =
            ProcedureTemplateParameterKey { namespace_id: author.namespace, id: Uuid::new_v4() };
        let intents = vec![
            StepIntent::Start,
            StepIntent::Skip { reason: Some("Already prepared".to_owned()) },
            StepIntent::Schedule {
                planned_for: Some(TimestampUTC::now()),
                performer: Some(author.user),
            },
            StepIntent::Bind { slot: slot.key(), holding },
            StepIntent::Inherit { slot: slot.key(), binding },
            StepIntent::Rebind { binding, holding },
            StepIntent::Unbind { binding },
            StepIntent::Produce {
                slot: slot.key(),
                asset: NewAsset {
                    model: holding.model,
                    name: "Sample".to_owned(),
                    description: Some("Fresh".to_owned()),
                    values: Vec::new(),
                },
            },
            StepIntent::Record { parameter, value: ParameterValue::Text("Observed".to_owned()) },
            StepIntent::Clear { parameter },
            StepIntent::Measure {
                values: vec![("mass_kg", Some(ColumnValue::DoublePrecision(0.5)))],
            },
            StepIntent::EditNote { note: Some("Ready".to_owned()) },
        ];
        Owner::new().with(|| {
            let current = RwSignal::new(ready);
            let claims = RwSignal::new(Vec::new());
            let delivered = RwSignal::new(Vec::new());
            let panel = Panel {
                run: current.into(),
                procedure: child,
                claims: claims.into(),
                me: Editor::User(author.user),
                on_intent: Callback::new(move |intent| {
                    delivered.update(|delivered| delivered.push(intent));
                }),
                error: RwSignal::new(Some("Previous refusal")),
            };
            panel.submit(Err("Invalid form input"));
            assert_eq!(panel.error.get(), Some("Invalid form input"));
            assert!(delivered.with(Vec::is_empty));
            for intent in &intents {
                assert_claim_gates(panel, claims, delivered, intent);
            }
            assert_claim_gates(
                Panel { procedure: root, ..panel },
                claims,
                delivered,
                &StepIntent::Complete,
            );
            current.set(aborted);
            for intent in &intents {
                if matches!(intent, StepIntent::EditNote { .. }) {
                    continue;
                }
                panel.send(intent.clone());
                assert!(delivered.with(Vec::is_empty), "{intent:?}");
            }
            assert_claim_gates(panel, claims, delivered, &StepIntent::Retry);
            panel.send(StepIntent::Complete);
            assert!(delivered.with(Vec::is_empty));
        });
    }

    /// A foreign claim prevents an otherwise offered action without losing the
    /// error.
    fn assert_claim_gates(
        panel: Panel,
        claims: RwSignal<Vec<EditClaim>>,
        delivered: RwSignal<Vec<(ProcedureKey, StepIntent)>>,
        intent: &StepIntent,
    ) {
        claims.set(vec![EditClaim {
            ownable: panel.procedure,
            column: None,
            editor: Editor::App(Uuid::new_v4()),
            name: "Another editor".to_owned(),
            started_at: TimestampUTC::now(),
        }]);
        panel.error.set(Some("Previous refusal"));
        panel.send(intent.clone());
        assert!(delivered.with(Vec::is_empty), "{intent:?}");
        assert_eq!(panel.error.get(), Some("Previous refusal"));
        claims.set(Vec::new());
        panel.submit(Ok(intent.clone()));
        assert_eq!(delivered.get(), vec![(panel.procedure, intent.clone())]);
        assert_eq!(panel.error.get(), None);
        delivered.set(Vec::new());
    }

    /// Local input survives host updates while untouched drafts follow them.
    #[test]
    fn draft_follows_the_host_until_edited() {
        Owner::new().with(|| {
            let host = RwSignal::new("Initial".to_owned());
            let draft = Draft::new(host.into());
            assert_eq!(draft.text(), "Initial");
            host.set("Remote edit".to_owned());
            assert_eq!(draft.text(), "Remote edit");
            draft.set("Unsent input".to_owned());
            host.set("Later remote edit".to_owned());
            assert_eq!(draft.text(), "Unsent input");
            draft.set(String::new());
            assert_eq!(draft.text(), "");
        });
    }

    /// Typed fields reject invalid input and preserve values across display and
    /// parsing.
    #[test]
    fn typed_values_parse_and_round_trip_without_accepting_invalid_input() {
        let identifier = Uuid::new_v4();
        let cases = [
            (
                SqlType::DoublePrecision,
                "1.25".to_owned(),
                ColumnValue::DoublePrecision(1.25),
                vec!["NaN", "inf", "not a number"],
            ),
            (
                SqlType::SmallInt,
                "-32768".to_owned(),
                ColumnValue::SmallInt(i16::MIN),
                vec!["32768", "1.5"],
            ),
            (
                SqlType::Uuid,
                identifier.to_string(),
                ColumnValue::Uuid(identifier),
                vec!["malformed"],
            ),
            (
                SqlType::GeographyPoint,
                "13.4, 52.5".to_owned(),
                ColumnValue::GeographyPoint(GeographyValue(Geometry::Point(Point::new(
                    13.4, 52.5,
                )))),
                vec!["181, 0", "0, -91", "NaN, 0", "west, 0", "0, north", "13.4"],
            ),
        ];
        for (sql_type, text, value, invalid) in cases {
            let column = ColumnShape {
                name: "value",
                label: "Value",
                sql_type,
                unit: None,
                required: false,
            };
            assert_eq!(parse_column(&column, "  "), Ok(None));
            assert_eq!(parse_column(&column, &text), Ok(Some(value.clone())));
            assert_eq!(parse_column(&column, &column_text(&value)), Ok(Some(value)));
            for text in invalid {
                assert!(parse_column(&column, text).is_err(), "{sql_type:?} accepted {text}");
            }
        }
    }

    /// Every generated unit has a readable suffix.
    #[test]
    fn unit_suffixes_name_the_measurement_units() {
        for (unit, suffix) in [
            (Unit::Kilogram, " kg"),
            (Unit::Liter, " L"),
            (Unit::Kelvin, " K"),
            (Unit::Second, " s"),
            (Unit::Pascal, " Pa"),
            (Unit::Hertz, " Hz"),
            (Unit::RevolutionsPerMinute, " rpm"),
            (Unit::Percentage, " %"),
            (Unit::Count, " count"),
        ] {
            assert_eq!(unit_label(unit), suffix);
        }
    }

    /// Parameter conversion preserves text and rejects invalid numeric and
    /// boolean input.
    #[test]
    fn parameter_inputs_keep_their_declared_types() {
        assert_eq!(parameter_value("number", "1.25"), Some(ParameterValue::Number(1.25)));
        for invalid in ["NaN", "inf", "garbage"] {
            assert_eq!(parameter_value("number", invalid), None);
        }
        assert_eq!(parameter_value("boolean", "true"), Some(ParameterValue::Boolean(true)));
        assert_eq!(parameter_value("boolean", "false"), Some(ParameterValue::Boolean(false)));
        assert_eq!(parameter_value("boolean", "yes"), None);
        assert_eq!(
            parameter_value("text", "  observed  "),
            Some(ParameterValue::Text("  observed  ".to_owned()))
        );
    }

    /// Produced assets require every shaped value before an intent can be sent.
    #[test]
    fn produced_values_require_complete_valid_drafts() {
        let columns = [
            ColumnShape {
                name: "mass_kg",
                label: "Mass",
                sql_type: SqlType::DoublePrecision,
                unit: Some(Unit::Kilogram),
                required: true,
            },
            ColumnShape {
                name: "count",
                label: "Count",
                sql_type: SqlType::SmallInt,
                unit: Some(Unit::Count),
                required: true,
            },
        ];
        let mut drafts = BTreeMap::from([("mass_kg", "0.5".to_owned()), ("count", "2".to_owned())]);
        assert_eq!(
            produced_values(&columns, &drafts),
            Ok(vec![
                ("mass_kg", ColumnValue::DoublePrecision(0.5)),
                ("count", ColumnValue::SmallInt(2))
            ])
        );
        drafts.remove("count");
        assert_eq!(produced_values(&columns, &drafts), Err("Fill every required asset field"));
        drafts.insert("count", "many".to_owned());
        assert_eq!(
            produced_values(&columns, &drafts),
            Err("Enter a value matching the field's type")
        );
    }

    /// Measurements can clear a value but cannot submit malformed text.
    #[test]
    fn measurement_values_preserve_clears_and_reject_invalid_values() {
        let mass = ColumnShape {
            name: "mass_kg",
            label: "Mass",
            sql_type: SqlType::DoublePrecision,
            unit: Some(Unit::Kilogram),
            required: true,
        };
        let count = ColumnShape {
            name: "count",
            label: "Count",
            sql_type: SqlType::SmallInt,
            unit: Some(Unit::Count),
            required: false,
        };
        assert_eq!(
            measurement_values([(&mass, "0.5".to_owned()), (&count, String::new())]),
            Ok(vec![("mass_kg", Some(ColumnValue::DoublePrecision(0.5))), ("count", None)])
        );
        assert_eq!(
            measurement_values([(&count, "32768".to_owned())]),
            Err("Enter a value matching the field's type")
        );
    }

    /// Scheduling preserves app assignments and applies the user's checkbox
    /// choice.
    #[test]
    fn schedule_conversion_handles_time_and_performer_choices() {
        let user = Uuid::new_v4();
        let current = Uuid::new_v4();
        assert_eq!(
            schedule_intent("  ".to_owned(), true, Some(user), Some(current)),
            Ok(StepIntent::Schedule { planned_for: None, performer: Some(user) })
        );
        let text = "2026-12-03T12:30:00Z";
        let timestamp = text.parse::<TimestampUTC>().unwrap();
        assert_eq!(
            schedule_intent(text.to_owned(), false, Some(user), Some(current)),
            Ok(StepIntent::Schedule { planned_for: Some(timestamp), performer: None })
        );
        assert_eq!(
            schedule_intent(String::new(), false, None, Some(current)),
            Ok(StepIntent::Schedule { planned_for: None, performer: Some(current) })
        );
        assert_eq!(
            schedule_intent(String::new(), true, None, None),
            Ok(StepIntent::Schedule { planned_for: None, performer: None })
        );
        assert_eq!(
            schedule_intent("not a time".to_owned(), true, Some(user), None),
            Err("Enter a UTC timestamp")
        );
    }

    /// A selection must identify a listed asset in its exact namespace.
    #[test]
    fn asset_selection_rejects_unlisted_and_malformed_keys() {
        let namespace = Uuid::new_v4();
        let choice = AssetChoice {
            key: AssetKey { namespace_id: namespace, id: Uuid::new_v4() },
            model: AssetModelKey { namespace_id: namespace, id: Uuid::new_v4() },
            name: "Sample".to_owned(),
        };
        let expected = Holding { model: choice.model, asset: Some(choice.key) };
        let selection = asset_option(choice.key);
        let other_namespace =
            asset_option(AssetKey { namespace_id: Uuid::new_v4(), id: choice.key.id });
        let choices = [choice];
        assert_eq!(selected_holding(&selection, &choices), Some(expected));
        assert_eq!(selected_holding(&selection, &[]), None);
        assert_eq!(selected_holding(&other_namespace, &choices), None);
        for invalid in ["", "not-a-key", "bad/bad"] {
            assert_eq!(selected_holding(invalid, &choices), None);
        }
        assert_eq!(selected_holding(&format!("{namespace}/bad"), &choices), None);
    }
}
