//! `cargo xtask postgres` starts PostgreSQL 17 in the image of APS's own
//! `tests/Dockerfile`, applies the cluster roles, connetto-schema and every
//! APS slice of the APS revision Cargo resolved into the database
//! [`TEMPLATE`], and prints the `APS_POSTGRES_URL` naming that database,
//! which `tests/run_model_postgres.rs` copies for each bench.
//! `cargo xtask postgres stop` removes the container.

use std::{
    io::{BufRead, BufReader},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use cargo_metadata::{
    MetadataCommand,
    camino::{Utf8Path, Utf8PathBuf},
};

use crate::TaskError;

/// The PostgreSQL major the server judges on.
const MAJOR: &str = "17";
/// The container holding the server.
const CONTAINER: &str = "aps-ui-components-postgres-17";
/// The image APS's `tests/Dockerfile` builds for [`MAJOR`].
const IMAGE: &str = "aps-ui-components-postgres:17";
/// The database holding the schema, which each test copies.
const TEMPLATE: &str = "aps_template";
/// How long the server may take to accept connections before the task
/// fails, which bounds the wait on its readiness line.
const READY_WITHIN: Duration = Duration::from_secs(120);
/// How many seconds `timeout` gives each Docker command before it fails.
const COMMAND_WITHIN: &str = "600";

/// Starts the server afresh, applies the schema and prints its URL.
pub(crate) fn start() -> Result<(), TaskError> {
    let root = aps_root()?;
    remove()?;
    output(docker().args(["build", "-q", "--build-arg"]).arg(format!("PG_MAJOR={MAJOR}")).args([
        "-t",
        IMAGE,
        root.join("tests").as_str(),
    ]))?;
    output(
        docker()
            .args(["run", "-d", "--name", CONTAINER, "--tmpfs", "/var/lib/postgresql"])
            .args(["-e", "POSTGRES_HOST_AUTH_METHOD=trust", "-p", "127.0.0.1::5432", "-v"])
            .arg(format!("{root}:/schema:ro"))
            .arg(IMAGE),
    )?;
    await_ready()?;
    let in_container = |path: &Utf8Path| -> Result<String, TaskError> {
        let relative = path
            .strip_prefix(&root)
            .map_err(|_| TaskError::OutsideSchema { path: path.to_owned() })?;
        Ok(format!("/schema/{relative}"))
    };
    let mut roles = psql("postgres");
    for path in [root.join("connetto-schema/cluster/roles.sql"), root.join("cluster/roles.sql")] {
        roles.args(["-f", &in_container(&path)?]);
    }
    output(roles.args(["-c", &format!("CREATE DATABASE {TEMPLATE}")]))?;
    let mut slices = psql(TEMPLATE);
    for path in slices_of(&root)? {
        slices.args(["-f", &in_container(&path)?]);
    }
    output(&mut slices)?;
    let address = output(docker().args(["port", CONTAINER, "5432/tcp"]))?;
    let address = address.lines().next().ok_or(TaskError::NoPort)?;
    println!("APS_POSTGRES_URL=postgres://postgres@{address}/{TEMPLATE}");
    Ok(())
}

/// Removes the server's container, if one exists.
pub(crate) fn remove() -> Result<(), TaskError> {
    let existing =
        output(docker().args(["ps", "-aq", "--filter"]).arg(format!("name=^/{CONTAINER}$")))?;
    if !existing.trim().is_empty() {
        output(docker().args(["rm", "-f", CONTAINER]))?;
    }
    Ok(())
}

/// The root of the APS checkout Cargo resolved, three levels above the
/// manifest of its `aps` crate at `aps/aps/Cargo.toml`.
fn aps_root() -> Result<Utf8PathBuf, TaskError> {
    let metadata = MetadataCommand::new().exec()?;
    metadata
        .packages
        .iter()
        .find(|package| package.name.as_str() == "aps")
        .and_then(|package| package.manifest_path.ancestors().nth(3))
        .map(Utf8Path::to_owned)
        .ok_or(TaskError::NoAps)
}

/// Every slice in the order PostgreSQL applies them: the connetto-schema
/// slices, then every APS slice under `sql/`, each set sorted by path.
fn slices_of(root: &Utf8Path) -> Result<Vec<Utf8PathBuf>, TaskError> {
    let mut connetto = Vec::new();
    for entry in read_dir(&root.join("connetto-schema/sql"))? {
        let slice = entry.join("up.sql");
        if slice.exists() {
            connetto.push(slice);
        }
    }
    connetto.sort();
    let mut aps = Vec::new();
    let mut directories = vec![root.join("sql")];
    while let Some(directory) = directories.pop() {
        for entry in read_dir(&directory)? {
            if entry.is_dir() {
                directories.push(entry);
            } else if entry.file_name() == Some("up.sql") {
                aps.push(entry);
            }
        }
    }
    aps.sort();
    connetto.extend(aps);
    Ok(connetto)
}

/// The entries of `directory`.
fn read_dir(directory: &Utf8Path) -> Result<Vec<Utf8PathBuf>, TaskError> {
    let failed = |source| TaskError::Read { path: directory.to_owned(), source };
    directory
        .read_dir_utf8()
        .map_err(failed)?
        .map(|entry| entry.map(|entry| entry.path().to_owned()).map_err(failed))
        .collect()
}

/// Waits until the server started after initialisation accepts
/// connections. The image's entrypoint first runs a server listening on its
/// socket alone, so readiness is the first ready line after the server logs
/// it listens on IPv4.
fn await_ready() -> Result<(), TaskError> {
    let mut logs = Command::new("docker");
    logs.args(["logs", "--follow", CONTAINER]).stdout(Stdio::null()).stderr(Stdio::piped());
    let mut child = logs.spawn().map_err(|source| spawn_failed(&logs, source))?;
    let stderr = child.stderr.take().expect("piped stderr");
    let (sender, lines) = mpsc::channel();
    let reader = thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    let deadline = Instant::now() + READY_WITHIN;
    let mut listening = false;
    let outcome = loop {
        match lines.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(line) if line.contains("listening on IPv4 address") => listening = true,
            Ok(line) if listening && line.contains("ready to accept connections") => break Ok(()),
            Ok(_) => {}
            Err(_) => break Err(TaskError::NotReady { within: READY_WITHIN }),
        }
    };
    child.kill().map_err(|source| spawn_failed(&logs, source))?;
    child.wait().map_err(|source| spawn_failed(&logs, source))?;
    drop(lines);
    reader.join().expect("the log reader does not panic");
    outcome
}

/// `docker`, under `timeout` so a hung daemon fails the task.
fn docker() -> Command {
    let mut command = Command::new("timeout");
    command.args([COMMAND_WITHIN, "docker"]);
    command
}

/// `psql` in the container as `postgres` on `database`, stopping at the
/// first error.
fn psql(database: &str) -> Command {
    let mut command = docker();
    command.args(["exec", "-u", "postgres", CONTAINER, "psql", "-X", "-q"]);
    command.args(["-v", "ON_ERROR_STOP=1", "-d", database]);
    command
}

/// Runs `command`, returning its standard output.
fn output(command: &mut Command) -> Result<String, TaskError> {
    let result = command.output().map_err(|source| spawn_failed(command, source))?;
    if !result.status.success() {
        return Err(TaskError::Failed {
            command: format!("{command:?}"),
            stderr: String::from_utf8_lossy(&result.stderr).into_owned(),
        });
    }
    Ok(String::from_utf8_lossy(&result.stdout).into_owned())
}

/// The error of `command` failing to start or to be stopped.
fn spawn_failed(command: &Command, source: std::io::Error) -> TaskError {
    TaskError::Spawn { command: format!("{command:?}"), source }
}
