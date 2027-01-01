//! The MCP Adapter's setup: it runs the adapter's own `--json` commands, and connects AI apps to the adapter.
//!
//! The adapter, `ian-mcp`, is started through its stable shim in the runtime folder's `bin` folder. This module never
//! builds the lines that an AI app needs: the adapter's `setup --json` returns them as `host_entry`. It only writes
//! them into the settings file of Claude Desktop, or hands them to LM Studio in a link.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::actions::{Setup, hide_window, output_within};
use crate::apps::registry_value;
use crate::places::{Environment, System};
use crate::problem::{self, Problem};

/// The name of the entry in the AI app's list of MCP servers. It is the adapter's own server name.
pub const SERVER_NAME: &str = "investment-analysis-engine";
/// The settings file of Claude Desktop.
const CLAUDE_FILE: &str = "claude_desktop_config.json";
/// The package folder name of a packaged Claude Desktop on Windows.
const CLAUDE_PACKAGE: &str = "Claude_pzs8sxrjxfjjc";
/// The ending of the copy that keeps Claude Desktop's file as it was before the first change.
const BACKUP_SUFFIX: &str = ".before-investment-analysis";
/// How long an adapter command may run.
const COMMAND_TIME: Duration = Duration::from_secs(60);
/// How often a setup that finds no running Engine is tried again after an install or an update.
const SETUP_TRIES: u32 = 6;
const SETUP_PAUSE: Duration = Duration::from_secs(2);

/// What AI apps may read: all data, or all data except data whose provider allows personal use only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DataUseMode {
    Share,
    Withhold,
}

impl DataUseMode {
    fn word(self) -> &'static str {
        match self {
            Self::Share => "share",
            Self::Withhold => "withhold",
        }
    }
}

/// The stable command of the adapter, in the runtime folder's `bin` folder.
pub fn shim_path(runtime: &Path, system: System) -> PathBuf {
    runtime.join("bin").join(if system == System::Windows {
        "ian-mcp.cmd"
    } else {
        "ian-mcp"
    })
}

/// What one adapter command answered.
#[derive(Debug)]
pub struct Answer {
    pub document: Value,
    pub code: i32,
}

