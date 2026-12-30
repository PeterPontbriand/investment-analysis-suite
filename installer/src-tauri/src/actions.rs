//! The actions: install, update or remove the engine, and add or remove the MCP adapter.
//!
//! Each action downloads the engine files that the catalogue lists into a new temporary folder and checks each one
//! against the catalogue's SHA-256. Then it runs the downloaded `install_engine.py` with the bundled `uv`, in the
//! same `uv` folders as the engine's own `install.sh`, and reads the one JSON object that the script prints for each
//! step. The script checks the files once more against the release's `SHA256SUMS`. The temporary folder is deleted
//! at the end, also after a failure.

use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::adapter::{self, DataUseMode};
use crate::apps::{self, App, Machine};
use crate::catalogue::{self, Catalogue, Program};
use crate::download::{Fetcher, fetch_checked};
use crate::logs::Log;
use crate::places::{Environment, System};
use crate::problem::{self, Problem};
use crate::service;

/// The engine's install script, as the engine release names it.
pub const SCRIPT: &str = "install_engine.py";
/// The Python that runs the script, the one the engine is built with.
pub const PYTHON_VERSION: &str = "3.12";
/// The exit code with which the script says that a refresh runs or waits.
const EXIT_BUSY: i32 = 3;
/// How long the suite installer tries to delete a runtime folder that a program still held.
const LEFTOVER_ATTEMPTS: u32 = 10;
const LEFTOVER_PAUSE: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Install {
        adapter: bool,
        login_start: bool,
    },
    Update {
        adapter: bool,
        wait: bool,
    },
    AdapterAdd,
    AdapterRemove,
    /// Registers the adapter with the Engine again.
    AdapterSetup,
    ClaudeDesktopAdd,
    LmStudioAdd,
    DataUse {
        mode: DataUseMode,
    },
    Remove {
        force: bool,
    },
    /// Removes the desktop app when it is installed, then the Engine.
    RemoveAll {
        force: bool,
    },
    AppInstall {
        app: App,
    },
    AppRemove {
        app: App,
    },
    SelfUpdate,
    /// Starts the Engine's service.
    ServiceStart,
    /// Stops the Engine's service; `force` stops it although a refresh runs or waits.
    ServiceStop {
        force: bool,
    },
    /// Stops the Engine's service and starts it again.
    ServiceRestart {
        force: bool,
    },
    /// Turns the start of the Engine at sign-in on or off.
    LoginStart {
        enabled: bool,
    },
}

impl Action {
    pub fn name(self) -> &'static str {
        match self {
            Self::Install { .. } => "install",
            Self::Update { .. } => "update",
            Self::AdapterAdd => "adapter-add",
            Self::AdapterRemove => "adapter-remove",
            Self::AdapterSetup => "adapter-setup",
            Self::ClaudeDesktopAdd => "claude-add",
            Self::LmStudioAdd => "lmstudio-add",
            Self::DataUse { .. } => "data-use",
            Self::Remove { .. } => "remove",
            Self::RemoveAll { .. } => "remove-all",
            Self::AppInstall { .. } => "app-install",
            Self::AppRemove { .. } => "app-remove",
            Self::SelfUpdate => "self-update",
            Self::ServiceStart => "service-start",
            Self::ServiceStop { .. } => "service-stop",
            Self::ServiceRestart { .. } => "service-restart",
            Self::LoginStart { .. } => "login-start",
        }
    }

    /// True when the action only asks the installed Engine to start, stop or change its start at sign-in. It needs
    /// no catalogue, so it also works without a network.
    pub fn is_service_action(self) -> bool {
        matches!(
            self,
            Self::ServiceStart
                | Self::ServiceStop { .. }
                | Self::ServiceRestart { .. }
                | Self::LoginStart { .. }
        )
    }

    /// True when the action changes an app, not the Engine.
    fn is_app_action(self) -> bool {
        matches!(
            self,
            Self::AppInstall { .. } | Self::AppRemove { .. } | Self::SelfUpdate
        )
    }

    /// True when the action only runs the adapter's own commands or edits an AI app's settings.
    fn is_adapter_host_action(self) -> bool {
        matches!(
            self,
            Self::AdapterSetup | Self::ClaudeDesktopAdd | Self::LmStudioAdd | Self::DataUse { .. }
        )
    }

    /// True when the action needs every file of the release, not only the script.
    fn needs_release(self) -> bool {
        matches!(
            self,
            Self::Install { .. } | Self::Update { .. } | Self::AdapterAdd
        )
    }
}

