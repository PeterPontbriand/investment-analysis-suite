//! Where things are on this computer: the engine's runtime folder, the suite installer's own folder, and the bundled
//! `uv`.
//!
//! The runtime folder follows the rule of the engine's `install_engine.py`: `IAN_RUNTIME_DIR` when it is set, else
//! `investment-analysis-engine-runtime` in the user's local application data.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

pub const RUNTIME_FOLDER_NAME: &str = "investment-analysis-engine-runtime";
pub const RUNTIME_VARIABLE: &str = "IAN_RUNTIME_DIR";
pub const SUITE_FOLDER_NAME: &str = "investment-analysis-suite";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    Windows,
    MacOs,
    Linux,
}

impl System {
    pub fn this() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Linux
        }
    }
}

/// The environment variables that decide the folders, read once so that tests can give their own.
pub type Environment = HashMap<String, String>;

pub fn environment() -> Environment {
    std::env::vars().collect()
}

fn home(environment: &Environment, system: System) -> PathBuf {
    let name = if system == System::Windows {
        "USERPROFILE"
    } else {
        "HOME"
    };
    environment
        .get(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_default()
}

/// The user's local application data folder.
fn local_data(environment: &Environment, system: System) -> PathBuf {
    match system {
        System::Windows => environment
            .get("LOCALAPPDATA")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home(environment, system).join("AppData").join("Local")),
        System::MacOs => home(environment, system)
            .join("Library")
            .join("Application Support"),
        System::Linux => home(environment, system).join(".local").join("share"),
    }
}

/// The engine's runtime folder. A relative `IAN_RUNTIME_DIR` is ignored, as the engine refuses it.
pub fn runtime_folder(environment: &Environment, system: System) -> PathBuf {
    if let Some(chosen) = environment
        .get(RUNTIME_VARIABLE)
        .filter(|value| !value.is_empty())
    {
        let path = PathBuf::from(chosen);
        if path.is_absolute() {
            return path;
        }
    }
    local_data(environment, system).join(RUNTIME_FOLDER_NAME)
}

/// The suite installer's own folder: the catalogue sequence and the logs.
pub fn suite_folder(environment: &Environment, system: System) -> PathBuf {
    local_data(environment, system).join(SUITE_FOLDER_NAME)
}

/// The folder of the Engine's log, by the Engine's own rule: `IAN_LOG_DIR` when it is set, else the system's log
/// folder for `investment-analysis-engine`.
pub fn engine_log_folder(environment: &Environment, system: System) -> PathBuf {
    const NAME: &str = "investment-analysis-engine";
    let chosen = |name: &str| {
        environment
            .get(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    if let Some(path) = chosen("IAN_LOG_DIR") {
        return path;
    }
    match system {
        System::Windows => local_data(environment, system).join(NAME).join("Logs"),
        System::MacOs => home(environment, system)
            .join("Library")
            .join("Logs")
            .join(NAME),
        System::Linux => chosen("XDG_STATE_HOME")
            .unwrap_or_else(|| home(environment, system).join(".local").join("state"))
            .join(NAME)
            .join("log"),
    }
}

/// What is installed in the runtime folder, read from `current.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstalledEngine {
    pub version: String,
    pub adapter: bool,
}

fn valid_install_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\'])
}

/// Reads `current.json`; `None` when there is no engine or the marker is not valid.
pub fn installed_engine(runtime: &Path) -> Option<InstalledEngine> {
    let text = fs::read_to_string(runtime.join("current.json")).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let install = value.get("install")?.as_str()?;
    let version = value.get("engine_version")?.as_str()?;
    if !valid_install_name(install) {
        return None;
    }
    let folder = runtime.join("installs").join(install);
    if !folder.join("venv").is_dir() {
        return None;
    }
    Some(InstalledEngine {
        version: version.to_string(),
        adapter: folder.join("mcp").is_dir(),
    })
}

/// The `ian` command of the installed engine; `None` when there is no engine. It is the program in the install's own
/// environment, not the `bin` shim, which on Windows is a command script.
pub fn installed_ian(runtime: &Path, system: System) -> Option<PathBuf> {
    installed_engine(runtime)?;
    let text = fs::read_to_string(runtime.join("current.json")).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let venv = runtime
        .join("installs")
        .join(value.get("install")?.as_str()?)
        .join("venv");
    Some(if system == System::Windows {
        venv.join("Scripts").join("ian.exe")
    } else {
        venv.join("bin").join("ian")
    })
}

