//! The Suite Manager, earlier named the suite installer: it installs, updates and removes the Investment Analysis
//! Engine and its apps, and starts and stops the Engine's service.
//!
//! The Rust side does every download, check and install step. The screen asks for an overview, starts one action
//! at a time, and listens for its `progress` and `finished` events.

mod actions;
mod adapter;
mod apps;
mod care;
mod catalogue;
mod download;
mod logs;
mod moved;
mod places;
mod problem;
mod service;
mod source;
mod version;
// The fallback runs only on Windows; the tests also run elsewhere.
#[cfg(any(windows, test))]
mod webview2;

#[cfg(test)]
mod real_install;

use std::cmp::Ordering;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter, State, WindowEvent};

use actions::{Action, Canceller, Finished, Reporter, Setup};
use apps::{InstalledApp, RealMachine};
use catalogue::Catalogue;
use download::HttpFetcher;
use places::{InstalledEngine, System};
use problem::Problem;

/// The prefix of the adapter's wheel in the engine release.
const ADAPTER_WHEEL_PREFIX: &str = "investment_analysis_mcp-";

#[derive(Default)]
struct Shared {
    catalogue: Mutex<Option<Catalogue>>,
    running: Mutex<bool>,
    canceller: Canceller,
    last_log: Mutex<Option<PathBuf>>,
}

/// What the Programs screen shows.
#[derive(Debug, Clone, Serialize)]
struct Overview {
    platform: &'static str,
    runtime_folder: String,
    installed: Option<InstalledEngine>,
    /// The engine version in the catalogue, when a catalogue was read.
    newest: Option<String>,
    /// True when the catalogue's engine release holds the adapter.
    adapter_available: bool,
    /// How the installed engine compares with the catalogue's: `older`, `same`, `newer`, or `null` when either is
    /// missing.
    installed_is: Option<&'static str>,
    /// The adapter's state, when the adapter is installed.
    adapter: Option<adapter::AdapterOverview>,
    desktop: DesktopOverview,
    suite: SuiteOverview,
    problem: Option<Problem>,
}

/// The desktop app's row.
#[derive(Debug, Clone, Serialize)]
struct DesktopOverview {
    installed: Option<InstalledApp>,
    newest: Option<String>,
    /// `older`, `same`, `newer`, or `null` when either version is missing.
    installed_is: Option<&'static str>,
    /// True when the catalogue lists a desktop package for this computer.
    available: bool,
    /// The oldest Engine the app works with, from the catalogue.
    minimum_engine: Option<String>,
    /// True when the installed Engine is at least `minimum_engine`.
    engine_ok: bool,
}

/// The suite installer's own row.
#[derive(Debug, Clone, Serialize)]
struct SuiteOverview {
    /// The running version.
    version: &'static str,
    newest: Option<String>,
    /// True when the catalogue lists a newer suite installer for this computer.
    update_available: bool,
    /// True when this program can replace itself where it runs.
    can_update_here: bool,
    /// True when a self-update ran before this start and this program is not the version that it should have installed.
    update_failed: bool,
}

fn setup_for_this_computer() -> Setup {
    let environment = places::environment();
    let system = System::this();
    Setup {
        system,
        machine: Arc::new(RealMachine),
        executable: std::env::current_exe().unwrap_or_default(),
        runtime: places::runtime_folder(&environment, system),
        logs: places::suite_folder(&environment, system).join("logs"),
        uv: places::bundled_uv(&environment),
        platform: catalogue::current_platform(),
        environment,
        fetcher: Arc::new(HttpFetcher),
    }
}

/// True when a self-update should have installed `expected` but the running program is older. A running version that
/// equals or exceeds the expected one is no failure, for example after a person installed the program again by hand.
fn self_update_failed(expected: &str, running: &str) -> bool {
    version::compare_versions(running, expected.trim()) == Some(Ordering::Less)
}