/// The script's arguments after `install_engine.py` for one action. `adapter_installed` says whether the live install
/// has the adapter: an update without the adapter then also removes it.
pub fn script_runs(
    action: Action,
    release: &Path,
    uv: &Path,
    adapter_installed: bool,
) -> Vec<Vec<OsString>> {
    let common = |command: &[&str]| -> Vec<OsString> {
        let mut args: Vec<OsString> =
            vec!["--json".into(), "--uv".into(), uv.as_os_str().to_owned()];
        args.extend(command.iter().map(OsString::from));
        args
    };
    let with_release = |mut args: Vec<OsString>| {
        args.push("--release-dir".into());
        args.push(release.as_os_str().to_owned());
        args
    };
    match action {
        Action::Install {
            adapter,
            login_start,
        } => {
            let mut args = with_release(common(&["install"]));
            if adapter {
                args.push("--adapter".into());
            }
            if !login_start {
                args.push("--no-login-start".into());
            }
            vec![args]
        }
        Action::Update { adapter, wait } => {
            let mut args = with_release(common(&["update"]));
            if adapter {
                args.push("--adapter".into());
            }
            if wait {
                args.push("--wait".into());
            }
            let mut runs = vec![args];
            if adapter_installed && !adapter {
                runs.push(common(&["adapter", "remove"]));
            }
            runs
        }
        Action::AdapterAdd => vec![with_release(common(&["adapter", "add"]))],
        Action::AdapterRemove => vec![common(&["adapter", "remove"])],
        Action::AppInstall { .. } | Action::AppRemove { .. } | Action::SelfUpdate => vec![],
        Action::AdapterSetup
        | Action::ClaudeDesktopAdd
        | Action::LmStudioAdd
        | Action::DataUse { .. }
        | Action::ServiceStart
        | Action::ServiceStop { .. }
        | Action::ServiceRestart { .. }
        | Action::LoginStart { .. } => vec![],
        Action::Remove { force } | Action::RemoveAll { force } => {
            let mut args = common(&["remove"]);
            if force {
                args.push("--force".into());
            }
            vec![args]
        }
    }
}

/// The environment `uv` runs the script in: the same folders as the engine's `install.sh`, inside the runtime folder.
pub fn uv_environment(environment: &Environment, runtime: &Path) -> Vec<(String, OsString)> {
    let mut variables: Vec<(String, OsString)> = environment
        .iter()
        .filter(|(name, _)| name.as_str() != "PYTHONPATH" && name.as_str() != "PYTHONHOME")
        .map(|(name, value)| (name.clone(), OsString::from(value)))
        .collect();
    variables.retain(|(name, _)| !name.starts_with("UV_"));
    variables.extend([
        (
            "UV_CACHE_DIR".to_string(),
            runtime.join("cache").into_os_string(),
        ),
        (
            "UV_PYTHON_INSTALL_DIR".to_string(),
            runtime.join("python").into_os_string(),
        ),
        ("UV_PYTHON_INSTALL_BIN".to_string(), OsString::from("0")),
        (
            "UV_PYTHON_PREFERENCE".to_string(),
            OsString::from("only-managed"),
        ),
    ]);
    variables
}

/// What the screen hears while an action runs.
pub trait Reporter: Send {
    /// A finished step: its name and fields, as the script reported it or as the suite installer names its own.
    fn step(&mut self, name: &str, fields: &Value);
}

/// Stops a running action: on request while it waits for a refresh, or at once when the window closes.
#[derive(Clone, Default)]
pub struct Canceller {
    inner: Arc<Mutex<CancelState>>,
}

#[derive(Default)]
struct CancelState {
    process: Option<u32>,
    waiting: bool,
    cancelled: bool,
}

impl Canceller {
    fn running(&self, process: Option<u32>) {
        if let Ok(mut state) = self.inner.lock() {
            state.process = process;
            state.waiting = false;
        }
    }

    fn set_waiting(&self) {
        if let Ok(mut state) = self.inner.lock() {
            state.waiting = true;
        }
    }

    fn is_cancelled(&self) -> bool {
        self.inner
            .lock()
            .map(|state| state.cancelled)
            .unwrap_or(false)
    }

    /// Stops the action when it waits for a refresh; returns whether it did. Outside the wait nothing stops, because
    /// stopping the script half way through a switch could leave the engine without a live version.
    pub fn cancel(&self) -> bool {
        let Ok(mut state) = self.inner.lock() else {
            return false;
        };
        if !state.waiting {
            return false;
        }
        state.cancelled = true;
        if let Some(process) = state.process {
            stop_process_tree(process);
        }
        true
    }

    /// Stops the running script at once, wherever it is, when the person closes the window anyway. Without this the
    /// script and the bundled `uv` would go on running after the window closed, and a new setup program could not
    /// replace `uv`.
    pub fn stop_now(&self) {
        let Ok(mut state) = self.inner.lock() else {
            return;
        };
        state.cancelled = true;
        if let Some(process) = state.process.take() {
            stop_process_tree(process);
        }
    }
}

/// Ends a process and every process it started: `uv`, the script's Python and the commands the script runs.
pub(crate) fn stop_process_tree(process: u32) {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("taskkill");
        command.args(["/T", "/F", "/PID", &process.to_string()]);
        command
    } else {
        let mut command = Command::new("kill");
        command.args(["-TERM", "--", &format!("-{process}")]);
        command
    };
    hide_window(&mut command);
    let _ = command.stdout(Stdio::null()).stderr(Stdio::null()).status();
}

#[cfg(windows)]
pub(crate) fn hide_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
pub(crate) fn hide_window(_command: &mut Command) {}

/// Starts the process in a group of its own, so that the whole group can be stopped.
#[cfg(unix)]
pub(crate) fn own_group(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

#[cfg(not(unix))]
pub(crate) fn own_group(_command: &mut Command) {}

/// Everything an action needs from this computer.
pub struct Setup {
    pub system: System,
    pub machine: Arc<dyn Machine>,
    /// The suite installer's own program, which `SelfUpdate` replaces.
    pub executable: PathBuf,
    pub runtime: PathBuf,
    pub logs: PathBuf,
    pub uv: Option<PathBuf>,
    pub environment: Environment,
    pub platform: &'static str,
    pub fetcher: Arc<dyn Fetcher>,
}

/// The end of an action.
#[derive(Debug, Clone, Serialize)]
pub struct Finished {
    pub action: &'static str,
    pub ok: bool,
    pub problem: Option<Problem>,
    /// The script's result object of the last run, when it reached one.
    pub result: Value,
    /// True when a step changed the `PATH`, so that a new terminal window is needed.
    pub path_changed: bool,
    pub log: String,
}

pub(crate) struct ScratchFolder(PathBuf);

impl ScratchFolder {
    pub(crate) fn path(&self) -> &Path {
        &self.0
    }

    pub(crate) fn new() -> Result<Self, Problem> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        let path = std::env::temp_dir().join(format!("ias-release-{}-{stamp}", std::process::id()));
        fs::create_dir_all(&path).map_err(|error| {
            Problem::new(problem::LOCAL_FILES, format!("{}: {error}", path.display()))
        })?;
        Ok(Self(path))
    }
}

