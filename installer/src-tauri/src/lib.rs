//! The suite installer: it installs, updates and removes the Investment Analysis Engine and its MCP adapter.
//!
//! The Rust side does every download, check and install step. The screen asks for an overview, starts one action
//! at a time, and listens for its `progress` and `finished` events.

mod actions;
mod catalogue;
mod download;
mod logs;
mod places;
mod problem;
mod source;
mod version;

#[cfg(test)]
mod real_install;

use std::cmp::Ordering;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter, State, WindowEvent};

use actions::{Action, Canceller, Finished, Reporter, Setup};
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
    problem: Option<Problem>,
}

fn setup_for_this_computer() -> Setup {
    let environment = places::environment();
    let system = System::this();
    Setup {
        runtime: places::runtime_folder(&environment, system),
        logs: places::suite_folder(&environment, system).join("logs"),
        uv: places::bundled_uv(&environment),
        platform: catalogue::current_platform(),
        environment,
        fetcher: Arc::new(HttpFetcher),
    }
}

fn read_overview(shared: &Shared) -> Overview {
    let setup = setup_for_this_computer();
    let suite = places::suite_folder(&setup.environment, System::this());
    let address = source::catalogue_address(&setup.environment);
    let fetched = source::fetch_catalogue(
        setup.fetcher.as_ref(),
        &address,
        &suite.join("catalogue-sequence"),
        &suite.join("download"),
    );
    let mut overview = Overview {
        platform: setup.platform,
        runtime_folder: setup.runtime.display().to_string(),
        installed: places::installed_engine(&setup.runtime),
        newest: None,
        adapter_available: false,
        installed_is: None,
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
    overview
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
        .ok_or_else(|| Problem::new(problem::CATALOGUE_UNREACHABLE, "no catalogue was read yet"))?;
    {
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
    }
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
        if let Ok(mut running) = shared.running.lock() {
            *running = false;
        }
        let _ = app.emit("finished", finished);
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
            start_action,
            cancel_wait,
            log_text,
            close_anyway
        ])
        .run(tauri::generate_context!())
        .expect("error while running the suite installer");
}