fn read_overview(shared: &Shared) -> Overview {
    let setup = setup_for_this_computer();
    let suite = places::suite_folder(&setup.environment, System::this());
    let address = source::catalogue_address(&setup.environment);
    let fetched = source::fetch_catalogue(
        setup.fetcher.as_ref(),
        &address,
        &suite,
        &suite.join("download"),
    );
    apps::write_suite_record(&setup, &setup.executable);
    // A package that a self-update left for the new program to use is not needed any more.
    let _ = std::fs::remove_dir_all(apps::self_update_folder(&setup));
    // A self-update leaves the version it should have installed. A different running version means it failed.
    let marker = apps::self_update_marker(&setup);
    let expected = std::fs::read_to_string(&marker).ok();
    let _ = std::fs::remove_file(&marker);
    let update_failed = expected
        .as_deref()
        .is_some_and(|version| self_update_failed(version, env!("CARGO_PKG_VERSION")));
    let mut overview = Overview {
        platform: setup.platform,
        runtime_folder: setup.runtime.display().to_string(),
        installed: places::installed_engine(&setup.runtime),
        newest: None,
        adapter_available: false,
        installed_is: None,
        adapter: None,
        desktop: DesktopOverview {
            installed: apps::installed_desktop(&setup),
            newest: None,
            installed_is: None,
            available: false,
            minimum_engine: None,
            engine_ok: false,
        },
        suite: SuiteOverview {
            version: env!("CARGO_PKG_VERSION"),
            newest: None,
            update_available: false,
            can_update_here: apps::self_target(&setup, &setup.executable).is_some(),
            update_failed,
        },
        problem: None,
    };
    match fetched {
        Ok(catalogue) => {
            if let Some(engine) = catalogue.program(catalogue::ENGINE) {
                overview.newest = Some(engine.version.clone());
                overview.adapter_available = engine
                    .files_for(setup.platform)
                    .iter()
                    .any(|file| file.name.starts_with(ADAPTER_WHEEL_PREFIX));
            }
            if let Some(desktop) = catalogue.program(apps::DESKTOP) {
                overview.desktop.newest = Some(desktop.version.clone());
                overview.desktop.available = apps::package_file(desktop, setup.platform).is_ok();
                overview.desktop.minimum_engine =
                    Some(desktop.minimum_engine.clone()).filter(|text| !text.is_empty());
                overview.desktop.engine_ok = apps::engine_is_enough(&setup, desktop).is_ok();
            }
            if let Some(suite) = catalogue.program(apps::SUITE) {
                overview.suite.newest = Some(suite.version.clone());
                overview.suite.update_available = !update_failed
                    && apps::package_file(suite, setup.platform).is_ok()
                    && version::compare_versions(&suite.version, env!("CARGO_PKG_VERSION"))
                        == Some(Ordering::Greater);
            }
            if let Ok(mut stored) = shared.catalogue.lock() {
                *stored = Some(catalogue);
            }
        }
        Err(problem) => overview.problem = Some(problem),
    }
    if let (Some(installed), Some(newest)) = (&overview.installed, &overview.newest) {
        overview.installed_is =
            version::compare_versions(&installed.version, newest).map(|ordering| match ordering {
                Ordering::Less => "older",
                Ordering::Equal => "same",
                Ordering::Greater => "newer",
            });
    }
    if let (Some(installed), Some(newest)) = (&overview.desktop.installed, &overview.desktop.newest)
    {
        overview.desktop.installed_is =
            version::compare_versions(&installed.version, newest).map(|ordering| match ordering {
                Ordering::Less => "older",
                Ordering::Equal => "same",
                Ordering::Greater => "newer",
            });
    }
    if overview
        .installed
        .as_ref()
        .is_some_and(|engine| engine.adapter)
    {
        overview.adapter = Some(adapter::overview(&setup));
    }
    overview
}

/// The address of the documentation website: the `docs` folder of the suite's GitHub Pages site.
const DOCUMENTATION_URL: &str = "https://peterpontbriand.github.io/investment-analysis-suite/docs/";

/// What happened when the installer tried to open the documentation website.
#[derive(Debug, Clone, Serialize)]
struct DocumentationOpened {
    /// False when the system refused to open the address.
    opened: bool,
    /// The address, so that the screen can show it when it did not open.
    url: &'static str,
}

/// Opens the documentation website with the system's browser. It opens only the fixed address above.
#[tauri::command]
async fn open_documentation() -> DocumentationOpened {
    let opened = tauri::async_runtime::spawn_blocking(|| {
        adapter::open_link(System::this(), DOCUMENTATION_URL).unwrap_or(false)
    })
    .await
    .unwrap_or(false);
    DocumentationOpened {
        opened,
        url: DOCUMENTATION_URL,
    }
}

#[tauri::command]
async fn adapter_lines(state: State<'_, Arc<Shared>>) -> Result<String, Problem> {
    let shared = Arc::clone(&state);
    let busy = action_running(&shared);
    if busy {
        return Err(Problem::new(problem::ALREADY_RUNNING, "an action runs"));
    }
    tauri::async_runtime::spawn_blocking(|| {
        adapter::lines_for_other_apps(&setup_for_this_computer())
    })
    .await
    .map_err(|error| Problem::new(problem::LOCAL_FILES, error.to_string()))?
}

