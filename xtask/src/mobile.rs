//! `cargo xtask mobile <android|ios> <url> [--ready <selector>]
//! [--simulator <device>]` judges the page at `<url>` as a phone of that
//! platform shows it, at [`VIEWPORT`]. It fails when a tap target is smaller
//! than the platform's [`Platform::MIN_TARGET_PX`] without the space around
//! it that excuses it, as axe-core's `target-size` rule judges, when content
//! overflows the page or its own box sideways, and when the page does not
//! lay out at the viewport.
//!
//! Android runs in Chrome under ChromeDriver's mobile emulation. iOS runs in
//! the GTK 4 MiniBrowser of WebKitGTK under `WebKitWebDriver` on Linux, and
//! in Safari under `safaridriver` on macOS, or in Safari on the iOS
//! Simulator device `--simulator` names, at that device's own viewport.
//! MiniBrowser needs a display and starts in a second only on a session bus
//! of its own, so on Linux the task runs under
//! `dbus-run-session -- xvfb-run --auto-servernum`. It runs without WebKit's
//! sandbox, which cannot start where unprivileged user namespaces are
//! restricted, as on Ubuntu 24.04, so it judges only pages the project
//! serves. `CHROMEDRIVER`, `CHROME`, `WEBKIT_WEBDRIVER` and `MINIBROWSER`
//! name the drivers and browsers when they are not the defaults. `--ready`
//! waits for an element matching the selector before judging, for a page
//! that renders after it loads. Each driver's log is
//! `target/mobile/<driver>-<port>.log`.

use std::{
    env, fmt,
    fs::{self, File},
    net::TcpListener,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use cargo_metadata::{MetadataCommand, camino::Utf8PathBuf};
use serde::Deserialize;
use serde_json::{Value, json};
use ureq::{Agent, Body, http::Response};

use crate::TaskError;

/// The viewport every check runs at, 414 by 896, the most common mobile
/// resolution in StatCounter's worldwide figures for October 2026.
pub(crate) const VIEWPORT: Viewport = Viewport { width: 414, height: 896 };

/// axe-core 4.14.1, under the Mozilla Public License 2.0 of its header.
const AXE: &str = include_str!("../axe/axe.min.js");
/// The tap-target check, run once [`AXE`] is on the page.
const TARGETS: &str = include_str!("mobile/targets.js");
/// The horizontal overflow check.
const OVERFLOW: &str = include_str!("mobile/overflow.js");

/// How long a driver may take to report it is ready.
const DRIVER_READY_WITHIN: Duration = Duration::from_secs(30);
/// How long the `--ready` element may take to appear.
const PAGE_READY_WITHIN: Duration = Duration::from_secs(30);
/// How long one request to a driver may take.
const REQUEST_WITHIN: Duration = Duration::from_secs(120);
/// How long a page load or a script may take, in the milliseconds WebDriver
/// counts.
const SESSION_WITHIN_MS: u64 = 60_000;
/// How often a wait looks again.
const POLL_EVERY: Duration = Duration::from_millis(100);
/// How many times a window is resized toward the viewport before the
/// viewport check judges what it reached.
const FIT_ATTEMPTS: usize = 3;

/// The size of a page's layout viewport, in CSS px.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct Viewport {
    /// The width.
    width: u32,
    /// The height.
    height: u32,
}

impl fmt::Display for Viewport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}x{}", self.width, self.height)
    }
}

/// A phone platform whose guidance the checks hold a page to.
pub(crate) trait Platform {
    /// The platform's name on the command line.
    const NAME: &'static str;
    /// The smallest tap target, in CSS px, the platform's guidance allows.
    const MIN_TARGET_PX: u32;

    /// The WebDriver server and session that show a page as the platform
    /// does, on this host, on the Simulator device `simulator` when given.
    ///
    /// # Errors
    ///
    /// [`TaskError::Usage`] for a Simulator this platform or host lacks.
    fn driver(simulator: Option<&str>) -> Result<Driver, TaskError>;
}

