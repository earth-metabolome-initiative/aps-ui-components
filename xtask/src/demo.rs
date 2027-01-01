//! `cargo xtask demo-snapshot <output>` writes the read-only SQLite snapshot
//! `examples/runner-demo` reads in the browser (D18 of
//! `plans/template-graph.md`). The APS test replica reads APS's SQL sources
//! and its translation cache from disk, so it cannot run in a browser, and the
//! snapshot copies out of a replica holding the test bench's templates the
//! relations the template views read.

use std::{fmt::Write as _, fs, io};

use aps_traits::ProcedureTemplateNode;
use cargo_metadata::camino::Utf8Path;
use diesel::connection::SimpleConnection;

use crate::{
    TaskError,
    bench::{self, Bench},
};

/// The relations the demo reads, everything `ProcedureTemplateGraph::new`
/// loads for a template, the asset models its slots name and what
/// `aps_ui_components::lab::LabDrawings::read` reads.
const RELATIONS: [&str; 14] = [
    "procedure_templates",
    "procedure_template_slots",
    "procedure_template_steps",
    "procedure_template_step_alternatives",
    "procedure_template_step_edges",
    "procedure_template_slot_bindings",
    "procedure_template_parameters",
    "procedure_template_step_parameters",
    "asset_models",
    "asset_model_views",
    "drawings",
    "drawing_materials",
    "drawing_poses",
    "drawing_pose_requests",
];

/// Writes to `output` a SQLite database holding [`RELATIONS`] of a replica
/// holding "Pizza night" with the "Make a pizza" its steps run, and "Label
/// tubes" and the models of a leaf cut and of the lab, each relation as a plain
/// table of the rows the bench's user reads.
pub(crate) fn snapshot(output: &Utf8Path) -> Result<(), TaskError> {
    let mut bench = Bench::with(|tenant, conn| {
        let tube = tenant.asset_model("Tube", None, conn);
        let tubes = bench::label_tubes(tenant, &tube, |_, _| Ok(()), conn)?;
        tubes.template.publish(conn)?;
        bench::drawn::cutting(tenant, conn)?;
        bench::drawn::lab(tenant, conn)?;
        bench::pizza_night(tenant, conn)
    });
    match fs::remove_file(output) {
        Err(source) if source.kind() != io::ErrorKind::NotFound => {
            return Err(TaskError::Write { path: output.to_owned(), source });
        }
        _ => {}
    }
    let mut statements =
        format!("ATTACH DATABASE '{}' AS snapshot;", output.as_str().replace('\'', "''"));
    for relation in RELATIONS {
        let _ = write!(
            statements,
            "CREATE TABLE snapshot.{relation} AS SELECT * FROM main.{relation};"
        );
    }
    statements.push_str("DETACH DATABASE snapshot;");
    bench.store.connection().batch_execute(&statements).map_err(TaskError::Snapshot)
}