impl Drop for ScratchFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Downloads the files the action needs and checks each one; returns the folder that holds them.
fn fetch_files(
    setup: &Setup,
    engine: &Program,
    action: Action,
    folder: &Path,
    log: &mut Log,
) -> Result<(), Problem> {
    let files = engine.files_for(setup.platform);
    if !files.iter().any(|file| file.name == SCRIPT) {
        return Err(Problem::new(
            problem::CATALOGUE_INVALID,
            format!("the engine in the catalogue has no {SCRIPT}"),
        ));
    }
    for file in files {
        if !action.needs_release() && file.name != SCRIPT {
            continue;
        }
        log.line(&format!("download {} ({})", file.url, file.sha256));
        fetch_checked(
            setup.fetcher.as_ref(),
            &file.url,
            &folder.join(&file.name),
            &file.sha256,
        )?;
    }
    Ok(())
}

/// What one script run ended with.
struct Run {
    code: Option<i32>,
    error: Option<(String, String)>,
    result: Value,
    path_changed: bool,
}

fn run_script(
    setup: &Setup,
    uv: &Path,
    script: &Path,
    args: &[OsString],
    reporter: &mut dyn Reporter,
    canceller: &Canceller,
    log: &Arc<Mutex<Log>>,
) -> Result<Run, Problem> {
    let mut command = Command::new(uv);
    command
        .args(["run", "--python", PYTHON_VERSION, "--no-project"])
        .arg(script)
        .args(args)
        .env_clear()
        .envs(uv_environment(&setup.environment, &setup.runtime))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_window(&mut command);
    own_group(&mut command);
    if let Ok(mut log) = log.lock() {
        log.line(&format!(
            "run {} {}",
            uv.display(),
            display_args(script, args)
        ));
    }
    let mut child: Child = start(&mut command)
        .map_err(|error| Problem::new(problem::UV_MISSING, format!("{}: {error}", uv.display())))?;
    canceller.running(Some(child.id()));
    let stderr = child.stderr.take();
    let stderr_log = Arc::clone(log);
    let stderr_thread = thread::spawn(move || {
        if let Some(mut stderr) = stderr {
            let mut text = String::new();
            let _ = stderr.read_to_string(&mut text);
            if let Ok(mut log) = stderr_log.lock() {
                for line in text.lines() {
                    log.line(&format!("stderr: {line}"));
                }
            }
        }
    });
    let mut run = Run {
        code: None,
        error: None,
        result: Value::Null,
        path_changed: false,
    };
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Ok(mut log) = log.lock() {
                log.line(&line);
            }
            let Ok(event) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            match event.get("event").and_then(Value::as_str) {
                Some("step") => {
                    let name = event
                        .get("step")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    if name == "waiting" {
                        canceller.set_waiting();
                    }
                    if name == "switched"
                        && event
                            .get("path_changed")
                            .and_then(Value::as_u64)
                            .unwrap_or(0)
                            > 0
                    {
                        run.path_changed = true;
                    }
                    reporter.step(name, &event);
                }
                Some("error") => {
                    let reason = event
                        .get("reason")
                        .and_then(Value::as_str)
                        .unwrap_or("failed");
                    let message = event
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    run.error = Some((reason.to_string(), message.to_string()));
                }
                Some("result") => run.result = event,
                _ => {}
            }
        }
    }
    let status = child.wait();
    let _ = stderr_thread.join();
    canceller.running(None);
    run.code = status.ok().and_then(|status| status.code());
    Ok(run)
}

fn display_args(script: &Path, args: &[OsString]) -> String {
    std::iter::once(script.as_os_str())
        .chain(args.iter().map(OsString::as_os_str))
        .map(|part| part.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Deletes a runtime folder that `ian service uninstall` could not delete because a program of it still ran.
fn remove_leftover_runtime(runtime: &Path, log: &Arc<Mutex<Log>>) -> bool {
    for _ in 0..LEFTOVER_ATTEMPTS {
        if !runtime.exists() {
            return true;
        }
        let _ = fs::remove_dir_all(runtime);
        if !runtime.exists() {
            return true;
        }
        thread::sleep(LEFTOVER_PAUSE);
    }
    if let Ok(mut log) = log.lock() {
        log.line(&format!(
            "the runtime folder {} could not be deleted completely",
            runtime.display()
        ));
    }
    !runtime.exists()
}

/// Runs `command` in a process group of its own and waits at most `time` for it. `input` goes to its standard
/// input. A command that takes longer is stopped, and the error says so.
pub(crate) fn output_within(
    command: &mut Command,
    input: &str,
    time: Duration,
) -> std::io::Result<Output> {
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_window(command);
    own_group(command);
    let mut child = start(command)?;
    let process = child.id();
    if let Some(mut stdin) = child.stdin.take() {
        // The command reads at most one line; a closed pipe is no failure.
        let _ = stdin.write_all(input.as_bytes());
    }
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(child.wait_with_output());
    });
    receiver.recv_timeout(time).unwrap_or_else(|_| {
        stop_process_tree(process);
        Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "the command did not answer in time",
        ))
    })
}