/// Android, whose touch targets are at least 48dp.
pub(crate) struct Android;

impl Platform for Android {
    const NAME: &'static str = "android";
    const MIN_TARGET_PX: u32 = 48;

    fn driver(simulator: Option<&str>) -> Result<Driver, TaskError> {
        if simulator.is_some() {
            return Err(TaskError::Usage);
        }
        let mut options = json!({
            "args": ["--headless=new"],
            "mobileEmulation": {
                "deviceMetrics": {
                    "width": VIEWPORT.width,
                    "height": VIEWPORT.height,
                    "pixelRatio": 2.0,
                    "touch": true,
                    "mobile": true,
                },
            },
        });
        if let Ok(binary) = env::var("CHROME") {
            options["binary"] = binary.into();
        }
        Ok(Driver {
            program: env::var("CHROMEDRIVER").unwrap_or_else(|_| "chromedriver".to_owned()),
            port_arguments: |port| vec![format!("--port={port}")],
            capabilities: json!({ "browserName": "chrome", "goog:chromeOptions": options }),
            sizing: Sizing::Emulated,
            environment: &[],
        })
    }
}

/// iOS, whose touch targets are at least 44pt.
pub(crate) struct Ios;

impl Platform for Ios {
    const NAME: &'static str = "ios";
    const MIN_TARGET_PX: u32 = 44;

    #[cfg(not(target_os = "macos"))]
    fn driver(simulator: Option<&str>) -> Result<Driver, TaskError> {
        if simulator.is_some() {
            return Err(TaskError::Usage);
        }
        // GTK 3's MiniBrowser, the driver's default, keeps its window wider
        // than the viewport for its toolbar.
        let binary = env::var("MINIBROWSER").unwrap_or_else(|_| {
            format!("/usr/lib/{}-linux-gnu/webkitgtk-6.0/MiniBrowser", env::consts::ARCH)
        });
        Ok(Driver {
            program: env::var("WEBKIT_WEBDRIVER").unwrap_or_else(|_| "WebKitWebDriver".to_owned()),
            port_arguments: |port| vec![format!("--port={port}")],
            capabilities: json!({
                "browserName": "MiniBrowser",
                "webkitgtk:browserOptions": { "binary": binary, "args": ["--automation"] },
            }),
            sizing: Sizing::Window,
            environment: &[("WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS", "1")],
        })
    }

    #[cfg(target_os = "macos")]
    fn driver(simulator: Option<&str>) -> Result<Driver, TaskError> {
        let (capabilities, sizing) = match simulator {
            Some(device) => {
                let capabilities = json!({
                    "browserName": "safari",
                    "platformName": "iOS",
                    "safari:useSimulator": true,
                    "safari:deviceName": device,
                });
                (capabilities, Sizing::Device)
            }
            None => (json!({ "browserName": "safari" }), Sizing::Window),
        };
        Ok(Driver {
            program: "safaridriver".to_owned(),
            port_arguments: |port| vec!["--port".to_owned(), port.to_string()],
            capabilities,
            sizing,
            environment: &[],
        })
    }
}

/// A WebDriver server and the session it opens.
pub(crate) struct Driver {
    /// The server's executable.
    program: String,
    /// The arguments making the server listen on a port.
    port_arguments: fn(u16) -> Vec<String>,
    /// The capabilities of the session.
    capabilities: Value,
    /// How the session reaches [`VIEWPORT`].
    sizing: Sizing,
    /// Variables the server and the browser it starts run with.
    environment: &'static [(&'static str, &'static str)],
}

/// How a session reaches [`VIEWPORT`].
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sizing {
    /// The browser emulates a phone of that size.
    Emulated,
    /// The browser window is sized until the page sees that viewport.
    Window,
    /// The device has a viewport of its own, which the checks take.
    Device,
}

