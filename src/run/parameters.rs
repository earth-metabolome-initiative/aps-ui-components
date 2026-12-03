//! The parameter values a procedure records, judged against the situation
//! [`Run`] derives. Every rule on a value, its kind, its range and the
//! statuses that admit it, is the schema's.

use std::collections::BTreeSet;

use aps::{
    ProcedureParameterValue, ProcedureTemplateParameter, ProcedureTemplateStepParameter,
    aps_procedure_template_parameters::ProcedureTemplateParameterKey, aps_procedures::ProcedureKey,
    procedure_parameter_values, procedure_template_parameters, procedure_template_step_parameters,
};
use aps_traits::validation::{flatten, validated};
use diesel::{ExpressionMethods, QueryDsl};
use diesel_builders::prelude::*;

use super::{Action, Run, RunConnection, RunError, keys};

/// The value of a parameter, of one of the kinds a parameter declares.
#[derive(Debug, Clone, PartialEq)]
pub enum ParameterValue {
    /// The value of a `number` parameter, in the parameter's unit.
    Number(f64),
    /// The value of a `text` parameter.
    Text(String),
    /// The value of a `boolean` parameter.
    Boolean(bool),
}

impl ParameterValue {
    /// The value its three columns hold, none when all three are null.
    fn from_columns(
        number: Option<f64>,
        text: Option<String>,
        boolean: Option<bool>,
    ) -> Option<Self> {
        number
            .map(Self::Number)
            .or_else(|| text.map(Self::Text))
            .or_else(|| boolean.map(Self::Boolean))
    }

    /// The value as its three columns.
    fn into_columns(self) -> (Option<f64>, Option<String>, Option<bool>) {
        match self {
            Self::Number(number) => (Some(number), None, None),
            Self::Text(text) => (None, Some(text), None),
            Self::Boolean(boolean) => (None, None, Some(boolean)),
        }
    }
}

impl Run {
    /// The parameters the template of the procedure `id` declares, sorted
    /// by name.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run.
    #[must_use]
    pub fn parameters(&self, id: ProcedureKey) -> &[ProcedureTemplateParameter] {
        self.graph.template(self.procedures[&id].procedure_template_key()).parameters()
    }

    /// The value the procedure `id` recorded for `parameter`, if any.
    #[must_use]
    pub fn recorded(
        &self,
        id: ProcedureKey,
        parameter: ProcedureTemplateParameterKey,
    ) -> Option<ParameterValue> {
        self.values.get(&(id, parameter)).and_then(|value| {
            ParameterValue::from_columns(
                value.get_column::<procedure_parameter_values::number_value>(),
                value.get_column::<procedure_parameter_values::text_value>(),
                value.get_column::<procedure_parameter_values::boolean_value>(),
            )
        })
    }

    /// The value a form for `parameter` of the procedure `id` starts from:
    /// what the procedure recorded, else the value its step fixes, else the
    /// template's default.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run or `parameter` not a
    /// parameter of its template.
    #[must_use]
    pub fn starting_value(
        &self,
        id: ProcedureKey,
        parameter: ProcedureTemplateParameterKey,
    ) -> Option<ParameterValue> {
        if let Some(recorded) = self.recorded(id, parameter) {
            return Some(recorded);
        }
        let fixed = self.step_of(&self.procedures[&id]).and_then(|(_, _, step)| {
            let fixed = step.parameters();
            fixed
                .binary_search_by_key(&parameter, keys::fixed_parameter)
                .ok()
                .map(|index| fixed_value(&fixed[index]))
        });
        fixed.flatten().or_else(|| {
            let declared = self.declared(id, parameter);
            ParameterValue::from_columns(
                declared.get_column::<procedure_template_parameters::default_number>(),
                declared.get_column::<procedure_template_parameters::default_text>(),
                declared.get_column::<procedure_template_parameters::default_boolean>(),
            )
        })
    }