/// The file that says a script was stopped part way, so `uv`'s cache may hold a half-written package. It sits in the
/// suite folder, beside `logs`.
pub fn interruption_marker(logs: &Path) -> PathBuf {
    logs.with_file_name("uv-cache-interrupted")
}

/// Empties `uv`'s cache when a script was stopped part way: a package that `uv` was writing could otherwise break the
/// next install ("The wheel is invalid"). `uv` downloads what it needs again.
/// Starts `command`. Linux refuses to run a program while any process still holds a file handle that was opened to
/// write it ("Text file busy"). A program that was written a moment ago can meet this when another thread starts a
/// process at the same time, because that process holds a copy of the handle until it runs its own program. The
/// state ends within milliseconds, so the start is tried again a few times.
pub(crate) fn start(command: &mut Command) -> std::io::Result<Child> {
    let mut tries = 0;
    loop {
        match command.spawn() {
            Err(error)
                if error.kind() == std::io::ErrorKind::ExecutableFileBusy
                    && tries < BUSY_RETRIES =>
            {
                tries += 1;
                thread::sleep(BUSY_WAIT);
            }
            outcome => return outcome,
        }
    }
}

/// How many times a start is tried again after "Text file busy".
const BUSY_RETRIES: u32 = 20;
/// How long to wait before each new try.
const BUSY_WAIT: Duration = Duration::from_millis(25);

fn clean_cache_after_interruption(setup: &Setup, uv: &Path, log: &Arc<Mutex<Log>>) {
    let marker = interruption_marker(&setup.logs);
    if !marker.exists() {
        return;
    }
    let mut command = Command::new(uv);
    command
        .args(["cache", "clean"])
        .env_clear()
        .envs(uv_environment(&setup.environment, &setup.runtime))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    hide_window(&mut command);
    let cleaned = start(&mut command)
        .and_then(|mut child| child.wait())
        .is_ok_and(|status| status.success());
    if let Ok(mut log) = log.lock() {
        log.line(&format!(
            "a script was stopped part way before: uv cache clean {}",
            if cleaned { "done" } else { "failed" }
        ));
    }
    if cleaned {
        let _ = fs::remove_file(&marker);
    }
}

/// Runs one action to its end. It never panics on a failure: every failure is in the returned [`Finished`].
pub fn run_action(
    setup: &Setup,
    catalogue: &Catalogue,
    action: Action,
    adapter_installed: bool,
    reporter: &mut dyn Reporter,
    canceller: &Canceller,
) -> Finished {
    let log = Arc::new(Mutex::new(Log::start(&setup.logs, action.name())));
    let log_path = log
        .lock()
        .map(|log| log.path().display().to_string())
        .unwrap_or_default();
    let mut finished = Finished {
        action: action.name(),
        ok: false,
        problem: None,
        result: Value::Null,
        path_changed: false,
        log: log_path,
    };
    let outcome = if action.is_service_action() {
        run_service_steps(setup, action, reporter, &log, &mut finished)
    } else if action.is_app_action() {
        run_app_steps(setup, catalogue, action, reporter, &log, &mut finished)
    } else if action.is_adapter_host_action() {
        run_adapter_steps(setup, action, reporter, &log, &mut finished)
    } else {
        run_steps(
            setup,
            catalogue,
            action,
            adapter_installed,
            reporter,
            canceller,
            &log,
            &mut finished,
        )
    };
    match outcome {
        Ok(()) => finished.ok = true,
        Err(problem) => {
            if let Ok(mut log) = log.lock() {
                log.line(&format!("problem {problem}"));
            }
            finished.problem = Some(problem);
        }
    }
    finished
}

/// The steps of an action that starts or stops the Engine or changes its start at sign-in.
fn run_service_steps(
    setup: &Setup,
    action: Action,
    reporter: &mut dyn Reporter,
    log: &Arc<Mutex<Log>>,
    finished: &mut Finished,
) -> Result<(), Problem> {
    let note = |text: &str| {
        if let Ok(mut log) = log.lock() {
            log.line(text);
        }
    };
    note(&format!("action {}", action.name()));
    match action {
        Action::ServiceStart => {
            service::start_service(setup, &note)?;
            reporter.step("engine-started", &Value::Null);
        }
        Action::ServiceStop { force } => {
            service::stop_service(setup, force, &note)?;
            reporter.step("engine-stopped", &Value::Null);
        }
        Action::ServiceRestart { force } => {
            service::stop_service(setup, force, &note)?;
            reporter.step("engine-stopped", &Value::Null);
            service::start_service(setup, &note)?;
            reporter.step("engine-started", &Value::Null);
        }
        Action::LoginStart { enabled } => {
            service::set_login_start(setup, enabled, &note)?;
            reporter.step("login-start-changed", &Value::Null);
            finished.result = serde_json::json!({"login_start": enabled});
        }
        _ => {}
    }
    Ok(())
}