/// What `--ready` and `--simulator` ask of a run.
#[derive(Default)]
pub(crate) struct Options<'arguments> {
    /// The selector of an element whose presence means the page rendered.
    ready: Option<&'arguments str>,
    /// The iOS Simulator device to run Safari on.
    simulator: Option<&'arguments str>,
}

impl<'arguments> Options<'arguments> {
    /// The options `arguments` spell, flag and value in pairs.
    ///
    /// # Errors
    ///
    /// [`TaskError::Usage`] for an unknown flag or a flag without a value.
    pub(crate) fn parse(arguments: &[&'arguments str]) -> Result<Self, TaskError> {
        let mut options = Self::default();
        for pair in arguments.chunks(2) {
            match *pair {
                ["--ready", selector] => options.ready = Some(selector),
                ["--simulator", device] => options.simulator = Some(device),
                _ => return Err(TaskError::Usage),
            }
        }
        Ok(options)
    }
}

/// One place a check failed.
#[derive(Deserialize)]
struct Problem {
    /// The element.
    target: String,
    /// Why it fails.
    reason: String,
}

/// What a check script hands back.
#[derive(Deserialize)]
struct Findings {
    /// The places it failed.
    #[serde(default)]
    problems: Vec<Problem>,
    /// Why the script itself failed.
    error: Option<String>,
}

/// Judges the page at `url` as `P` shows it, printing each failure.
///
/// # Errors
///
/// [`TaskError::Judged`] when a check fails, and the error of a driver that
/// cannot start, show the page or run a check.
pub(crate) fn judge<P: Platform>(url: &str, options: &Options<'_>) -> Result<(), TaskError> {
    let driver = P::driver(options.simulator)?;
    let server = Server::start(&driver)?;
    let session = Session::open(&server, &driver.capabilities)?;
    if driver.sizing == Sizing::Window {
        session.fit(VIEWPORT)?;
    }
    session.navigate(url)?;
    if let Some(selector) = options.ready {
        session.await_element(selector)?;
    }
    let viewport = session.viewport()?;
    println!("{} at {viewport}: {url}", P::NAME);
    if driver.sizing != Sizing::Device && viewport != VIEWPORT {
        return Err(TaskError::Viewport { expected: VIEWPORT, actual: viewport });
    }
    session.execute(AXE, &json!([]))?;
    let targets = findings(&session.execute_async(TARGETS, &json!([P::MIN_TARGET_PX]))?)?;
    let overflow = findings(&session.execute(OVERFLOW, &json!([]))?)?;
    let mut failures = 0;
    for (check, problems) in [("tap target", targets), ("overflow", overflow)] {
        for problem in problems {
            println!("{check}: {}: {}", problem.target, problem.reason);
            failures += 1;
        }
    }
    if failures > 0 {
        return Err(TaskError::Judged { platform: P::NAME, failures });
    }
    println!("no failures");
    Ok(())
}

/// The problems of `value`, a check script's result.
fn findings(value: &Value) -> Result<Vec<Problem>, TaskError> {
    let findings = Findings::deserialize(value).map_err(|_| {
        TaskError::Reply { command: "a check".to_owned(), reply: value.to_string() }
    })?;
    match findings.error {
        Some(message) => Err(TaskError::Script { message }),
        None => Ok(findings.problems),
    }
}

/// A running WebDriver server, stopped when dropped.
struct Server {
    /// The server's process.
    child: Child,
    /// The server's executable.
    program: String,
    /// The URL the server answers on.
    base: String,
    /// The HTTP client talking to it.
    agent: Agent,
    /// The file holding the server's output.
    log: Utf8PathBuf,
}

impl Server {
    /// Starts `driver`'s server on a free port and waits until it is ready.
    fn start(driver: &Driver) -> Result<Self, TaskError> {
        let port = TcpListener::bind("127.0.0.1:0")
            .and_then(|listener| listener.local_addr())
            .map_err(TaskError::Port)?
            .port();
        let directory = MetadataCommand::new().no_deps().exec()?.target_directory.join("mobile");
        fs::create_dir_all(&directory)
            .map_err(|source| TaskError::Write { path: directory.clone(), source })?;
        let name = Utf8PathBuf::from(&driver.program);
        let log = directory.join(format!("{}-{port}.log", name.file_name().unwrap_or("driver")));
        let output =
            File::create(&log).map_err(|source| TaskError::Write { path: log.clone(), source })?;
        let errors =
            output.try_clone().map_err(|source| TaskError::Write { path: log.clone(), source })?;
        let mut command = Command::new(&driver.program);
        command
            .args((driver.port_arguments)(port))
            .envs(driver.environment.iter().copied())
            .stdout(output)
            .stderr(Stdio::from(errors));
        let child = command
            .spawn()
            .map_err(|source| TaskError::Spawn { command: driver.program.clone(), source })?;
        let config = Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(REQUEST_WITHIN))
            .build();
        let mut server = Self {
            child,
            program: driver.program.clone(),
            base: format!("http://127.0.0.1:{port}"),
            agent: Agent::new_with_config(config),
            log,
        };
        server.await_ready()?;
        Ok(server)
    }