/// The `uv` bundled beside the application's executable. Check builds and debug builds accept `IAS_UV` instead.
pub fn bundled_uv(environment: &Environment) -> Option<PathBuf> {
    if cfg!(any(debug_assertions, feature = "test-catalogue"))
        && let Some(chosen) = environment.get("IAS_UV").filter(|value| !value.is_empty())
    {
        return Some(PathBuf::from(chosen));
    }
    let executable = std::env::current_exe().ok()?;
    let uv = executable
        .parent()?
        .join(if cfg!(windows) { "uv.exe" } else { "uv" });
    uv.is_file().then_some(uv)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::tests::test_folder;

    fn env(pairs: &[(&str, &str)]) -> Environment {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn the_runtime_folder_follows_the_engine_rule() {
        assert_eq!(
            runtime_folder(
                &env(&[("LOCALAPPDATA", "C:\\Users\\a\\AppData\\Local")]),
                System::Windows
            ),
            PathBuf::from("C:\\Users\\a\\AppData\\Local").join(RUNTIME_FOLDER_NAME)
        );
        assert_eq!(
            runtime_folder(&env(&[("HOME", "/Users/a")]), System::MacOs),
            PathBuf::from("/Users/a/Library/Application Support").join(RUNTIME_FOLDER_NAME)
        );
        assert_eq!(
            runtime_folder(&env(&[("HOME", "/home/a")]), System::Linux),
            PathBuf::from("/home/a/.local/share").join(RUNTIME_FOLDER_NAME)
        );
        assert_eq!(
            runtime_folder(
                &env(&[("HOME", "/home/a"), (RUNTIME_VARIABLE, "relative")]),
                System::Linux
            ),
            PathBuf::from("/home/a/.local/share").join(RUNTIME_FOLDER_NAME)
        );
    }

    #[cfg(unix)]
    #[test]
    fn an_absolute_runtime_variable_wins() {
        assert_eq!(
            runtime_folder(
                &env(&[("HOME", "/home/a"), (RUNTIME_VARIABLE, "/tmp/r")]),
                System::Linux
            ),
            PathBuf::from("/tmp/r")
        );
    }

    #[test]
    fn the_engine_log_folder_follows_the_engine_rule() {
        let home = env(&[("HOME", "/home/a")]);
        assert_eq!(
            engine_log_folder(&home, System::Linux),
            PathBuf::from("/home/a/.local/state/investment-analysis-engine/log")
        );
        assert_eq!(
            engine_log_folder(&home, System::MacOs),
            PathBuf::from("/home/a/Library/Logs/investment-analysis-engine")
        );
        // Absolute on the system that runs the test.
        let folder = std::env::temp_dir().join("ian-logs");
        let chosen = env(&[("IAN_LOG_DIR", folder.to_str().unwrap())]);
        assert_eq!(engine_log_folder(&chosen, System::Linux), folder);
    }

    #[test]
    fn the_marker_names_the_installed_engine() {
        let runtime = test_folder("marker");
        assert_eq!(installed_engine(&runtime), None);

        fs::create_dir_all(runtime.join("installs/0.2.0a14-1/venv")).unwrap();
        fs::write(
            runtime.join("current.json"),
            r#"{"install": "0.2.0a14-1", "engine_version": "0.2.0a14"}"#,
        )
        .unwrap();
        assert_eq!(
            installed_engine(&runtime),
            Some(InstalledEngine {
                version: "0.2.0a14".into(),
                adapter: false
            })
        );

        fs::create_dir_all(runtime.join("installs/0.2.0a14-1/mcp")).unwrap();
        assert!(installed_engine(&runtime).unwrap().adapter);
    }

    #[test]
    fn a_marker_that_points_outside_is_ignored() {
        let runtime = test_folder("marker-outside");
        fs::write(
            runtime.join("current.json"),
            r#"{"install": "..", "engine_version": "1.0.0"}"#,
        )
        .unwrap();

        assert_eq!(installed_engine(&runtime), None);
    }
}
