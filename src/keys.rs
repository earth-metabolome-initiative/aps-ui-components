//! The keys a template's rows reference, each read as the pair of columns
//! that names a row in its namespace.

use aps::{
    ProcedureTemplateSlotBinding, ProcedureTemplateStepParameter,
    aps_procedure_template_parameters::ProcedureTemplateParameterKey,
    aps_resources::ProcedureTemplateSlotKey, procedure_template_slot_bindings,
    procedure_template_step_parameters,
};
use diesel_builders::GetColumnExt;

/// The parent slot whose assets the slot binding `binding` hands down.
#[must_use]
pub fn parent_slot(binding: &ProcedureTemplateSlotBinding) -> ProcedureTemplateSlotKey {
    ProcedureTemplateSlotKey {
        namespace_id: binding
            .get_column::<procedure_template_slot_bindings::parent_slot_namespace_id>(),
        id: binding.get_column::<procedure_template_slot_bindings::parent_slot_id>(),
    }
}

/// The child slot the slot binding `binding` fills.
#[must_use]
pub fn child_slot(binding: &ProcedureTemplateSlotBinding) -> ProcedureTemplateSlotKey {
    ProcedureTemplateSlotKey {
        namespace_id: binding
            .get_column::<procedure_template_slot_bindings::child_slot_namespace_id>(),
        id: binding.get_column::<procedure_template_slot_bindings::child_slot_id>(),
    }
}

/// The parameter whose value the step parameter `fixed` fixes.
#[must_use]
pub fn fixed_parameter(fixed: &ProcedureTemplateStepParameter) -> ProcedureTemplateParameterKey {
    ProcedureTemplateParameterKey {
        namespace_id: fixed
            .get_column::<procedure_template_step_parameters::parameter_namespace_id>(),
        id: fixed.get_column::<procedure_template_step_parameters::parameter_id>(),
    }
}