/// The state of the Engine's service; `null` when no Engine is installed.
#[tauri::command]
async fn engine_service() -> Result<Option<service::ServiceState>, Problem> {
    tauri::async_runtime::spawn_blocking(|| service::read_state(&setup_for_this_computer()))
        .await
        .map_err(|error| Problem::new(problem::LOCAL_FILES, error.to_string()))?
}

/// Opens an installed app.
#[tauri::command]
async fn open_app(app: apps::App) -> Result<apps::Opened, Problem> {
    tauri::async_runtime::spawn_blocking(move || match app {
        apps::App::Desktop => apps::open_desktop(&setup_for_this_computer()),
    })
    .await
    .map_err(|error| Problem::new(problem::LOCAL_FILES, error.to_string()))?
}

/// Marks that an action runs; refuses when one already does.
fn claim(shared: &Shared) -> Result<(), Problem> {
    let mut running = shared
        .running
        .lock()
        .map_err(|_| Problem::new(problem::ALREADY_RUNNING, "the state is not available"))?;
    if *running {
        return Err(Problem::new(
            problem::ALREADY_RUNNING,
            "another action runs",
        ));
    }
    *running = true;
    Ok(())
}

fn release(shared: &Shared) {
    if let Ok(mut running) = shared.running.lock() {
        *running = false;
    }
}

/// Reads or changes the Engine's settings and data. A change runs alone, and the window asks before it closes.
#[tauri::command]
async fn engine_care(
    request: care::Request,
    state: State<'_, Arc<Shared>>,
) -> Result<Value, Problem> {
    let shared = Arc::clone(&state);
    let changes = request.changes();
    if changes {
        claim(&shared)?;
    }
    let working = Arc::clone(&shared);
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        let setup = setup_for_this_computer();
        // A read writes no log, so that opening a screen does not push out the logs of real actions.
        if !request.changes() {
            return care::answer(&setup, &request, &|_| {});
        }
        let log = Mutex::new(logs::Log::start(&setup.logs, request.name()));
        let note = |text: &str| {
            if let Ok(mut log) = log.lock() {
                log.line(text);
            }
        };
        let outcome = care::answer(&setup, &request, &note);
        if let Err(problem) = &outcome {
            note(&format!("problem {}", problem.reason));
        }
        if let Ok(mut last) = working.last_log.lock()
            && let Ok(log) = log.lock()
        {
            *last = Some(log.path().to_path_buf());
        }
        outcome
    })
    .await;
    if changes {
        release(&shared);
    }
    outcome.map_err(|error| Problem::new(problem::LOCAL_FILES, error.to_string()))?
}

/// The folder that holds the Suite Manager's log files and diagnostic reports.
#[tauri::command]
fn log_folder() -> String {
    setup_for_this_computer().logs.display().to_string()
}

/// Shows that folder in the system's file manager. It opens only that folder.
#[tauri::command]
async fn open_log_folder() -> bool {
    tauri::async_runtime::spawn_blocking(|| {
        let folder = setup_for_this_computer().logs;
        std::fs::create_dir_all(&folder).is_ok()
            && adapter::open_folder(System::this(), &folder).is_ok()
    })
    .await
    .unwrap_or(false)
}

/// The folder that holds the Engine's log.
#[tauri::command]
fn engine_log_folder() -> String {
    places::engine_log_folder(&places::environment(), System::this())
        .display()
        .to_string()
}

/// Shows the Engine's log folder in the system's file manager. It does not make the folder.
#[tauri::command]
async fn open_engine_log_folder() -> bool {
    tauri::async_runtime::spawn_blocking(|| {
        let system = System::this();
        let folder = places::engine_log_folder(&places::environment(), system);
        folder.is_dir() && adapter::open_folder(system, &folder).is_ok()
    })
    .await
    .unwrap_or(false)
}

#[tauri::command]
async fn overview(state: State<'_, Arc<Shared>>) -> Result<Overview, Problem> {
    let shared = Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move || read_overview(&shared))
        .await
        .map_err(|error| Problem::new(problem::LOCAL_FILES, error.to_string()))
}

#[derive(Clone, Serialize)]
struct Progress {
    step: String,
    fields: Value,
}

struct EmitSteps(AppHandle);

impl Reporter for EmitSteps {
    fn step(&mut self, name: &str, fields: &Value) {
        let _ = self.0.emit(
            "progress",
            Progress {
                step: name.to_string(),
                fields: fields.clone(),
            },
        );
    }
}