/// The steps of an action that sets up the adapter or connects an AI app to it.
fn run_adapter_steps(
    setup: &Setup,
    action: Action,
    reporter: &mut dyn Reporter,
    log: &Arc<Mutex<Log>>,
    finished: &mut Finished,
) -> Result<(), Problem> {
    if let Ok(mut log) = log.lock() {
        log.line(&format!("action {}", action.name()));
    }
    finished.result = match action {
        Action::AdapterSetup => {
            let result = adapter::set_up(setup);
            log_setup(log, &result);
            if !result.succeeded() {
                return Err(if result.outcome == "engine_too_old" {
                    Problem::new(problem::ADAPTER_OUTDATED, result.detail)
                } else {
                    Problem::new(
                        problem::ADAPTER_SETUP_FAILED,
                        format!("{}: {}", result.outcome, result.detail),
                    )
                });
            }
            reporter.step("adapter-set-up", &Value::Null);
            Value::Null
        }
        Action::ClaudeDesktopAdd => {
            let result = adapter::add_to_claude(setup)?;
            reporter.step("claude-added", &Value::Null);
            result
        }
        Action::LmStudioAdd => {
            let result = adapter::add_to_lm_studio(setup)?;
            reporter.step("lmstudio-opened", &Value::Null);
            result
        }
        Action::DataUse { mode } => {
            let result = adapter::change_data_use(setup, mode)?;
            reporter.step("data-use-changed", &Value::Null);
            result
        }
        _ => Value::Null,
    };
    Ok(())
}

fn log_setup(log: &Arc<Mutex<Log>>, result: &adapter::SetupResult) {
    if let Ok(mut log) = log.lock() {
        log.line(&format!(
            "adapter setup {}: {}",
            result.outcome, result.detail
        ));
    }
}