    /// Waits until the server reports it is ready, failing when it exits or
    /// takes longer than [`DRIVER_READY_WITHIN`].
    fn await_ready(&mut self) -> Result<(), TaskError> {
        let started = Instant::now();
        while started.elapsed() < DRIVER_READY_WITHIN {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return Err(TaskError::DriverExited {
                    program: self.program.clone(),
                    log: self.log.clone(),
                });
            }
            if self.get("/status").is_ok_and(|status| status["ready"] == true) {
                return Ok(());
            }
            thread::sleep(POLL_EVERY);
        }
        Err(TaskError::DriverNotReady {
            program: self.program.clone(),
            within: DRIVER_READY_WITHIN,
            log: self.log.clone(),
        })
    }

    /// The value the server answers `GET path` with.
    fn get(&self, path: &str) -> Result<Value, TaskError> {
        let url = format!("{}{path}", self.base);
        Self::value(format!("GET {path}"), &url, self.agent.get(&url).call())
    }

    /// The value the server answers `POST path` with `body`.
    fn post(&self, path: &str, body: &Value) -> Result<Value, TaskError> {
        let url = format!("{}{path}", self.base);
        Self::value(format!("POST {path}"), &url, self.agent.post(&url).send_json(body))
    }

    /// The value the server answers `DELETE path` with.
    fn delete(&self, path: &str) -> Result<Value, TaskError> {
        let url = format!("{}{path}", self.base);
        Self::value(format!("DELETE {path}"), &url, self.agent.delete(&url).call())
    }

    /// The `value` of the reply to `command`, or the WebDriver error it
    /// carries.
    fn value(
        command: String,
        url: &str,
        response: Result<Response<Body>, ureq::Error>,
    ) -> Result<Value, TaskError> {
        let mut response =
            response.map_err(|source| TaskError::Http { url: url.to_owned(), source })?;
        let reply: Value = response
            .body_mut()
            .read_json()
            .map_err(|source| TaskError::Http { url: url.to_owned(), source })?;
        let Some(value) = reply.get("value") else {
            return Err(TaskError::Reply { command, reply: reply.to_string() });
        };
        if let Some(error) = value.get("error").and_then(Value::as_str) {
            let message = value.get("message").and_then(Value::as_str).unwrap_or_default();
            return Err(TaskError::WebDriver {
                command,
                error: error.to_owned(),
                message: message.to_owned(),
            });
        }
        Ok(value.clone())
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // A server that already exited cannot be killed, and either way it
        // is reaped.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A WebDriver session, deleted when dropped.
struct Session<'server> {
    /// The server holding the session.
    server: &'server Server,
    /// The session's path on the server.
    path: String,
}

