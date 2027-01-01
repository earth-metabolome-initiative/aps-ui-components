//! Project tasks, run through `cargo xtask`.
//!
//! `cargo xtask tailwind <output>` writes to `<output>` the stylesheet an
//! application's Tailwind build imports to reach every package of its
//! dependency graph that declares a theme under `[package.metadata.tailwind]`,
//! as `theme`, the stylesheet to import, and `sources`, the directories whose
//! classes Tailwind generates. Both are relative to the package's manifest,
//! and the stylesheet names them by absolute path. A Trunk `pre_build` hook
//! runs it, so the stylesheet follows the package Cargo resolved.
//!
//! `cargo xtask mobile <android|ios> <url>` judges a page as a phone of that
//! platform shows it, its tap targets and its horizontal overflow, as
//! [`mobile`] describes.
//!
//! `cargo xtask demo-snapshot <output>` writes the templates
//! `examples/runner-demo` shows, as [`demo`] describes.
//!
//! `cargo xtask stills <collection> <output> <scene> <seconds>...` writes
//! still frames of a scene of `aps-animations`, as [`stills`] describes.
//!
//! `cargo xtask poses <collection>` writes where the scenes of the lab leave
//! each sample, as [`stills`] describes.

#[expect(dead_code, reason = "the demo snapshot builds on part of the test bench")]
#[path = "../../tests/bench/mod.rs"]
mod bench;
mod demo;
mod mobile;
mod stills;