    /// Records `value` for `parameter` of the procedure `id`, replacing
    /// what it recorded before.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Refused`] for a closed procedure, a builder's
    /// refusal of a value out of its column's bounds or of another kind than
    /// the parameter's, and the database's refusal.
    ///
    /// # Panics
    ///
    /// Panics when `id` is not a procedure of the run or `parameter` not a
    /// parameter of its template.
    pub fn record<C: RunConnection>(
        &self,
        id: ProcedureKey,
        parameter: ProcedureTemplateParameterKey,
        value: ParameterValue,
        conn: &mut C,
    ) -> Result<(), RunError> {
        self.judge(Action::Record, id)?;
        let kind = self
            .declared(id, parameter)
            .get_column::<procedure_template_parameters::value_kind_id>();
        let (number, text, boolean) = value.into_columns();
        if self.values.contains_key(&(id, parameter)) {
            conn.execute_statement(
                diesel::update(procedure_parameter_values::table.find((
                    id.namespace_id,
                    id.id,
                    parameter.namespace_id,
                    parameter.id,
                )))
                .set((
                    procedure_parameter_values::number_value.eq(number),
                    procedure_parameter_values::text_value.eq(text),
                    procedure_parameter_values::boolean_value.eq(boolean),
                )),
            )?;
            return Ok(());
        }
        let procedure = &self.procedures[&id];
        let template = procedure.procedure_template_key();
        let organization = keys::organization(procedure);
        let builder = procedure_parameter_values::table::builder()
            .set_column::<procedure_parameter_values::procedure_namespace_id>(id.namespace_id)
            .set_column::<procedure_parameter_values::procedure_id>(id.id)
            .set_column::<procedure_parameter_values::parameter_namespace_id>(
                parameter.namespace_id,
            )
            .set_column::<procedure_parameter_values::parameter_id>(parameter.id)
            .set_column::<procedure_parameter_values::procedure_template_namespace_id>(
                template.namespace_id,
            )
            .set_column::<procedure_parameter_values::procedure_template_id>(template.id)
            .set_column::<procedure_parameter_values::value_kind_id>(kind)
            .set_column::<procedure_parameter_values::organization_namespace_id>(
                organization.namespace_id,
            )
            .set_column::<procedure_parameter_values::organization_id>(organization.id)
            .set_column::<procedure_parameter_values::boolean_value>(boolean);
        let builder =
            validated(builder.try_set_column::<procedure_parameter_values::number_value>(number))?;
        let builder =
            validated(builder.try_set_column::<procedure_parameter_values::text_value>(text))?;
        flatten(conn.insert_rows(builder))?;
        Ok(())
    }

    /// Removes the value the procedure `id` recorded for `parameter`.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Refused`] for a closed procedure, and the
    /// database's refusal.
    pub fn clear<C: RunConnection>(
        &self,
        id: ProcedureKey,
        parameter: ProcedureTemplateParameterKey,
        conn: &mut C,
    ) -> Result<(), RunError> {
        self.judge(Action::Record, id)?;
        conn.execute_statement(diesel::delete(procedure_parameter_values::table.find((
            id.namespace_id,
            id.id,
            parameter.namespace_id,
            parameter.id,
        ))))?;
        Ok(())
    }

    /// The declaration of `parameter` in the template of the procedure `id`.
    fn declared(
        &self,
        id: ProcedureKey,
        parameter: ProcedureTemplateParameterKey,
    ) -> &ProcedureTemplateParameter {
        self.parameters(id)
            .iter()
            .find(|declared| declared.key() == parameter)
            .expect("the parameter belongs to the procedure's template")
    }
}

/// The value a step fixes for a parameter of the template it runs.
fn fixed_value(fixed: &ProcedureTemplateStepParameter) -> Option<ParameterValue> {
    ParameterValue::from_columns(
        fixed.get_column::<procedure_template_step_parameters::number_value>(),
        fixed.get_column::<procedure_template_step_parameters::text_value>(),
        fixed.get_column::<procedure_template_step_parameters::boolean_value>(),
    )
}

/// The parameter value rows of `procedures`.
pub(super) fn load_values<C: RunConnection>(
    procedures: &BTreeSet<ProcedureKey>,
    conn: &mut C,
) -> diesel::QueryResult<Vec<ProcedureParameterValue>> {
    let mut values: Vec<ProcedureParameterValue> = conn.load_rows(
        procedure_parameter_values::table.filter(
            procedure_parameter_values::procedure_id
                .eq_any(procedures.iter().map(|key| key.id).collect::<Vec<_>>()),
        ),
    )?;
    values.retain(|value| {
        procedures.contains(&ProcedureKey {
            namespace_id: value.get_column::<procedure_parameter_values::procedure_namespace_id>(),
            id: value.get_column::<procedure_parameter_values::procedure_id>(),
        })
    });
    Ok(values)
}
