//! Project tasks, run through `cargo xtask`.
//!
//! `cargo xtask tailwind <output>` writes to `<output>` the stylesheet an
//! application's Tailwind build imports to reach every package of its
//! dependency graph that declares a theme under `[package.metadata.tailwind]`,
//! as `theme`, the stylesheet to import, and `sources`, the directories whose
//! classes Tailwind generates. Both are relative to the package's manifest,
//! and the stylesheet names them by absolute path. A Trunk `pre_build` hook
//! runs it, so the stylesheet follows the package Cargo resolved.

use std::{fs, io, process::ExitCode};

use cargo_metadata::{
    MetadataCommand, Package,
    camino::{Utf8Path, Utf8PathBuf},
};
use serde::Deserialize;

/// The `[package.metadata.tailwind]` table of a package.
#[derive(Deserialize)]
struct Tailwind {
    /// The stylesheet the application imports, relative to the manifest.
    theme: Utf8PathBuf,
    /// The directories Tailwind scans for classes, relative to the manifest.
    sources: Vec<Utf8PathBuf>,
}

/// Why a task failed.
#[derive(Debug, thiserror::Error)]
enum TaskError {
    /// The command line names no task this binary runs.
    #[error("usage: cargo xtask tailwind <output>")]
    Usage,
    /// `cargo metadata` failed.
    #[error(transparent)]
    Metadata(#[from] cargo_metadata::Error),
    /// A package's `[package.metadata.tailwind]` table is malformed.
    #[error("[package.metadata.tailwind] of {package}")]
    Table {
        /// The package declaring the table.
        package: String,
        /// What the table does not match.
        #[source]
        source: serde_json::Error,
    },
    /// A path holds a character a CSS string cannot carry unescaped.
    #[error("{path} holds a quote or a line break")]
    Unquotable {
        /// The path.
        path: Utf8PathBuf,
    },
    /// The stylesheet could not be written.
    #[error("writing {path}")]
    Write {
        /// Where the stylesheet goes.
        path: Utf8PathBuf,
        /// The failure.
        #[source]
        source: io::Error,
    },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let mut causes = vec![error.to_string()];
            let mut source = std::error::Error::source(&error);
            while let Some(cause) = source {
                causes.push(cause.to_string());
                source = cause.source();
            }
            eprintln!("xtask: {}", causes.join(": "));
            ExitCode::FAILURE
        }
    }
}

/// Runs the task the command line names.
fn run() -> Result<(), TaskError> {
    let mut arguments = std::env::args().skip(1);
    match (arguments.next().as_deref(), arguments.next(), arguments.next()) {
        (Some("tailwind"), Some(output), None) => tailwind(Utf8Path::new(&output)),
        _ => Err(TaskError::Usage),
    }
}

/// Writes to `output` the stylesheet importing the theme and scanning the
/// sources of every package of the current workspace's dependency graph that
/// declares them.
fn tailwind(output: &Utf8Path) -> Result<(), TaskError> {
    let metadata = MetadataCommand::new().exec()?;
    let mut packages = metadata.packages.iter().collect::<Vec<_>>();
    packages.sort_by(|left, right| left.name.cmp(&right.name));
    let mut lines = vec!["/* Written by cargo xtask tailwind. */".to_owned()];
    for package in packages {
        if let Some(tailwind) = declared(package)? {
            let root = package.manifest_path.parent().unwrap_or(Utf8Path::new(""));
            lines.push(format!("@import {};", quoted(&root.join(&tailwind.theme))?));
            for source in &tailwind.sources {
                lines.push(format!("@source {};", quoted(&root.join(source))?));
            }
        }
    }
    lines.push(String::new());
    fs::write(output, lines.join("\n"))
        .map_err(|source| TaskError::Write { path: output.to_owned(), source })
}

/// The `[package.metadata.tailwind]` table of `package`, none when it
/// declares none.
fn declared(package: &Package) -> Result<Option<Tailwind>, TaskError> {
    let Some(table) = package.metadata.get("tailwind") else {
        return Ok(None);
    };
    Tailwind::deserialize(table).map(Some).map_err(|source| TaskError::Table {
        package: package.name.to_string(),
        source,
    })
}

/// `path` as a CSS string, with forward slashes.
fn quoted(path: &Utf8Path) -> Result<String, TaskError> {
    let path = path.as_str().replace('\\', "/");
    if path.contains(['"', '\n', '\r']) {
        return Err(TaskError::Unquotable { path: path.into() });
    }
    Ok(format!("\"{path}\""))
}
