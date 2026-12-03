//! The keys a run's rows reference, each read as the pair of columns that
//! names a row in its namespace.

use aps::{
    Procedure, ProcedureAsset, ProcedureTemplateSlotBinding, ProcedureTemplateStepParameter,
    aps_assets::{AssetKey, ProcedureAssetKey},
    aps_organizations::OrganizationKey,
    aps_procedure_template_parameters::ProcedureTemplateParameterKey,
    aps_procedures::ProcedureKey,
    aps_resources::{
        AssetModelKey, ProcedureTemplateKey, ProcedureTemplateSlotKey, ProcedureTemplateStepKey,
        ResourceKey,
    },
    procedure_assets, procedure_template_slot_bindings, procedure_template_step_parameters,
    procedures,
};
use diesel_builders::GetColumnExt;

/// The organization holding `procedure`.
#[must_use]
pub fn organization(procedure: &Procedure) -> OrganizationKey {
    OrganizationKey {
        namespace_id: procedure.get_column::<procedures::organization_namespace_id>(),
        id: procedure.get_column::<procedures::organization_id>(),
    }
}

/// The project holding `procedure`.
#[must_use]
pub fn project(procedure: &Procedure) -> ResourceKey {
    ResourceKey {
        namespace_id: procedure.get_column::<procedures::project_namespace_id>(),
        id: procedure.get_column::<procedures::project_id>(),
    }
}

/// The root of the run of `procedure`.
#[must_use]
pub fn root(procedure: &Procedure) -> ProcedureKey {
    ProcedureKey {
        namespace_id: procedure.get_column::<procedures::root_procedure_namespace_id>(),
        id: procedure.get_column::<procedures::root_procedure_id>(),
    }
}

/// The parent of `procedure`, none for a root.
#[must_use]
pub fn parent(procedure: &Procedure) -> Option<ProcedureKey> {
    Some(ProcedureKey {
        namespace_id: procedure.get_column::<procedures::parent_procedure_namespace_id>()?,
        id: procedure.get_column::<procedures::parent_procedure_id>()?,
    })
}

/// The template of the parent of `procedure`, none for a root.
#[must_use]
pub fn parent_template(procedure: &Procedure) -> Option<ProcedureTemplateKey> {
    Some(ProcedureTemplateKey {
        namespace_id: procedure.get_column::<procedures::parent_template_namespace_id>()?,
        id: procedure.get_column::<procedures::parent_template_id>()?,
    })
}

/// The step of the parent template `procedure` runs, none for a root.
#[must_use]
pub fn step(procedure: &Procedure) -> Option<ProcedureTemplateStepKey> {
    Some(ProcedureTemplateStepKey {
        namespace_id: procedure.get_column::<procedures::step_namespace_id>()?,
        id: procedure.get_column::<procedures::step_id>()?,
    })
}

/// The parent binding of the repeat slot `procedure` runs for, if any.
#[must_use]
pub fn repeat(procedure: &Procedure) -> Option<ProcedureAssetKey> {
    Some(ProcedureAssetKey {
        namespace_id: procedure.get_column::<procedures::repeat_procedure_asset_namespace_id>()?,
        id: procedure.get_column::<procedures::repeat_procedure_asset_id>()?,
    })
}

/// The procedure `binding` belongs to.
#[must_use]
pub fn bound_procedure(binding: &ProcedureAsset) -> ProcedureKey {
    ProcedureKey {
        namespace_id: binding.get_column::<procedure_assets::procedure_namespace_id>(),
        id: binding.get_column::<procedure_assets::procedure_id>(),
    }
}

/// The slot `binding` fills.
#[must_use]
pub fn bound_slot(binding: &ProcedureAsset) -> ProcedureTemplateSlotKey {
    ProcedureTemplateSlotKey {
        namespace_id: binding.get_column::<procedure_assets::slot_namespace_id>(),
        id: binding.get_column::<procedure_assets::slot_id>(),
    }
}

/// The model of the asset `binding` holds.
#[must_use]
pub fn bound_model(binding: &ProcedureAsset) -> AssetModelKey {
    AssetModelKey {
        namespace_id: binding.get_column::<procedure_assets::asset_model_namespace_id>(),
        id: binding.get_column::<procedure_assets::asset_model_id>(),
    }
}

/// The tracked asset `binding` holds, none when only its model is known.
#[must_use]
pub fn bound_asset(binding: &ProcedureAsset) -> Option<AssetKey> {
    Some(AssetKey {
        namespace_id: binding.get_column::<procedure_assets::asset_namespace_id>()?,
        id: binding.get_column::<procedure_assets::asset_id>()?,
    })
}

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