#[tauri::command]
fn start_action(
    action: Action,
    app: AppHandle,
    state: State<'_, Arc<Shared>>,
) -> Result<(), Problem> {
    let shared = Arc::clone(&state);
    let catalogue = shared
        .catalogue
        .lock()
        .ok()
        .and_then(|stored| stored.clone())
        // Starting and stopping the Engine needs no list of apps.
        .or_else(|| action.is_service_action().then(Catalogue::default))
        .ok_or_else(|| Problem::new(problem::CATALOGUE_UNREACHABLE, "no catalogue was read yet"))?;
    claim(&shared)?;
    thread::spawn(move || {
        let setup = setup_for_this_computer();
        let adapter_installed =
            places::installed_engine(&setup.runtime).is_some_and(|engine| engine.adapter);
        let mut reporter = EmitSteps(app.clone());
        let finished: Finished = actions::run_action(
            &setup,
            &catalogue,
            action,
            adapter_installed,
            &mut reporter,
            &shared.canceller,
        );
        if let Ok(mut last) = shared.last_log.lock() {
            *last = Some(PathBuf::from(&finished.log));
        }
        release(&shared);
        let restarting = finished.ok && matches!(action, Action::SelfUpdate);
        let _ = app.emit("finished", finished);
        if restarting {
            // The new program starts a moment after this one ends; the screen shows the result until then.
            thread::sleep(Duration::from_secs(2));
            app.exit(0);
        }
    });
    Ok(())
}

#[tauri::command]
fn cancel_wait(state: State<'_, Arc<Shared>>) -> bool {
    state.canceller.cancel()
}

#[tauri::command]
fn log_text(state: State<'_, Arc<Shared>>) -> String {
    state
        .last_log
        .lock()
        .ok()
        .and_then(|last| last.clone())
        .map(|path| logs::read(&path))
        .unwrap_or_default()
}

/// Closes the window although an action runs, after the person confirmed it on the screen. The running script stops
/// first, so that no process of the suite installer outlives the window.
#[tauri::command]
fn close_anyway(app: AppHandle, state: State<'_, Arc<Shared>>) {
    let marker = actions::interruption_marker(&setup_for_this_computer().logs);
    if let Some(folder) = marker.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let _ = std::fs::write(&marker, "");
    state.canceller.stop_now();
    app.exit(0);
}

/// True while an action runs.
fn action_running(shared: &Shared) -> bool {
    shared
        .running
        .lock()
        .map(|running| *running)
        .unwrap_or(false)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if !cfg!(debug_assertions)
        && std::env::current_exe()
            .is_ok_and(|executable| moved::finish(System::this(), &executable))
    {
        return;
    }
    #[cfg(windows)]
    webview2::apply();
    let shared = Arc::new(Shared::default());
    let watched = Arc::clone(&shared);
    tauri::Builder::default()
        .manage(shared)
        // While an action runs, the window asks before it closes: the screen shows the question.
        .on_window_event(move |window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event
                && action_running(&watched)
            {
                api.prevent_close();
                let _ = window.emit("close-requested", ());
            }
        })
        .invoke_handler(tauri::generate_handler![
            overview,
            adapter_lines,
            engine_service,
            start_action,
            cancel_wait,
            log_text,
            open_documentation,
            open_app,
            engine_care,
            log_folder,
            open_log_folder,
            engine_log_folder,
            open_engine_log_folder,
            close_anyway
        ])
        .run(tauri::generate_context!())
        .expect("error while running the suite installer");
}

#[cfg(test)]
mod tests {
    use super::{DOCUMENTATION_URL, self_update_failed};

    #[test]
    fn an_update_failed_only_when_the_running_program_is_older_than_expected() {
        assert!(self_update_failed("0.2.0", "0.1.0"));
        assert!(self_update_failed("0.2.0\n", "0.1.0"));
    }

    #[test]
    fn a_running_program_that_equals_or_exceeds_the_expected_version_is_no_failure() {
        assert!(!self_update_failed("0.1.0", "0.1.0"));
        assert!(!self_update_failed("0.1.0\r\n", "0.1.0"));
        assert!(!self_update_failed("0.1.0", "0.2.0"));
    }

    #[test]
    fn an_unreadable_expected_version_is_no_failure() {
        assert!(!self_update_failed("", "0.1.0"));
        assert!(!self_update_failed("not a version", "0.1.0"));
    }

    #[test]
    fn the_documentation_address_is_the_docs_folder_of_the_suite_pages_site() {
        assert_eq!(
            DOCUMENTATION_URL,
            "https://peterpontbriand.github.io/investment-analysis-suite/docs/"
        );
    }
}