/// Runs `ian-mcp <args>` and reads the one JSON object it writes. `input` goes to its standard input.
///
/// An engine from before the `--json` options exits with the code 2 and writes no JSON; that is
/// [`problem::ADAPTER_OUTDATED`].
pub fn run_adapter(setup: &Setup, args: &[&str], input: Option<&str>) -> Result<Answer, Problem> {
    let shim = shim_path(&setup.runtime, setup.system);
    if !shim.is_file() {
        return Err(Problem::new(
            problem::ADAPTER_FAILED,
            format!("{} does not exist", shim.display()),
        ));
    }
    let mut command = Command::new(&shim);
    command.args(args).env_clear().envs(&setup.environment);
    let output =
        output_within(&mut command, input.unwrap_or_default(), COMMAND_TIME).map_err(|error| {
            Problem::new(
                problem::ADAPTER_FAILED,
                format!("{}: {error}", shim.display()),
            )
        })?;
    let code = output.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let document = stdout
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .and_then(|line| serde_json::from_str::<Value>(line).ok())
        .filter(Value::is_object);
    match document {
        Some(document) => Ok(Answer { document, code }),
        None if code == 2 => Err(Problem::new(
            problem::ADAPTER_OUTDATED,
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        )),
        None => Err(Problem::new(
            problem::ADAPTER_FAILED,
            format!(
                "the adapter ended with code {code} and no answer: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        )),
    }
}

/// What `ian-mcp setup --json` did.
#[derive(Debug, Clone, PartialEq)]
pub struct SetupResult {
    pub outcome: String,
    pub detail: String,
    /// The `command` and `args` of the AI app's entry; present after a successful setup only.
    pub host_entry: Option<Value>,
}

impl SetupResult {
    pub fn succeeded(&self) -> bool {
        self.host_entry.is_some()
    }

    /// The part of an action's result that the screen reads.
    pub fn to_value(&self) -> Value {
        json!({"outcome": self.outcome, "detail": self.detail})
    }
}

/// Runs `ian-mcp setup --json`. A missing option of an old Engine gives the outcome `engine_too_old`.
pub fn set_up(setup: &Setup) -> SetupResult {
    match run_adapter(setup, &["setup", "--json"], None) {
        Ok(answer) => {
            let text = |name: &str| {
                answer
                    .document
                    .get(name)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string()
            };
            let outcome = text("outcome");
            let ok = matches!(outcome.as_str(), "registered" | "already_set_up");
            SetupResult {
                host_entry: answer
                    .document
                    .get("host_entry")
                    .cloned()
                    .filter(|entry| ok && entry.is_object()),
                detail: text("detail"),
                outcome,
            }
        }
        Err(problem) => SetupResult {
            outcome: if problem.reason == problem::ADAPTER_OUTDATED {
                "engine_too_old".to_string()
            } else {
                "adapter_failed".to_string()
            },
            detail: problem.detail,
            host_entry: None,
        },
    }
}

/// Runs the setup, and again a few times while no Engine runs: right after an install or an update the service needs
/// a moment to start.
pub fn set_up_after_change(setup: &Setup, pause: Duration) -> SetupResult {
    let mut result = set_up(setup);
    for _ in 1..SETUP_TRIES {
        if result.outcome != "service_not_running" {
            break;
        }
        thread::sleep(pause);
        result = set_up(setup);
    }
    result
}

/// The pause between the tries after an install or an update.
pub fn default_pause() -> Duration {
    SETUP_PAUSE
}

/// Changes the data-use mode: the screen showed the explanation and the person confirmed, so the adapter gets the
/// confirmation word on its standard input.
pub fn change_data_use(setup: &Setup, mode: DataUseMode) -> Result<Value, Problem> {
    let answer = run_adapter(setup, &["data-use", mode.word(), "--json"], Some("yes\n"))?;
    let kept = answer.document.get("data_use").and_then(Value::as_str);
    if answer.code != 0 || kept != Some(mode.word()) {
        return Err(Problem::new(
            problem::DATA_USE_FAILED,
            format!("the adapter answered {}", answer.document),
        ));
    }
    Ok(answer.document)
}

/// What the screen shows about the adapter and the AI apps it can connect.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AdapterOverview {
    /// False when the Engine is too old for the `--json` commands.
    pub supported: bool,
    pub connected: bool,
    /// The adapter's failure code, or `null`.
    pub problem: Option<String>,
    pub data_use: Option<String>,
    pub claude_found: bool,
    pub claude_added: bool,
    pub lm_studio_found: bool,
}

pub fn overview(setup: &Setup) -> AdapterOverview {
    let mut overview = AdapterOverview {
        supported: true,
        connected: false,
        problem: None,
        data_use: None,
        claude_found: claude_folder(&setup.environment, setup.system)
            .is_some_and(|folder| folder.is_dir()),
        claude_added: claude_entry_present(setup),
        lm_studio_found: lm_studio(setup) != LmStudio::Missing,
    };
    match run_adapter(setup, &["status", "--json"], None) {
        Ok(answer) => {
            overview.connected =
                answer.document.get("connected").and_then(Value::as_bool) == Some(true);
            overview.problem = answer
                .document
                .get("problem")
                .and_then(Value::as_str)
                .map(str::to_string);
            overview.data_use = answer
                .document
                .get("data_use")
                .and_then(Value::as_str)
                .map(str::to_string);
        }
        Err(problem) => {
            overview.supported = problem.reason != problem::ADAPTER_OUTDATED;
            overview.problem = Some("adapter_failed".to_string());
        }
    }
    overview
}

/// The lines for another AI app, as JSON text: the adapter's own entry inside `mcpServers`.
pub fn lines_for_other_apps(setup: &Setup) -> Result<String, Problem> {
    let entry = successful_entry(setup)?;
    let mut servers = Map::new();
    servers.insert(SERVER_NAME.to_string(), entry);
    Ok(serde_json::to_string_pretty(&json!({"mcpServers": servers})).unwrap_or_default())
}

/// Runs the setup and returns the entry, or the problem that says why there is none.
fn successful_entry(setup: &Setup) -> Result<Value, Problem> {
    let result = set_up(setup);
    match result.host_entry {
        Some(entry) => Ok(entry),
        None if result.outcome == "engine_too_old" => {
            Err(Problem::new(problem::ADAPTER_OUTDATED, result.detail))
        }
        None => Err(Problem::new(
            problem::ADAPTER_SETUP_FAILED,
            format!("{}: {}", result.outcome, result.detail),
        )),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Claude Desktop

fn variable(environment: &Environment, name: &str) -> Option<PathBuf> {
    environment
        .get(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn home(environment: &Environment, system: System) -> Option<PathBuf> {
    variable(
        environment,
        if system == System::Windows {
            "USERPROFILE"
        } else {
            "HOME"
        },
    )
}

/// Claude Desktop's settings folder; `None` on a system that has no Claude Desktop.
pub fn claude_folder(environment: &Environment, system: System) -> Option<PathBuf> {
    match system {
        System::Windows => packaged_claude_folder(environment).or_else(|| {
            variable(environment, "APPDATA")
                .or_else(|| {
                    home(environment, system).map(|home| home.join("AppData").join("Roaming"))
                })
                .map(|folder| folder.join("Claude"))
        }),
        System::MacOs => home(environment, system).map(|home| {
            home.join("Library")
                .join("Application Support")
                .join("Claude")
        }),
        System::Linux => None,
    }
}

/// Windows runs a packaged (MSIX) Claude Desktop with its own copy of `%APPDATA%`, inside the package's folder. That
/// copy's settings folder, when it exists, is the one Claude Desktop reads.
fn packaged_claude_folder(environment: &Environment) -> Option<PathBuf> {
    variable(environment, "LOCALAPPDATA")
        .or_else(|| {
            home(environment, System::Windows).map(|home| home.join("AppData").join("Local"))
        })
        .map(|local| {
            local
                .join("Packages")
                .join(CLAUDE_PACKAGE)
                .join("LocalCache")
                .join("Roaming")
                .join("Claude")
        })
        .filter(|folder| folder.is_dir())
}

fn claude_file(environment: &Environment, system: System) -> Option<PathBuf> {
    claude_folder(environment, system).map(|folder| folder.join(CLAUDE_FILE))
}

/// Why Claude Desktop's file could not be changed.
#[derive(Debug, PartialEq, Eq)]
pub struct Unreadable(pub String);

fn parse_config(text: &str) -> Result<Map<String, Value>, Unreadable> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if text.trim().is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err(Unreadable("the file holds no JSON object".into())),
        Err(error) => Err(Unreadable(error.to_string())),
    }
}

fn render_config(map: Map<String, Value>) -> String {
    let mut text = serde_json::to_string_pretty(&Value::Object(map)).unwrap_or_default();
    text.push('\n');
    text
}

/// Returns the file's text with the adapter's entry added or replaced. Every other entry and setting stays.
pub fn with_entry(text: &str, entry: Value) -> Result<String, Unreadable> {
    let mut map = parse_config(text)?;
    let servers = map
        .entry("mcpServers")
        .or_insert_with(|| Value::Object(Map::new()));
    let Value::Object(servers) = servers else {
        return Err(Unreadable("mcpServers is not an object".into()));
    };
    servers.insert(SERVER_NAME.to_string(), entry);
    Ok(render_config(map))
}

/// True when the entry starts the adapter through the stable shim.
fn names_shim(entry: &Value, shim: &Path) -> bool {
    let shim = shim.display().to_string();
    let names = |value: &Value| value.as_str() == Some(shim.as_str());
    entry.get("command").is_some_and(names)
        || entry
            .get("args")
            .and_then(Value::as_array)
            .is_some_and(|args| args.iter().any(names))
}

/// Returns the file's text without the adapter's entry, or `None` when the file has none that names `shim`.
pub fn without_entry(text: &str, shim: &Path) -> Result<Option<String>, Unreadable> {
    let mut map = parse_config(text)?;
    let Some(Value::Object(servers)) = map.get_mut("mcpServers") else {
        return Ok(None);
    };
    if !servers
        .get(SERVER_NAME)
        .is_some_and(|entry| names_shim(entry, shim))
    {
        return Ok(None);
    }
    servers.remove(SERVER_NAME);
    Ok(Some(render_config(map)))
}

fn write_config(path: &Path, text: &str) -> Result<(), Problem> {
    let files = |error: std::io::Error| {
        Problem::new(problem::LOCAL_FILES, format!("{}: {error}", path.display()))
    };
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(files)?;
    }
    let mut backup = OsString::from(path.as_os_str());
    backup.push(BACKUP_SUFFIX);
    let backup = PathBuf::from(backup);
    if path.is_file() && !backup.exists() {
        fs::copy(path, &backup).map_err(files)?;
    }
    let mut temporary = OsString::from(path.as_os_str());
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);
    fs::write(&temporary, text).map_err(files)?;
    fs::rename(&temporary, path).map_err(|error| {
        let _ = fs::remove_file(&temporary);
        files(error)
    })
}

fn unreadable(path: &Path, error: Unreadable) -> Problem {
    Problem::new(
        problem::CLAUDE_FILE_UNREADABLE,
        format!("{}: {}", path.display(), error.0),
    )
}

/// Adds the adapter to Claude Desktop's settings file.
pub fn add_to_claude(setup: &Setup) -> Result<Value, Problem> {
    let Some(path) = claude_file(&setup.environment, setup.system) else {
        return Err(Problem::new(
            problem::CLAUDE_NOT_FOUND,
            "this system has no Claude Desktop",
        ));
    };
    if !path.parent().is_some_and(Path::is_dir) {
        return Err(Problem::new(
            problem::CLAUDE_NOT_FOUND,
            format!("{} does not exist", path.display()),
        ));
    }
    let entry = successful_entry(setup)?;
    let old = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            return Err(Problem::new(
                problem::CLAUDE_FILE_UNREADABLE,
                format!("{}: {error}", path.display()),
            ));
        }
    };
    let new = with_entry(&old, entry).map_err(|error| unreadable(&path, error))?;
    write_config(&path, &new)?;
    Ok(json!({"file": path.display().to_string()}))
}