impl<'server> Session<'server> {
    /// Opens a session of `capabilities` on `server`.
    fn open(server: &'server Server, capabilities: &Value) -> Result<Self, TaskError> {
        let mut capabilities = capabilities.clone();
        capabilities["timeouts"] =
            json!({ "pageLoad": SESSION_WITHIN_MS, "script": SESSION_WITHIN_MS });
        let value =
            server.post("/session", &json!({ "capabilities": { "alwaysMatch": capabilities } }))?;
        let Some(id) = value.get("sessionId").and_then(Value::as_str) else {
            return Err(TaskError::Reply {
                command: "POST /session".to_owned(),
                reply: value.to_string(),
            });
        };
        Ok(Self { server, path: format!("/session/{id}") })
    }

    /// Loads `url`, waiting until it has loaded.
    fn navigate(&self, url: &str) -> Result<(), TaskError> {
        self.server.post(&format!("{}/url", self.path), &json!({ "url": url }))?;
        Ok(())
    }

    /// Runs `script` with `arguments`, returning what it returns.
    fn execute(&self, script: &str, arguments: &Value) -> Result<Value, TaskError> {
        self.server.post(
            &format!("{}/execute/sync", self.path),
            &json!({ "script": script, "args": arguments }),
        )
    }

    /// Runs `script` with `arguments` and a last callback, returning what
    /// it calls the callback with.
    fn execute_async(&self, script: &str, arguments: &Value) -> Result<Value, TaskError> {
        self.server.post(
            &format!("{}/execute/async", self.path),
            &json!({ "script": script, "args": arguments }),
        )
    }

    /// The layout viewport of the current page, which a phone keeps at its
    /// own width even when it zooms out to show wider content.
    fn viewport(&self) -> Result<Viewport, TaskError> {
        self.size(
            "const root = document.documentElement; return { width: root.clientWidth, height: root.clientHeight };",
            "reading the viewport",
        )
    }

    /// The size a script measures, `command` naming it in errors.
    fn size(&self, script: &str, command: &str) -> Result<Viewport, TaskError> {
        let value = self.execute(script, &json!([]))?;
        Viewport::deserialize(&value)
            .map_err(|_| TaskError::Reply { command: command.to_owned(), reply: value.to_string() })
    }

    /// Sizes the window so that a page sees `viewport`, correcting the
    /// window by what the window's content measures, since a window's frame
    /// takes a share no script reports reliably. It measures the window
    /// itself, since the blank page it runs on lays out in quirks mode.
    fn fit(&self, viewport: Viewport) -> Result<(), TaskError> {
        let rect = format!("{}/window/rect", self.path);
        let mut window = viewport;
        for _ in 0..FIT_ATTEMPTS {
            self.server.post(&rect, &json!({ "width": window.width, "height": window.height }))?;
            let seen = self.size(
                "return { width: window.innerWidth, height: window.innerHeight };",
                "reading the window",
            )?;
            if seen == viewport {
                return Ok(());
            }
            window = Viewport {
                width: window.width + viewport.width - seen.width,
                height: window.height + viewport.height - seen.height,
            };
        }
        Ok(())
    }

    /// Waits until an element matches `selector`, failing after
    /// [`PAGE_READY_WITHIN`].
    fn await_element(&self, selector: &str) -> Result<(), TaskError> {
        let started = Instant::now();
        while started.elapsed() < PAGE_READY_WITHIN {
            let present = self.execute(
                "return document.querySelector(arguments[0]) !== null;",
                &json!([selector]),
            )?;
            if present == true {
                return Ok(());
            }
            thread::sleep(POLL_EVERY);
        }
        Err(TaskError::PageNotReady { selector: selector.to_owned(), within: PAGE_READY_WITHIN })
    }
}

impl Drop for Session<'_> {
    fn drop(&mut self) {
        // The server stops right after, closing the browser either way.
        let _ = self.server.delete(&self.path);
    }
}