use std::{fs, io, process::ExitCode, time::Duration};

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
    #[error(
        "usage: cargo xtask tailwind <output> | cargo xtask mobile <android|ios> <url> [--ready <selector>] [--simulator <device>] | cargo xtask demo-snapshot <output> | cargo xtask stills <collection> <output> <scene> <seconds>... | cargo xtask poses <collection>"
    )]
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
    /// A file or a folder could not be written.
    #[error("writing {path}")]
    Write {
        /// Where it goes.
        path: Utf8PathBuf,
        /// The failure.
        #[source]
        source: io::Error,
    },
    /// A file or a directory could not be read.
    #[error("reading {path}")]
    Read {
        /// The file or the directory.
        path: Utf8PathBuf,
        /// The failure.
        #[source]
        source: io::Error,
    },
    /// A command could not be started.
    #[error("running {command}")]
    Spawn {
        /// The command.
        command: String,
        /// The failure.
        #[source]
        source: io::Error,
    },
    /// No free port could be found for a WebDriver server.
    #[error("finding a free port")]
    Port(#[source] io::Error),
    /// A WebDriver server exited before it was ready.
    #[error("{program} exited before it was ready, see {log}")]
    DriverExited {
        /// The server's executable.
        program: String,
        /// The file holding its output.
        log: Utf8PathBuf,
    },
    /// A WebDriver server did not report it was ready in time.
    #[error("{program} was not ready within {within:?}, see {log}")]
    DriverNotReady {
        /// The server's executable.
        program: String,
        /// How long the task waited.
        within: Duration,
        /// The file holding its output.
        log: Utf8PathBuf,
    },
    /// A request to a WebDriver server failed.
    #[error("requesting {url}")]
    Http {
        /// The request's URL.
        url: String,
        /// The failure.
        #[source]
        source: ureq::Error,
    },
    /// A WebDriver server refused a command.
    #[error("{command}: {error}: {message}")]
    WebDriver {
        /// The command.
        command: String,
        /// The WebDriver error code.
        error: String,
        /// The server's explanation.
        message: String,
    },
    /// A WebDriver server answered in a shape the task does not read.
    #[error("{command} answered {reply}")]
    Reply {
        /// What was asked.
        command: String,
        /// The answer.
        reply: String,
    },
    /// No element matched the `--ready` selector in time.
    #[error("no element matched {selector} within {within:?}")]
    PageNotReady {
        /// The selector.
        selector: String,
        /// How long the task waited.
        within: Duration,
    },
    /// The page does not lay out at the viewport the checks run at.
    #[error(
        "the page lays out at {actual} rather than {expected}, as a page without `<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">` does"
    )]
    Viewport {
        /// The viewport the checks run at.
        expected: mobile::Viewport,
        /// The viewport the page reports.
        actual: mobile::Viewport,
    },
    /// A check script failed to run.
    #[error("a check failed to run: {message}")]
    Script {
        /// The script's error.
        message: String,
    },
    /// The page failed checks.
    #[error("{failures} mobile check failures on {platform}")]
    Judged {
        /// The platform judged.
        platform: &'static str,
        /// How many places failed.
        failures: usize,
    },
    /// The demo snapshot could not be written.
    #[error("writing the demo snapshot")]
    Snapshot(#[source] diesel::result::Error),
    /// No scene the stills task draws has the name.
    #[error("no scene named {scene} to draw stills of")]
    UnknownScene {
        /// The name.
        scene: String,
    },
    /// A drawing of the project folder is no asset.
    #[error("parsing the drawing {path}")]
    Drawing {
        /// The drawing.
        path: Utf8PathBuf,
        /// The failure.
        #[source]
        source: svgoat::asset::AssetError,
    },
    /// The cast of the project folder is no cast file.
    #[error("parsing the cast {path}")]
    CastFile {
        /// The cast file.
        path: Utf8PathBuf,
        /// The failure.
        #[source]
        source: toml::de::Error,
    },
    /// The materials of the project folder are no materials file.
    #[error("parsing the materials {path}")]
    MaterialsFile {
        /// The materials file.
        path: Utf8PathBuf,
        /// The failure.
        #[source]
        source: toml::de::Error,
    },
    /// A file of poses of the project folder is none.
    #[error("parsing the poses {path}")]
    PosesFile {
        /// The file.
        path: Utf8PathBuf,
        /// The failure.
        #[source]
        source: toml::de::Error,
    },
    /// The digests of the poses of the project folder are no such file.
    #[error("parsing the digests {path}")]
    DigestsFile {
        /// The file.
        path: Utf8PathBuf,
        /// The failure.
        #[source]
        source: toml::de::Error,
    },
    /// The lab leaves a sample otherwise than its poses state, and their
    /// digest is the same.
    #[error(
        "the poses of {sample} changed and their digest did not, raise `REVISION` in aps-animations/src/scenes/poses.rs"
    )]
    SameDigest {
        /// The sample.
        sample: String,
    },
    /// Poses could not be put in a file.
    #[error("formatting the poses {path}")]
    Poses {
        /// Where they go.
        path: Utf8PathBuf,
        /// The failure.
        #[source]
        source: toml::ser::Error,
    },
    /// The theme of the project folder is no theme file.
    #[error("parsing the theme {path}")]
    ThemeFile {
        /// The theme file.
        path: Utf8PathBuf,
        /// The failure.
        #[source]
        source: toml::de::Error,
    },
    /// The theme of the project folder does not hold.
    #[error("the theme {path}")]
    Theme {
        /// The theme file.
        path: Utf8PathBuf,
        /// The failure.
        #[source]
        source: svgoat::theme::ThemeError,
    },
    /// A scene does not build.
    #[error("composing {scene}")]
    Scene {
        /// The name of the scene.
        scene: String,
        /// The failure.
        #[source]
        source: Box<svgoat::BuildError>,
    },
    /// An instant is no number of seconds within its scene.
    #[error("{instant} is no instant of {scene}, which lasts {length} s")]
    Instant {
        /// The name of the scene.
        scene: String,
        /// The instant as given.
        instant: String,
        /// Seconds the scene lasts.
        length: f64,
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
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match arguments.as_slice() {
        ["tailwind", output] => tailwind(Utf8Path::new(output)),
        ["mobile", "android", url, options @ ..] => {
            mobile::judge::<mobile::Android>(url, &mobile::Options::parse(options)?)
        }
        ["mobile", "ios", url, options @ ..] => {
            mobile::judge::<mobile::Ios>(url, &mobile::Options::parse(options)?)
        }
        ["demo-snapshot", output] => demo::snapshot(Utf8Path::new(output)),
        ["stills", collection, output, scene, instants @ ..] if !instants.is_empty() => {
            stills::write(Utf8Path::new(collection), Utf8Path::new(output), scene, instants)
        }
        ["poses", collection] => stills::record(Utf8Path::new(collection)),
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
    Tailwind::deserialize(table)
        .map(Some)
        .map_err(|source| TaskError::Table { package: package.name.to_string(), source })
}

/// `path` as a CSS string, with forward slashes.
fn quoted(path: &Utf8Path) -> Result<String, TaskError> {
    let path = path.as_str().replace('\\', "/");
    if path.contains(['"', '\n', '\r']) {
        return Err(TaskError::Unquotable { path: path.into() });
    }
    Ok(format!("\"{path}\""))
}