/// The steps of an action that changes an app, not the Engine.
fn run_app_steps(
    setup: &Setup,
    catalogue: &Catalogue,
    action: Action,
    reporter: &mut dyn Reporter,
    log: &Arc<Mutex<Log>>,
    finished: &mut Finished,
) -> Result<(), Problem> {
    if let Ok(mut log) = log.lock() {
        log.line(&format!(
            "action {} catalogue sequence {}",
            action.name(),
            catalogue.sequence
        ));
    }
    finished.result = match action {
        Action::AppInstall { app: App::Desktop } => {
            apps::install_desktop(setup, catalogue, reporter, log)?
        }
        Action::AppRemove { app: App::Desktop } => apps::remove_desktop(setup, reporter, log)?,
        Action::SelfUpdate => {
            apps::self_update(setup, catalogue, &setup.executable, reporter, log, true)?
        }
        _ => Value::Null,
    };
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn run_steps(
    setup: &Setup,
    catalogue: &Catalogue,
    action: Action,
    adapter_installed: bool,
    reporter: &mut dyn Reporter,
    canceller: &Canceller,
    log: &Arc<Mutex<Log>>,
    finished: &mut Finished,
) -> Result<(), Problem> {
    let uv = setup.uv.clone().ok_or_else(|| {
        Problem::new(
            problem::UV_MISSING,
            "the bundled uv is not beside the application",
        )
    })?;
    // Removing everything takes the desktop app away first. When that fails, the Engine stays.
    let action = match action {
        Action::RemoveAll { force } => {
            if apps::installed_desktop(setup).is_some() {
                apps::remove_desktop(setup, reporter, log)?;
            }
            Action::Remove { force }
        }
        other => other,
    };
    let engine = catalogue
        .program(catalogue::ENGINE)
        .ok_or_else(|| Problem::new(problem::CATALOGUE_INVALID, "the catalogue lists no engine"))?;
    let scratch = ScratchFolder::new()?;
    {
        let mut log = log
            .lock()
            .map_err(|_| Problem::new(problem::LOCAL_FILES, "the log is not available"))?;
        log.line(&format!(
            "action {} engine {} catalogue sequence {}",
            action.name(),
            engine.version,
            catalogue.sequence
        ));
        fetch_files(setup, engine, action, &scratch.0, &mut log)?;
    }
    reporter.step("files-checked", &Value::Null);
    clean_cache_after_interruption(setup, &uv, log);
    let script = scratch.0.join(SCRIPT);
    for args in script_runs(action, &scratch.0, &uv, adapter_installed) {
        let run = run_script(setup, &uv, &script, &args, reporter, canceller, log)?;
        finished.result = run.result;
        finished.path_changed |= run.path_changed;
        if canceller.is_cancelled() {
            return Err(Problem::new(
                problem::CANCELLED,
                "the person stopped the wait",
            ));
        }
        match run.code {
            Some(0) => {}
            Some(EXIT_BUSY) => {
                let message = run.error.map(|(_, message)| message).unwrap_or_default();
                return Err(Problem::new(problem::BUSY, message));
            }
            code => {
                let message = run
                    .error
                    .map(|(_, message)| message)
                    .unwrap_or_else(|| format!("the script ended with code {code:?}"));
                return Err(Problem::new(problem::SCRIPT_FAILED, message));
            }
        }
    }
    if matches!(
        action,
        Action::Install { adapter: true, .. }
            | Action::Update { adapter: true, .. }
            | Action::AdapterAdd
    ) {
        // The install and the update start the service, so the adapter can register right away. A failure of the
        // setup does not fail the install: the adapter's panel shows it, with a button to set up again.
        let result = adapter::set_up_after_change(setup, adapter::default_pause());
        log_setup(log, &result);
        if result.succeeded() {
            reporter.step("adapter-set-up", &Value::Null);
        }
        if let Value::Object(map) = &mut finished.result {
            map.insert("adapter_setup".into(), result.to_value());
        } else {
            finished.result = serde_json::json!({"adapter_setup": result.to_value()});
        }
    }
    if matches!(
        action,
        Action::AdapterRemove | Action::Remove { .. } | Action::RemoveAll { .. }
    ) && adapter::remove_from_claude(setup)
    {
        reporter.step("claude-removed", &Value::Null);
    }
    if matches!(action, Action::Remove { .. }) && setup.runtime.exists() {
        reporter.step("remove-leftovers", &Value::Null);
        remove_leftover_runtime(&setup.runtime, log);
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::catalogue::tests::test_folder;
    use crate::download::sha256_of;

    fn strings(runs: Vec<Vec<OsString>>) -> Vec<String> {
        runs.into_iter()
            .map(|args| {
                args.iter()
                    .map(|part| part.to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect()
    }

    #[test]
    fn each_action_runs_the_script_with_its_options() {
        let (release, uv) = (Path::new("R"), Path::new("U"));
        let runs = |action, adapter| strings(script_runs(action, release, uv, adapter));

        assert_eq!(
            runs(
                Action::Install {
                    adapter: true,
                    login_start: false
                },
                false
            ),
            ["--json --uv U install --release-dir R --adapter --no-login-start"]
        );
        assert_eq!(
            runs(
                Action::Install {
                    adapter: false,
                    login_start: true
                },
                false
            ),
            ["--json --uv U install --release-dir R"]
        );
        assert_eq!(
            runs(
                Action::Update {
                    adapter: true,
                    wait: true
                },
                true
            ),
            ["--json --uv U update --release-dir R --adapter --wait"]
        );
        assert_eq!(
            runs(
                Action::Update {
                    adapter: false,
                    wait: false
                },
                true
            ),
            [
                "--json --uv U update --release-dir R",
                "--json --uv U adapter remove"
            ]
        );
        assert_eq!(
            runs(Action::AdapterAdd, false),
            ["--json --uv U adapter add --release-dir R"]
        );
        assert_eq!(
            runs(Action::AdapterRemove, true),
            ["--json --uv U adapter remove"]
        );
        assert_eq!(
            runs(Action::Remove { force: true }, false),
            ["--json --uv U remove --force"]
        );
    }

    #[test]
    fn uv_keeps_its_files_in_the_runtime_folder() {
        let environment: Environment = [
            ("PYTHONPATH".to_string(), "x".to_string()),
            ("UV_INDEX_URL".to_string(), "https://elsewhere".to_string()),
            ("HOME".to_string(), "/home/a".to_string()),
        ]
        .into();
        let variables = uv_environment(&environment, Path::new("/r"));
        let get = |name: &str| {
            variables
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        };

        assert_eq!(get("PYTHONPATH"), None);
        assert_eq!(get("UV_INDEX_URL"), None);
        assert_eq!(get("HOME"), Some("/home/a".into()));
        assert_eq!(
            get("UV_CACHE_DIR"),
            Some(Path::new("/r").join("cache").into_os_string())
        );
        assert_eq!(
            get("UV_PYTHON_INSTALL_DIR"),
            Some(Path::new("/r").join("python").into_os_string())
        );
        assert_eq!(get("UV_PYTHON_PREFERENCE"), Some("only-managed".into()));
    }

    struct Files(Vec<(&'static str, &'static [u8])>);

    impl Fetcher for Files {
        fn fetch(&self, url: &str, destination: &Path, _max: u64) -> Result<(), Problem> {
            let name = url.rsplit('/').next().unwrap_or_default();
            let body = self
                .0
                .iter()
                .find(|(file, _)| *file == name)
                .map(|(_, body)| *body)
                .ok_or_else(|| Problem::new(problem::DOWNLOAD_FAILED, url.to_string()))?;
            fs::write(destination, body)
                .map_err(|error| Problem::new(problem::LOCAL_FILES, error.to_string()))
        }
    }

    struct Steps(Vec<String>);

    impl Reporter for Steps {
        fn step(&mut self, name: &str, _fields: &Value) {
            self.0.push(name.to_string());
        }
    }

    fn catalogue_for(files: &[(&str, &[u8])], folder: &Path) -> Catalogue {
        let entries = files
            .iter()
            .map(|(name, body)| {
                let path = folder.join(format!("hash-{name}"));
                fs::write(&path, body).unwrap();
                format!(
                    r#"{{"name": "{name}", "url": "https://example.test/{name}", "sha256": "{}"}}"#,
                    sha256_of(&path).unwrap()
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let text = format!(
            r#"{{"format": 1, "sequence": 1, "published": "x", "programs": [{{"id": "engine", "name": "E", "version": "0.2.0a14", "files": [{entries}]}}]}}"#
        );
        catalogue::parse(text.as_bytes()).unwrap()
    }

    fn setup(
        folder: &Path,
        files: Vec<(&'static str, &'static [u8])>,
        uv: Option<PathBuf>,
    ) -> Setup {
        Setup {
            system: System::Linux,
            machine: Arc::new(apps::RealMachine),
            executable: PathBuf::new(),
            runtime: folder.join("runtime"),
            logs: folder.join("logs"),
            uv,
            environment: Environment::new(),
            platform: "linux-x86_64",
            fetcher: Arc::new(Files(files)),
        }
    }

    #[cfg(unix)]
    pub(crate) struct Silent;

    #[cfg(unix)]
    impl Reporter for Silent {
        fn step(&mut self, _name: &str, _fields: &Value) {}
    }

    /// Copies the file that a `file://` address names.
    struct LocalFiles;

    impl Fetcher for LocalFiles {
        fn fetch(&self, url: &str, destination: &Path, _max: u64) -> Result<(), Problem> {
            let source = apps::file_url_path(url)
                .ok_or_else(|| Problem::new(problem::DOWNLOAD_FAILED, url.to_string()))?;
            fs::copy(source, destination)
                .map(|_| ())
                .map_err(|error| Problem::new(problem::DOWNLOAD_FAILED, error.to_string()))
        }
    }

    /// A setup for app tests: a home folder of its own, so that nothing of the real user changes.
    pub(crate) fn fake_setup(folder: &Path, system: System) -> Setup {
        let home = folder.join("home");
        fs::create_dir_all(&home).unwrap();
        let name = if system == System::Windows {
            "USERPROFILE"
        } else {
            "HOME"
        };
        let mut environment = Environment::new();
        environment.insert(name.to_string(), home.display().to_string());
        Setup {
            system,
            machine: Arc::new(apps::RealMachine),
            executable: PathBuf::new(),
            runtime: folder.join("runtime"),
            logs: folder.join("logs"),
            uv: None,
            environment,
            platform: match system {
                System::Windows => "windows-x86_64",
                System::MacOs => "macos-aarch64",
                System::Linux => "linux-x86_64",
            },
            fetcher: Arc::new(LocalFiles),
        }
    }

    #[cfg(unix)]
    pub(crate) fn scratch_log(folder: &Path) -> Arc<Mutex<Log>> {
        Arc::new(Mutex::new(Log::start(&folder.join("test-logs"), "test")))
    }

    #[test]
    fn a_file_that_differs_from_the_catalogue_stops_the_action_before_any_run() {
        let folder = test_folder("mismatch");
        let catalogue = catalogue_for(
            &[("install_engine.py", b"print(1)"), ("SHA256SUMS", b"x")],
            &folder,
        );
        let setup = setup(
            &folder,
            vec![
                ("install_engine.py", b"print(1)"),
                ("SHA256SUMS", b"changed"),
            ],
            Some(PathBuf::from("/no/uv")),
        );
        let mut steps = Steps(Vec::new());

        let finished = run_action(
            &setup,
            &catalogue,
            Action::Install {
                adapter: false,
                login_start: true,
            },
            false,
            &mut steps,
            &Canceller::default(),
        );

        assert!(!finished.ok);
        assert_eq!(finished.problem.unwrap().reason, problem::CHECKSUM_MISMATCH);
        assert!(steps.0.is_empty());
        assert!(
            fs::read_to_string(&finished.log)
                .unwrap()
                .contains("problem checksum_mismatch")
        );
    }

    #[test]
    fn without_the_bundled_uv_nothing_runs() {
        let folder = test_folder("no-uv");
        let catalogue = catalogue_for(&[("install_engine.py", b"print(1)")], &folder);
        let setup = setup(&folder, vec![("install_engine.py", b"print(1)")], None);

        let finished = run_action(
            &setup,
            &catalogue,
            Action::Remove { force: false },
            false,
            &mut Steps(Vec::new()),
            &Canceller::default(),
        );

        assert_eq!(finished.problem.unwrap().reason, problem::UV_MISSING);
    }

    #[test]
    fn a_cancel_outside_the_wait_does_nothing() {
        let canceller = Canceller::default();
        assert!(!canceller.cancel());
        canceller.set_waiting();
        assert!(canceller.cancel());
        assert!(canceller.is_cancelled());
    }

    #[cfg(unix)]
    #[test]
    fn closing_the_window_stops_the_script_and_its_children() {
        let mut command = Command::new("sh");
        command.args(["-c", "sleep 30 & sleep 30; wait"]);
        own_group(&mut command);
        let mut child = command.spawn().unwrap();
        let canceller = Canceller::default();
        canceller.running(Some(child.id()));

        canceller.stop_now();

        let status = child.wait().unwrap();
        assert!(!status.success());
        assert!(canceller.is_cancelled());
    }

    /// A stand-in for `uv`: a shell script that prints what the real script would, and exits with a given code.
    #[cfg(unix)]
    fn fake_uv(folder: &Path, lines: &str, code: i32) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = folder.join("fake-uv");
        fs::write(
            &path,
            format!("#!/bin/sh\ncat <<'END'\n{lines}\nEND\necho 'progress' >&2\nexit {code}\n"),
        )
        .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[cfg(unix)]
    #[test]
    fn the_script_steps_reach_the_screen_and_the_result_is_kept() {
        let folder = test_folder("fake-run");
        let catalogue = catalogue_for(&[("install_engine.py", b"print(1)")], &folder);
        let lines = r#"{"event": "step", "step": "engine-built", "install": "0.2.0a14-1"}
{"event": "step", "step": "switched", "install": "0.2.0a14-1", "path_changed": 1}
{"event": "result", "ok": true, "engine_version": "0.2.0a14", "bin_folder": "/r/bin"}"#;
        let uv = fake_uv(&folder, lines, 0);
        let setup = setup(&folder, vec![("install_engine.py", b"print(1)")], Some(uv));
        let mut steps = Steps(Vec::new());

        let finished = run_action(
            &setup,
            &catalogue,
            Action::AdapterRemove,
            true,
            &mut steps,
            &Canceller::default(),
        );

        assert!(finished.ok, "{finished:?}");
        assert_eq!(steps.0, ["files-checked", "engine-built", "switched"]);
        assert!(finished.path_changed);
        assert_eq!(finished.result["bin_folder"], "/r/bin");
        assert!(
            fs::read_to_string(&finished.log)
                .unwrap()
                .contains("stderr: progress")
        );
    }

    #[cfg(unix)]
    #[test]
    fn after_a_stopped_script_the_next_action_empties_the_uv_cache_once() {
        use std::os::unix::fs::PermissionsExt;
        let folder = test_folder("cache-clean");
        let catalogue = catalogue_for(&[("install_engine.py", b"print(1)")], &folder);
        let calls = folder.join("calls");
        let uv = folder.join("recording-uv");
        fs::write(
            &uv,
            format!(
                "#!/bin/sh\necho \"$1 $2\" >> '{}'\necho '{{\"event\": \"result\", \"ok\": true}}'\n",
                calls.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&uv, fs::Permissions::from_mode(0o755)).unwrap();
        let setup = setup(&folder, vec![("install_engine.py", b"print(1)")], Some(uv));
        let marker = interruption_marker(&setup.logs);
        fs::write(&marker, "").unwrap();

        for _ in 0..2 {
            let finished = run_action(
                &setup,
                &catalogue,
                Action::AdapterRemove,
                true,
                &mut Steps(Vec::new()),
                &Canceller::default(),
            );
            assert!(finished.ok, "{finished:?}");
        }

        assert!(!marker.exists());
        let calls = fs::read_to_string(&calls).unwrap();
        assert_eq!(calls.matches("cache clean").count(), 1, "{calls}");
        assert_eq!(calls.matches("run --python").count(), 2, "{calls}");
    }

    #[cfg(unix)]
    #[test]
    fn exit_code_3_means_a_refresh_runs_and_another_code_shows_the_scripts_line() {
        let folder = test_folder("fake-busy");
        let catalogue = catalogue_for(&[("install_engine.py", b"print(1)")], &folder);
        let busy =
            r#"{"event": "error", "reason": "refresh_in_progress", "message": "A refresh runs."}"#;
        let failed =
            r#"{"event": "error", "reason": "failed", "message": "No engine is installed."}"#;

        for (lines, code, reason, message) in [
            (busy, 3, problem::BUSY, "A refresh runs."),
            (failed, 1, problem::SCRIPT_FAILED, "No engine is installed."),
        ] {
            let uv = fake_uv(&folder, lines, code);
            let setup = setup(&folder, vec![("install_engine.py", b"print(1)")], Some(uv));
            let finished = run_action(
                &setup,
                &catalogue,
                Action::AdapterRemove,
                true,
                &mut Steps(Vec::new()),
                &Canceller::default(),
            );
            let problem = finished.problem.unwrap();
            assert_eq!((problem.reason, problem.detail.as_str()), (reason, message));
        }
    }

    /// A machine that says whether the desktop app runs.
    #[cfg(unix)]
    struct Running(bool);

    #[cfg(unix)]
    impl Machine for Running {
        fn run(&self, _program: &str, _args: &[OsString]) -> std::io::Result<apps::Ran> {
            Ok(apps::Ran {
                code: i32::from(!self.0),
                stdout: String::new(),
            })
        }
    }

    /// Makes the desktop app look installed through the Linux record.
    #[cfg(unix)]
    fn install_fake_desktop(setup: &mut Setup, folder: &Path) {
        let home = folder.join("home");
        fs::create_dir_all(&home).unwrap();
        setup
            .environment
            .insert("HOME".to_string(), home.display().to_string());
        let suite = crate::places::suite_folder(&setup.environment, System::Linux);
        fs::create_dir_all(suite.join("apps")).unwrap();
        let file = suite
            .join("apps")
            .join("investment-analysis-desktop.AppImage");
        fs::write(&file, "x").unwrap();
        fs::write(
            suite.join("apps.json"),
            format!(
                r#"{{"desktop": {{"version": "0.1.0", "file": {:?}}}}}"#,
                file.display().to_string()
            ),
        )
        .unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn removing_everything_removes_the_desktop_app_first_and_keeps_the_engine_when_it_runs() {
        let folder = test_folder("remove-all");
        let catalogue = catalogue_for(&[("install_engine.py", b"print(1)")], &folder);
        let uv = fake_uv(&folder, r#"{"event": "step", "step": "uninstalled"}"#, 0);
        let mut setup = setup(&folder, vec![("install_engine.py", b"print(1)")], Some(uv));
        install_fake_desktop(&mut setup, &folder);

        // The desktop app runs: nothing is removed and the Engine's script does not start.
        setup.machine = Arc::new(Running(true));
        let mut steps = Steps(Vec::new());
        let finished = run_action(
            &setup,
            &catalogue,
            Action::RemoveAll { force: false },
            false,
            &mut steps,
            &Canceller::default(),
        );
        assert_eq!(finished.problem.unwrap().reason, problem::APP_RUNNING);
        assert!(steps.0.is_empty(), "{:?}", steps.0);
        assert!(apps::installed_desktop(&setup).is_some());

        // The desktop app is closed: it goes first, then the Engine's script runs.
        setup.machine = Arc::new(Running(false));
        let mut steps = Steps(Vec::new());
        let finished = run_action(
            &setup,
            &catalogue,
            Action::RemoveAll { force: false },
            false,
            &mut steps,
            &Canceller::default(),
        );
        assert!(finished.ok, "{finished:?}");
        assert_eq!(steps.0, ["app-removed", "files-checked", "uninstalled"]);
        assert!(apps::installed_desktop(&setup).is_none());
    }
}