fn claude_entry_present(setup: &Setup) -> bool {
    let Some(path) = claude_file(&setup.environment, setup.system) else {
        return false;
    };
    let shim = shim_path(&setup.runtime, setup.system);
    fs::read_to_string(path)
        .ok()
        .and_then(|text| parse_config(&text).ok())
        .and_then(|map| {
            map.get("mcpServers")
                .and_then(|servers| servers.get(SERVER_NAME))
                .map(|entry| names_shim(entry, &shim))
        })
        .unwrap_or(false)
}

/// Takes the adapter out of Claude Desktop's file when its entry still names the suite's command. Returns whether it
/// did. A file that cannot be read or written is left alone.
pub fn remove_from_claude(setup: &Setup) -> bool {
    let Some(path) = claude_file(&setup.environment, setup.system) else {
        return false;
    };
    let shim = shim_path(&setup.runtime, setup.system);
    let Ok(text) = fs::read_to_string(&path) else {
        return false;
    };
    match without_entry(&text, &shim) {
        Ok(Some(new)) => write_config(&path, &new).is_ok(),
        _ => false,
    }
}

// ---------------------------------------------------------------------------------------------------------------
// LM Studio

/// The uninstall entry of LM Studio's Windows setup, for the current user and for all users. The name is the same
/// for every version of LM Studio.
const LM_STUDIO_KEYS: [&str; 2] = [
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\c6dbe996-22a9-5998-b542-7abe33da3b83",
    r"HKLM\Software\Microsoft\Windows\CurrentVersion\Uninstall\c6dbe996-22a9-5998-b542-7abe33da3b83",
];

