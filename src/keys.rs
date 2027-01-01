//! The keys a template's rows reference, each read as the columns that name a
//! row in its template or namespace.
//!
//! The crate of a key changes as tables are added to APS, so the other modules
//! take the keys from here.

use aps::{
    ProcedureTemplateSlot, ProcedureTemplateSlotBinding, ProcedureTemplateStepParameter,
    procedure_template_slot_bindings, procedure_template_slots, procedure_template_step_parameters,
};
pub use aps::{
    aps_asset_models::AssetModelKey, aps_drawing_pose_requests::DrawingPoseRequestKey,
    aps_organizations::OrganizationKey,
    aps_procedure_template_parameters::ProcedureTemplateParameterKey,
    aps_procedure_template_steps::ProcedureTemplateStepKey,
    aps_procedure_templates::ProcedureTemplateKey, aps_slot_roles::ProcedureTemplateSlotKey,
};
use diesel_builders::GetColumnExt;
use procedure_template_visitor::StepNode;

/// The bindings of `step` that fill slots of the template it runs, leaving
/// out those of its other alternatives.
pub fn bindings(step: &StepNode) -> impl Iterator<Item = &ProcedureTemplateSlotBinding> {
    let child = step.child_template();
    step.bindings().iter().filter(move |binding| {
        let slot = child_slot(binding);
        slot.procedure_template_namespace_id == child.namespace_id
            && slot.procedure_template_id == child.id
    })
}

/// The parent slot whose assets the slot binding `binding` hands down.
#[must_use]
pub fn parent_slot(binding: &ProcedureTemplateSlotBinding) -> ProcedureTemplateSlotKey {
    ProcedureTemplateSlotKey {
        procedure_template_namespace_id:
            binding.get_column::<procedure_template_slot_bindings::parent_template_namespace_id>(),
        procedure_template_id: binding
            .get_column::<procedure_template_slot_bindings::parent_template_id>(),
        namespace_id: binding
            .get_column::<procedure_template_slot_bindings::parent_slot_namespace_id>(),
        id: binding.get_column::<procedure_template_slot_bindings::parent_slot_id>(),
    }
}

/// The child slot the slot binding `binding` fills.
#[must_use]
pub fn child_slot(binding: &ProcedureTemplateSlotBinding) -> ProcedureTemplateSlotKey {
    ProcedureTemplateSlotKey {
        procedure_template_namespace_id:
            binding.get_column::<procedure_template_slot_bindings::child_template_namespace_id>(),
        procedure_template_id: binding
            .get_column::<procedure_template_slot_bindings::child_template_id>(),
        namespace_id: binding
            .get_column::<procedure_template_slot_bindings::child_slot_namespace_id>(),
        id: binding.get_column::<procedure_template_slot_bindings::child_slot_id>(),
    }
}

/// The asset model the slot `slot` admits.
#[must_use]
pub fn asset_model(slot: &ProcedureTemplateSlot) -> AssetModelKey {
    AssetModelKey {
        namespace_id: slot.get_column::<procedure_template_slots::asset_model_namespace_id>(),
        id: slot.get_column::<procedure_template_slots::asset_model_id>(),
    }
}

/// The parameter whose value the step parameter `fixed` fixes.
#[must_use]
pub fn fixed_parameter(fixed: &ProcedureTemplateStepParameter) -> ProcedureTemplateParameterKey {
    ProcedureTemplateParameterKey {
        procedure_template_namespace_id:
            fixed.get_column::<procedure_template_step_parameters::child_template_namespace_id>(),
        procedure_template_id: fixed
            .get_column::<procedure_template_step_parameters::child_template_id>(),
        namespace_id: fixed
            .get_column::<procedure_template_step_parameters::parameter_namespace_id>(),
        id: fixed.get_column::<procedure_template_step_parameters::parameter_id>(),
    }
}