/// Whether LM Studio is on this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LmStudio {
    Missing,
    /// The program is installed, but no one has opened it yet, so it cannot take a link.
    NeverOpened,
    Ready,
}

/// The folder LM Studio keeps its data in, when there is one. LM Studio writes the place of a moved folder into
/// `.lmstudio-home-pointer`; older versions used `.cache/lm-studio`.
fn lm_studio_folder(environment: &Environment, system: System) -> Option<PathBuf> {
    let home = home(environment, system)?;
    let pointed = fs::read_to_string(home.join(".lmstudio-home-pointer"))
        .ok()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
        .map(PathBuf::from);
    pointed
        .into_iter()
        .chain([
            home.join(".lmstudio"),
            home.join(".cache").join("lm-studio"),
        ])
        .find(|folder| folder.is_dir())
}

/// The program in the uninstall command of a Windows setup: the quoted part, or the whole text without quotes.
fn program_of(command: &str) -> PathBuf {
    match command.strip_prefix('"') {
        Some(rest) => PathBuf::from(rest.split('"').next().unwrap_or_default()),
        None => PathBuf::from(command),
    }
}

/// True when Windows lists LM Studio and its uninstaller is still on disk, or its program is in a usual folder.
fn windows_has_lm_studio(setup: &Setup) -> bool {
    let listed = LM_STUDIO_KEYS.iter().any(|key| {
        let args = [OsString::from("query"), OsString::from(key)];
        setup
            .machine
            .run("reg", &args)
            .ok()
            .filter(|ran| ran.code == 0)
            .and_then(|ran| registry_value(&ran.stdout, "UninstallString"))
            .is_some_and(|command| program_of(&command).is_file())
    });
    let local = variable(&setup.environment, "LOCALAPPDATA")
        .or_else(|| {
            home(&setup.environment, System::Windows).map(|home| home.join("AppData").join("Local"))
        })
        .map(|local| local.join("Programs"));
    listed
        || [local, variable(&setup.environment, "ProgramFiles")]
            .into_iter()
            .flatten()
            .any(|folder| folder.join("LM Studio").join("LM Studio.exe").is_file())
}

fn mac_has_lm_studio(setup: &Setup) -> bool {
    [
        Some(PathBuf::from("/Applications")),
        home(&setup.environment, System::MacOs).map(|home| home.join("Applications")),
    ]
    .into_iter()
    .flatten()
    .any(|folder| folder.join("LM Studio.app").is_dir())
}

/// Finds LM Studio. Windows and macOS keep its data folder after an uninstall, so the program itself is looked for.
/// Linux has no fixed place for the program, so there the data folder is the only sign.
pub fn lm_studio(setup: &Setup) -> LmStudio {
    let opened = lm_studio_folder(&setup.environment, setup.system).is_some();
    let installed = match setup.system {
        System::Windows => windows_has_lm_studio(setup),
        System::MacOs => mac_has_lm_studio(setup),
        System::Linux => opened,
    };
    match (installed, opened) {
        (false, _) => LmStudio::Missing,
        (true, false) => LmStudio::NeverOpened,
        (true, true) => LmStudio::Ready,
    }
}

fn percent_encode(text: &str) -> String {
    let mut encoded = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// The link that makes LM Studio add the adapter: `lmstudio://add_mcp?name=...&config=<base64 of the entry>`.
pub fn lm_studio_link(entry: &Value) -> String {
    let config = STANDARD.encode(entry.to_string());
    format!(
        "lmstudio://add_mcp?name={}&config={}",
        percent_encode(SERVER_NAME),
        percent_encode(&config)
    )
}

/// Opens a link with the program that the system registered for it.
pub fn open_link(system: System, link: &str) -> std::io::Result<bool> {
    let mut command = match system {
        System::Windows => {
            let mut command = Command::new("rundll32");
            command.args(["url.dll,FileProtocolHandler", link]);
            command
        }
        System::MacOs => {
            let mut command = Command::new("open");
            command.arg(link);
            command
        }
        System::Linux => {
            let mut command = Command::new("xdg-open");
            command.arg(link);
            command
        }
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    hide_window(&mut command);
    Ok(command.status()?.success())
}

/// Shows a folder in the system's file manager. `explorer` ends with a failure code even when it worked, so the
/// program is only started, not waited for.
pub fn open_folder(system: System, folder: &Path) -> std::io::Result<()> {
    let program = match system {
        System::Windows => "explorer",
        System::MacOs => "open",
        System::Linux => "xdg-open",
    };
    let mut command = Command::new(program);
    command
        .arg(folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = command.spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Opens the LM Studio link with the adapter's entry.
pub fn add_to_lm_studio(setup: &Setup) -> Result<Value, Problem> {
    match lm_studio(setup) {
        LmStudio::Ready => {}
        LmStudio::NeverOpened => {
            return Err(Problem::new(
                problem::LM_STUDIO_NOT_OPENED,
                "LM Studio has no data folder yet",
            ));
        }
        LmStudio::Missing => {
            return Err(Problem::new(
                problem::LM_STUDIO_NOT_FOUND,
                "LM Studio's program was not found",
            ));
        }
    }
    let link = lm_studio_link(&successful_entry(setup)?);
    match open_link(setup.system, &link) {
        Ok(true) => Ok(Value::Null),
        Ok(false) => Err(Problem::new(
            problem::LM_STUDIO_OPEN_FAILED,
            "the link was refused",
        )),
        Err(error) => Err(Problem::new(
            problem::LM_STUDIO_OPEN_FAILED,
            error.to_string(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::actions::tests::fake_setup;
    use crate::apps::{Machine, Ran};
    use crate::catalogue::tests::test_folder;

    fn entry() -> Value {
        json!({"command": "/r/bin/ian-mcp", "args": ["serve"]})
    }

    #[test]
    fn a_new_file_gets_the_entry() {
        let text = with_entry("", entry()).unwrap();
        let value: Value = serde_json::from_str(&text).unwrap();

        assert_eq!(value["mcpServers"][SERVER_NAME], entry());
        assert!(text.ends_with('\n'));
    }

    #[test]
    fn every_other_entry_and_setting_stays() {
        let old = r#"{"theme": "dark", "mcpServers": {"other": {"command": "x"}, "investment-analysis-engine": {"command": "old"}}}"#;
        let text = with_entry(old, entry()).unwrap();
        let value: Value = serde_json::from_str(&text).unwrap();

        assert_eq!(value["theme"], "dark");
        assert_eq!(value["mcpServers"]["other"], json!({"command": "x"}));
        assert_eq!(value["mcpServers"][SERVER_NAME], entry());
    }

    #[test]
    fn a_file_with_a_byte_order_mark_is_read() {
        let text = with_entry("\u{feff}{\"a\": 1}", entry()).unwrap();

        assert_eq!(serde_json::from_str::<Value>(&text).unwrap()["a"], 1);
    }

    #[test]
    fn a_file_that_is_not_valid_json_is_refused() {
        assert!(with_entry("{\"a\": ", entry()).is_err());
        assert!(with_entry("[1]", entry()).is_err());
        assert!(with_entry("{\"mcpServers\": 3}", entry()).is_err());
        assert!(with_entry("// a comment\n{}", entry()).is_err());
    }

    #[test]
    fn the_entry_goes_only_when_it_names_the_suites_command() {
        let shim = Path::new("/r/bin/ian-mcp");
        let ours = with_entry(r#"{"a": 1, "mcpServers": {"other": {}}}"#, entry()).unwrap();
        let removed = without_entry(&ours, shim).unwrap().unwrap();
        let value: Value = serde_json::from_str(&removed).unwrap();

        assert_eq!(value["a"], 1);
        assert!(value["mcpServers"].get(SERVER_NAME).is_none());
        assert!(value["mcpServers"].get("other").is_some());

        let foreign = r#"{"mcpServers": {"investment-analysis-engine": {"command": "/mine/run"}}}"#;
        assert_eq!(without_entry(foreign, shim).unwrap(), None);
        assert_eq!(without_entry("{}", shim).unwrap(), None);
        assert!(without_entry("not json", shim).is_err());
    }

    /// A `reg query` answer that lists LM Studio with this uninstaller.
    struct Registry(PathBuf);

    impl Machine for Registry {
        fn run(&self, _program: &str, args: &[OsString]) -> std::io::Result<Ran> {
            let current_user = args[1].to_string_lossy().starts_with("HKCU");
            Ok(Ran {
                code: if current_user { 0 } else { 1 },
                stdout: format!(
                    "    UninstallString    REG_SZ    \"{}\" /currentuser\n",
                    self.0.display()
                ),
            })
        }
    }

    fn lm_setup(folder: &Path, system: System) -> Setup {
        let mut setup = fake_setup(folder, system);
        setup.machine = Arc::new(Registry(folder.join("elsewhere").join("Uninstall.exe")));
        setup
    }

    fn file(path: PathBuf) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }

    #[test]
    fn lm_studio_on_windows_is_found_by_its_program_and_not_by_leftover_data() {
        let folder = test_folder("adapter-lm-windows");
        let setup = lm_setup(&folder, System::Windows);
        let home = folder.join("home");

        fs::create_dir_all(home.join(".lmstudio")).unwrap();
        assert_eq!(lm_studio(&setup), LmStudio::Missing);

        let program = home.join("AppData/Local/Programs/LM Studio/LM Studio.exe");
        file(program.clone());
        assert_eq!(lm_studio(&setup), LmStudio::Ready);

        fs::remove_dir_all(home.join(".lmstudio")).unwrap();
        assert_eq!(lm_studio(&setup), LmStudio::NeverOpened);

        fs::remove_file(program).unwrap();
        file(folder.join("elsewhere").join("Uninstall.exe"));
        assert_eq!(lm_studio(&setup), LmStudio::NeverOpened);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_moved_or_older_lm_studio_data_folder_is_found() {
        let folder = test_folder("adapter-lm-folder");
        let setup = lm_setup(&folder, System::Linux);
        let home = folder.join("home");
        assert_eq!(lm_studio(&setup), LmStudio::Missing);

        fs::create_dir_all(home.join(".cache").join("lm-studio")).unwrap();
        assert_eq!(lm_studio(&setup), LmStudio::Ready);

        fs::remove_dir_all(home.join(".cache")).unwrap();
        let moved = folder.join("moved");
        fs::write(
            home.join(".lmstudio-home-pointer"),
            format!("{}\n", moved.display()),
        )
        .unwrap();
        assert_eq!(lm_studio(&setup), LmStudio::Missing);
        fs::create_dir_all(&moved).unwrap();
        assert_eq!(lm_studio(&setup), LmStudio::Ready);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_windows_entry_names_the_shim_in_its_arguments() {
        let windows = json!({
            "command": "C:\\Windows\\System32\\cmd.exe",
            "args": ["/d", "/c", "C:\\r\\bin\\ian-mcp.cmd", "serve"]
        });

        assert!(names_shim(&windows, Path::new("C:\\r\\bin\\ian-mcp.cmd")));
        assert!(!names_shim(&windows, Path::new("C:\\other\\ian-mcp.cmd")));
    }

    #[test]
    fn the_first_change_keeps_a_copy_and_a_later_change_keeps_the_first_copy() {
        let folder = test_folder("adapter-write");
        let path = folder.join("Claude").join(CLAUDE_FILE);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{\"first\": true}").unwrap();

        write_config(&path, "{\"second\": true}").unwrap();
        write_config(&path, "{\"third\": true}").unwrap();

        let backup = path.with_file_name(format!("{CLAUDE_FILE}{BACKUP_SUFFIX}"));
        assert_eq!(fs::read_to_string(&backup).unwrap(), "{\"first\": true}");
        assert_eq!(fs::read_to_string(&path).unwrap(), "{\"third\": true}");
        assert!(!path.with_file_name(format!("{CLAUDE_FILE}.tmp")).exists());
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_lm_studio_link_carries_the_entry_as_base64() {
        let link = lm_studio_link(&entry());
        let (name, config) = link
            .strip_prefix("lmstudio://add_mcp?name=")
            .and_then(|rest| rest.split_once("&config="))
            .unwrap();
        assert!(!config.contains(['+', '/', '=']));
        let config = config
            .replace("%2B", "+")
            .replace("%2F", "/")
            .replace("%3D", "=");
        let decoded = STANDARD.decode(config).unwrap();

        assert_eq!(name, SERVER_NAME);
        assert_eq!(serde_json::from_slice::<Value>(&decoded).unwrap(), entry());
    }

    #[test]
    fn the_shim_is_in_the_bin_folder_of_the_runtime_folder() {
        assert_eq!(
            shim_path(Path::new("/r"), System::Linux),
            Path::new("/r/bin/ian-mcp")
        );
        assert_eq!(
            shim_path(Path::new("/r"), System::Windows),
            Path::new("/r").join("bin").join("ian-mcp.cmd")
        );
    }

    #[test]
    fn claude_desktop_has_a_folder_on_windows_and_macos_only() {
        let root = test_folder("adapter-claude-folder");
        let setup = fake_setup(&root, System::MacOs);
        let folder = claude_folder(&setup.environment, System::MacOs).unwrap();

        assert!(folder.ends_with("Library/Application Support/Claude"));
        assert_eq!(claude_folder(&setup.environment, System::Linux), None);
        let mut windows = Environment::new();
        windows.insert("APPDATA".into(), "C:\\U\\AppData\\Roaming".into());
        assert_eq!(
            claude_folder(&windows, System::Windows).unwrap(),
            Path::new("C:\\U\\AppData\\Roaming").join("Claude")
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_packaged_claude_desktop_on_windows_is_read_from_its_package_folder() {
        let root = test_folder("adapter-claude-package");
        let text = |path: PathBuf| path.to_string_lossy().into_owned();
        let mut windows = Environment::new();
        windows.insert("APPDATA".into(), text(root.join("Roaming")));
        windows.insert("LOCALAPPDATA".into(), text(root.join("Local")));
        assert_eq!(
            claude_folder(&windows, System::Windows).unwrap(),
            root.join("Roaming").join("Claude")
        );

        let packaged = root
            .join("Local")
            .join("Packages")
            .join(CLAUDE_PACKAGE)
            .join("LocalCache")
            .join("Roaming")
            .join("Claude");
        fs::create_dir_all(&packaged).unwrap();

        assert_eq!(claude_folder(&windows, System::Windows).unwrap(), packaged);
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    mod with_a_fake_adapter {
        use super::*;
        use std::os::unix::fs::PermissionsExt;

        /// An adapter whose answers the test chooses with the first lines of `mode`.
        fn setup_with_adapter(name: &str, script: &str) -> (Setup, PathBuf) {
            let folder = test_folder(name);
            let setup = fake_setup(&folder, System::MacOs);
            let shim = shim_path(&setup.runtime, setup.system);
            fs::create_dir_all(shim.parent().unwrap()).unwrap();
            fs::write(&shim, script).unwrap();
            fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
            (setup, folder)
        }

        const WORKING: &str = r#"#!/bin/sh
case "$1" in
  setup) printf '{"outcome":"registered","detail":"ok","host_entry":{"command":"%s","args":["serve"]}}\n' "$0";;
  status) echo '{"connected":true,"problem":null,"scopes":["read"],"data_use":"withhold"}';;
  data-use) read line; echo "$line" > "$(dirname "$0")/answer"; printf '{"data_use":"%s","changed":true}\n' "$2";;
esac
"#;

        #[test]
        fn setup_returns_the_entry_that_names_the_shim() {
            let (setup, folder) = setup_with_adapter("adapter-setup-ok", WORKING);
            let result = set_up(&setup);

            assert!(result.succeeded());
            assert_eq!(result.outcome, "registered");
            let shim = shim_path(&setup.runtime, setup.system);
            assert_eq!(
                result.host_entry.unwrap()["command"],
                shim.display().to_string()
            );
            let _ = fs::remove_dir_all(&folder);
        }

        #[test]
        fn a_refused_setup_has_no_entry() {
            let script = "#!/bin/sh\necho '{\"outcome\":\"service_not_running\",\"detail\":\"no service\"}'\nexit 1\n";
            let (setup, folder) = setup_with_adapter("adapter-setup-refused", script);
            let result = set_up(&setup);

            assert!(!result.succeeded());
            assert_eq!(result.outcome, "service_not_running");
            assert_eq!(result.detail, "no service");
            let _ = fs::remove_dir_all(&folder);
        }

        #[test]
        fn an_engine_from_before_the_json_options_is_too_old() {
            let script = "#!/bin/sh\necho 'unrecognized arguments: --json' >&2\nexit 2\n";
            let (setup, folder) = setup_with_adapter("adapter-old", script);

            assert_eq!(set_up(&setup).outcome, "engine_too_old");
            let overview = overview(&setup);
            assert!(!overview.supported);
            assert!(!overview.connected);
            let _ = fs::remove_dir_all(&folder);
        }

        #[test]
        fn a_missing_shim_is_an_adapter_failure() {
            let folder = test_folder("adapter-no-shim");
            let setup = fake_setup(&folder, System::MacOs);

            assert_eq!(set_up(&setup).outcome, "adapter_failed");
            let _ = fs::remove_dir_all(&folder);
        }

        #[test]
        fn the_overview_shows_status_and_the_ai_apps_found() {
            let (setup, folder) = setup_with_adapter("adapter-overview", WORKING);
            let home = PathBuf::from(&setup.environment["HOME"]);
            fs::create_dir_all(home.join(".lmstudio")).unwrap();
            fs::create_dir_all(home.join("Applications").join("LM Studio.app")).unwrap();

            let overview = overview(&setup);

            assert!(overview.supported && overview.connected);
            assert_eq!(overview.problem, None);
            assert_eq!(overview.data_use.as_deref(), Some("withhold"));
            assert!(overview.lm_studio_found);
            assert!(!overview.claude_found);
            assert!(!overview.claude_added);
            let _ = fs::remove_dir_all(&folder);
        }

        #[test]
        fn the_data_use_change_confirms_with_the_word_yes() {
            let (setup, folder) = setup_with_adapter("adapter-data-use", WORKING);

            let result = change_data_use(&setup, DataUseMode::Share).unwrap();

            assert_eq!(result["data_use"], "share");
            let answer = fs::read_to_string(setup.runtime.join("bin").join("answer")).unwrap();
            assert_eq!(answer.trim(), "yes");
            let _ = fs::remove_dir_all(&folder);
        }

        #[test]
        fn a_data_use_change_that_did_not_happen_is_a_problem() {
            let script =
                "#!/bin/sh\necho '{\"data_use\":\"withhold\",\"changed\":false}'\nexit 1\n";
            let (setup, folder) = setup_with_adapter("adapter-data-use-no", script);

            let problem = change_data_use(&setup, DataUseMode::Share).unwrap_err();

            assert_eq!(problem.reason, problem::DATA_USE_FAILED);
            let _ = fs::remove_dir_all(&folder);
        }

        #[test]
        fn claude_desktop_gets_the_entry_and_loses_it_again() {
            let (setup, folder) = setup_with_adapter("adapter-claude", WORKING);
            let file = claude_file(&setup.environment, setup.system).unwrap();
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(
                &file,
                r#"{"mcpServers": {"other": {"command": "x"}}, "n": 1}"#,
            )
            .unwrap();

            add_to_claude(&setup).unwrap();

            let value: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
            assert_eq!(value["n"], 1);
            assert!(value["mcpServers"]["other"].is_object());
            assert_eq!(value["mcpServers"][SERVER_NAME]["args"], json!(["serve"]));
            assert!(overview(&setup).claude_added);
            assert!(
                file.with_file_name(format!("{CLAUDE_FILE}{BACKUP_SUFFIX}"))
                    .is_file()
            );

            assert!(remove_from_claude(&setup));
            let value: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
            assert!(value["mcpServers"].get(SERVER_NAME).is_none());
            assert!(value["mcpServers"]["other"].is_object());
            assert!(!remove_from_claude(&setup));
            let _ = fs::remove_dir_all(&folder);
        }

        #[test]
        fn a_claude_file_that_is_not_json_stays_as_it_is() {
            let (setup, folder) = setup_with_adapter("adapter-claude-bad", WORKING);
            let file = claude_file(&setup.environment, setup.system).unwrap();
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, "{ not json").unwrap();

            let problem = add_to_claude(&setup).unwrap_err();

            assert_eq!(problem.reason, problem::CLAUDE_FILE_UNREADABLE);
            assert_eq!(fs::read_to_string(&file).unwrap(), "{ not json");
            assert!(
                !file
                    .with_file_name(format!("{CLAUDE_FILE}{BACKUP_SUFFIX}"))
                    .exists()
            );
            let _ = fs::remove_dir_all(&folder);
        }

        #[test]
        fn a_missing_claude_desktop_is_not_set_up() {
            let (setup, folder) = setup_with_adapter("adapter-claude-missing", WORKING);

            let problem = add_to_claude(&setup).unwrap_err();

            assert_eq!(problem.reason, problem::CLAUDE_NOT_FOUND);
            let _ = fs::remove_dir_all(&folder);
        }

        #[test]
        fn lm_studio_is_not_opened_when_it_is_not_installed() {
            let (setup, folder) = setup_with_adapter("adapter-lm-missing", WORKING);

            let problem = add_to_lm_studio(&setup).unwrap_err();

            assert_eq!(problem.reason, problem::LM_STUDIO_NOT_FOUND);
            let _ = fs::remove_dir_all(&folder);
        }

        #[test]
        fn the_lines_for_other_apps_are_the_adapters_entry() {
            let (setup, folder) = setup_with_adapter("adapter-lines", WORKING);

            let lines = lines_for_other_apps(&setup).unwrap();
            let value: Value = serde_json::from_str(&lines).unwrap();

            assert_eq!(value["mcpServers"][SERVER_NAME]["args"], json!(["serve"]));
            let _ = fs::remove_dir_all(&folder);
        }
    }
}
