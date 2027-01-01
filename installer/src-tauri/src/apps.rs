//! The apps besides the engine: the desktop app, and the suite installer itself.
//!
//! The desktop app is installed for the user, with no administrator: the NSIS setup in silent mode on Windows, the app
//! unpacked into `~/Applications` on macOS, the AppImage with a menu entry on Linux. Every command that touches the
//! system goes through a [`Machine`], so that tests give their own answers. The suite installer never ends the
//! process of an app: an app that runs is a problem that the person solves by closing it.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions::{Reporter, ScratchFolder, Setup};
use crate::catalogue::{Catalogue, Program};
use crate::logs::Log;
use crate::places::{self, System};
use crate::problem::{self, Problem};
use crate::version::compare_versions;

/// The catalogue identifier of the desktop app.
pub const DESKTOP: &str = "desktop";
/// The catalogue identifier of the suite installer.
pub const SUITE: &str = "suite";

/// The name that the desktop app's Windows setup gives its uninstall entry, and its macOS app folder.
const DESKTOP_NAME: &str = "Investment Analysis Desktop";
/// The name of the desktop app's program, as its package names it.
const DESKTOP_PROGRAM: &str = "investment-analysis-desktop";
const DESKTOP_IDENTIFIER: &str = "io.github.peterpontbriand.investment-analysis-desktop";
/// How long the suite installer waits for a Windows uninstall, which finishes in the background.
const UNINSTALL_ATTEMPTS: u32 = 120;
const UNINSTALL_PAUSE: Duration = Duration::from_millis(500);

/// The apps that the suite installer installs besides the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum App {
    Desktop,
}

/// What a command printed and how it ended.
#[derive(Debug, Clone)]
pub struct Ran {
    /// The exit code; `-1` when the command ended without one.
    pub code: i32,
    pub stdout: String,
}

/// Runs the commands that change or read the system.
pub trait Machine: Send + Sync {
    fn run(&self, program: &str, args: &[OsString]) -> io::Result<Ran>;
}

pub struct RealMachine;

impl Machine for RealMachine {
    fn run(&self, program: &str, args: &[OsString]) -> io::Result<Ran> {
        let mut command = Command::new(program);
        command
            .args(args)
            .stdin(Stdio::null())
            .stderr(Stdio::null());
        crate::actions::hide_window(&mut command);
        let output = command.output()?;
        Ok(Ran {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        })
    }
}

fn os(parts: &[&str]) -> Vec<OsString> {
    parts.iter().map(OsString::from).collect()
}

/// An installed app: its version. It is read from the system, whoever installed it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstalledApp {
    pub version: String,
}

fn files_problem(path: &Path, error: impl std::fmt::Display) -> Problem {
    Problem::new(problem::LOCAL_FILES, format!("{}: {error}", path.display()))
}

fn home(setup: &Setup) -> PathBuf {
    let name = if setup.system == System::Windows {
        "USERPROFILE"
    } else {
        "HOME"
    };
    setup
        .environment
        .get(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_default()
}

fn suite_folder(setup: &Setup) -> PathBuf {
    places::suite_folder(&setup.environment, setup.system)
}

/// The folder that holds the Linux AppImage.
fn linux_apps_folder(setup: &Setup) -> PathBuf {
    suite_folder(setup).join("apps")
}

fn linux_desktop_file(setup: &Setup) -> PathBuf {
    home(setup)
        .join(".local")
        .join("share")
        .join("applications")
        .join(format!("{DESKTOP_IDENTIFIER}.desktop"))
}

fn linux_record(setup: &Setup) -> PathBuf {
    suite_folder(setup).join("apps.json")
}

fn mac_app(setup: &Setup) -> PathBuf {
    home(setup)
        .join("Applications")
        .join(format!("{DESKTOP_NAME}.app"))
}

const WINDOWS_KEY: &str =
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Investment Analysis Desktop";

/// The text after `REG_SZ` of the value `name` in the output of `reg query`.
pub(crate) fn registry_value(text: &str, name: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (key, value) = line.trim().split_once("REG_SZ")?;
        (key.trim() == name).then(|| value.trim().to_string())
    })
}

struct WindowsEntry {
    version: String,
    uninstall: PathBuf,
}

fn windows_entry(setup: &Setup) -> Option<WindowsEntry> {
    let ran = setup
        .machine
        .run("reg", &os(&["query", WINDOWS_KEY]))
        .ok()?;
    if ran.code != 0 {
        return None;
    }
    let uninstall = registry_value(&ran.stdout, "UninstallString")?;
    Some(WindowsEntry {
        version: registry_value(&ran.stdout, "DisplayVersion").unwrap_or_default(),
        uninstall: PathBuf::from(uninstall.trim_matches('"')),
    })
}

/// The text between `<key>name</key>` and the next `<string>` of an `Info.plist`.
fn plist_string(text: &str, name: &str) -> Option<String> {
    let after = text.split_once(&format!("<key>{name}</key>"))?.1;
    let start = after.split_once("<string>")?.1;
    Some(start.split_once("</string>")?.0.trim().to_string())
}

fn mac_version(app: &Path) -> Option<String> {
    let text = fs::read_to_string(app.join("Contents").join("Info.plist")).ok()?;
    plist_string(&text, "CFBundleShortVersionString")
}

fn read_linux_record(setup: &Setup) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(linux_record(setup)).ok()?).ok()
}

/// Reads the installed desktop app from the system, with no network.
pub fn installed_desktop(setup: &Setup) -> Option<InstalledApp> {
    match setup.system {
        System::Windows => windows_entry(setup).map(|entry| InstalledApp {
            version: entry.version,
        }),
        System::MacOs => mac_version(&mac_app(setup)).map(|version| InstalledApp { version }),
        System::Linux => {
            let desktop = read_linux_record(setup)?.get("desktop")?.clone();
            let file = PathBuf::from(desktop.get("file")?.as_str()?);
            file.is_file().then(|| InstalledApp {
                version: desktop
                    .get("version")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
            })
        }
    }
}

/// How an "Open" ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Opened {
    Started,
    /// The app already runs, so no second copy was started.
    AlreadyRunning,
}

/// The command that starts the installed desktop app; `None` when it is not installed.
fn desktop_command(setup: &Setup) -> Option<Command> {
    installed_desktop(setup)?;
    match setup.system {
        System::Windows => {
            let folder = windows_entry(setup)?.uninstall.parent()?.to_path_buf();
            Some(Command::new(folder.join(format!("{DESKTOP_PROGRAM}.exe"))))
        }
        System::MacOs => {
            let mut command = Command::new("open");
            command.arg(mac_app(setup));
            Some(command)
        }
        System::Linux => {
            let record = read_linux_record(setup)?;
            let mut command = Command::new(record.get("desktop")?.get("file")?.as_str()?);
            // A Suite Manager that runs as an AppImage must not hand its own folders to the app.
            for name in ["APPIMAGE", "APPDIR", "OWD", "ARGV0"] {
                command.env_remove(name);
            }
            Some(command)
        }
    }
}

/// Starts the desktop app, unless it already runs.
pub fn open_desktop(setup: &Setup) -> Result<Opened, Problem> {
    let mut command = desktop_command(setup)
        .ok_or_else(|| Problem::new(problem::APP_OPEN_FAILED, "the app is not installed"))?;
    if desktop_running(setup) {
        return Ok(Opened::AlreadyRunning);
    }
    detach(&mut command);
    let mut child = command
        .spawn()
        .map_err(|error| Problem::new(problem::APP_OPEN_FAILED, error.to_string()))?;
    // Takes the app's exit status when it ends, so that no dead process stays while the Suite Manager runs.
    thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(Opened::Started)
}

/// True when the desktop app runs. A failed check counts as "does not run": the install itself then fails clearly.
pub fn desktop_running(setup: &Setup) -> bool {
    let ran = match setup.system {
        System::Windows => {
            let filter = format!("IMAGENAME eq {DESKTOP_PROGRAM}.exe");
            setup
                .machine
                .run("tasklist", &os(&["/FI", &filter, "/NH", "/FO", "CSV"]))
                .map(|ran| ran.stdout.to_lowercase().contains(DESKTOP_PROGRAM))
        }
        System::MacOs => setup
            .machine
            .run(
                "pgrep",
                &os(&["-f", &format!("{DESKTOP_NAME}.app/Contents/MacOS")]),
            )
            .map(|ran| ran.code == 0),
        System::Linux => setup
            .machine
            .run("pgrep", &os(&["-f", DESKTOP_PROGRAM]))
            .map(|ran| ran.code == 0),
    };
    ran.unwrap_or(false)
}

/// The one file of `program` that a computer of this platform needs.
pub fn package_file<'a>(
    program: &'a Program,
    platform: &str,
) -> Result<&'a crate::catalogue::CatalogueFile, Problem> {
    let files = program.files_for(platform);
    match files.as_slice() {
        [file] => Ok(file),
        [] => Err(Problem::new(
            problem::APP_NOT_AVAILABLE,
            format!("{} has no file for {platform}", program.id),
        )),
        _ => Err(Problem::new(
            problem::CATALOGUE_INVALID,
            format!("{} has more than one file for {platform}", program.id),
        )),
    }
}

/// Checks that the installed engine is at least the version the program needs.
pub fn engine_is_enough(setup: &Setup, program: &Program) -> Result<(), Problem> {
    let engine = places::installed_engine(&setup.runtime)
        .ok_or_else(|| Problem::new(problem::ENGINE_TOO_OLD, "the Engine is not installed"))?;
    if !program.minimum_engine.is_empty()
        && compare_versions(&engine.version, &program.minimum_engine)
            == Some(std::cmp::Ordering::Less)
    {
        return Err(Problem::new(
            problem::ENGINE_TOO_OLD,
            format!(
                "the Engine is {}, the app needs {}",
                engine.version, program.minimum_engine
            ),
        ));
    }
    Ok(())
}

fn line(log: &Arc<Mutex<Log>>, text: &str) {
    if let Ok(mut log) = log.lock() {
        log.line(text);
    }
}

fn run_checked(
    setup: &Setup,
    log: &Arc<Mutex<Log>>,
    program: &str,
    args: &[OsString],
) -> Result<Ran, Problem> {
    line(
        log,
        &format!(
            "run {program} {}",
            args.iter()
                .map(|part| part.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join(" ")
        ),
    );
    let ran = setup
        .machine
        .run(program, args)
        .map_err(|error| Problem::new(problem::APP_SETUP_FAILED, format!("{program}: {error}")))?;
    line(log, &format!("{program} ended with code {}", ran.code));
    Ok(ran)
}

/// The path that a catalogue address names when it is a `file://` address, as a check build accepts it.
pub fn file_url_path(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    let rest = if cfg!(windows) {
        rest.strip_prefix('/').unwrap_or(rest)
    } else {
        rest
    };
    Some(PathBuf::from(rest))
}

/// Unpacks a `.app.tar.gz` into `folder` and returns the one `.app` folder in it.
fn unpack_app(
    setup: &Setup,
    log: &Arc<Mutex<Log>>,
    archive: &Path,
    folder: &Path,
) -> Result<PathBuf, Problem> {
    let _ = fs::remove_dir_all(folder);
    fs::create_dir_all(folder).map_err(|error| files_problem(folder, error))?;
    let ran = run_checked(
        setup,
        log,
        "tar",
        &[
            OsString::from("-xzf"),
            archive.as_os_str().to_owned(),
            OsString::from("-C"),
            folder.as_os_str().to_owned(),
        ],
    )?;
    if ran.code != 0 {
        return Err(Problem::new(
            problem::APP_SETUP_FAILED,
            format!("tar ended with code {}", ran.code),
        ));
    }
    let found = fs::read_dir(folder)
        .map_err(|error| files_problem(folder, error))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .find(|path| path.extension().is_some_and(|extension| extension == "app"));
    found.ok_or_else(|| {
        Problem::new(
            problem::APP_SETUP_FAILED,
            "the package holds no .app folder",
        )
    })
}

/// Puts `new` where `target` is. The old version is moved aside first and comes back when the move fails; it is
/// deleted when the new one is in place. Returns the folder that held the old version, if any.
fn replace_path(new: &Path, target: &Path) -> Result<(), Problem> {
    let old = target.with_file_name(format!(
        "{}.old-ias",
        target
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    ));
    remove_any(&old);
    let had_old = target.exists();
    if had_old {
        fs::rename(target, &old).map_err(|error| {
            Problem::new(
                problem::APP_SETUP_FAILED,
                format!("{}: {error}", target.display()),
            )
        })?;
    }
    if let Err(error) = fs::rename(new, target) {
        if had_old {
            let _ = fs::rename(&old, target);
        }
        return Err(Problem::new(
            problem::APP_SETUP_FAILED,
            format!("{}: {error}", target.display()),
        ));
    }
    remove_any(&old);
    Ok(())
}

fn remove_any(path: &Path) {
    if path.is_dir() {
        let _ = fs::remove_dir_all(path);
    } else {
        let _ = fs::remove_file(path);
    }
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<(), Problem> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
        .map_err(|error| files_problem(path, error))
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> Result<(), Problem> {
    Ok(())
}

/// Installs or updates the desktop app from a downloaded package.
fn put_desktop(
    setup: &Setup,
    log: &Arc<Mutex<Log>>,
    package: &Path,
    version: &str,
) -> Result<(), Problem> {
    match setup.system {
        System::Windows => {
            let ran = run_checked(setup, log, &package.display().to_string(), &os(&["/S"]))?;
            if ran.code != 0 {
                return Err(Problem::new(
                    problem::APP_SETUP_FAILED,
                    format!("the setup ended with code {}", ran.code),
                ));
            }
            match windows_entry(setup) {
                None => Err(Problem::new(
                    problem::APP_SETUP_FAILED,
                    "the setup ended, but the app is not in the list of installed apps",
                )),
                Some(entry) => {
                    line(log, &format!("installed version {}", entry.version));
                    Ok(())
                }
            }
        }
        System::MacOs => {
            let target = mac_app(setup);
            let folder = target.parent().map(Path::to_path_buf).unwrap_or_default();
            fs::create_dir_all(&folder).map_err(|error| files_problem(&folder, error))?;
            let staging = folder.join(".investment-analysis-staging");
            let unpacked = unpack_app(setup, log, package, &staging);
            let result = unpacked.and_then(|app| {
                let found = mac_version(&app).unwrap_or_default();
                if found != version {
                    return Err(Problem::new(
                        problem::APP_SETUP_FAILED,
                        format!("the package holds version {found:?}, not {version}"),
                    ));
                }
                replace_path(&app, &target)
            });
            let _ = fs::remove_dir_all(&staging);
            result
        }
        System::Linux => {
            let folder = linux_apps_folder(setup);
            fs::create_dir_all(&folder).map_err(|error| files_problem(&folder, error))?;
            let target = folder.join(format!("{DESKTOP_PROGRAM}.AppImage"));
            let staged = folder.join(format!("{DESKTOP_PROGRAM}.AppImage.new"));
            fs::copy(package, &staged).map_err(|error| files_problem(&staged, error))?;
            make_executable(&staged)?;
            replace_path(&staged, &target)?;
            write_linux_entry(setup, log, &target)?;
            let mut record = read_linux_record(setup).unwrap_or_else(|| json!({}));
            record["desktop"] = json!({"version": version, "file": target.display().to_string()});
            let path = linux_record(setup);
            fs::write(&path, record.to_string()).map_err(|error| files_problem(&path, error))
        }
    }
}

/// Writes the menu entry and, when the AppImage can give one, its icon.
fn write_linux_entry(setup: &Setup, log: &Arc<Mutex<Log>>, appimage: &Path) -> Result<(), Problem> {
    let entry = linux_desktop_file(setup);
    let applications = entry.parent().map(Path::to_path_buf).unwrap_or_default();
    fs::create_dir_all(&applications).map_err(|error| files_problem(&applications, error))?;
    let icon = extract_linux_icon(setup, log, appimage);
    let text = format!(
        "[Desktop Entry]\nType=Application\nName={DESKTOP_NAME}\nComment=Analyze investments with the Investment Analysis Engine\nExec=\"{}\"\nTerminal=false\nCategories=Office;Finance;\n{}",
        appimage.display(),
        icon.map(|path| format!("Icon={}\n", path.display()))
            .unwrap_or_default()
    );
    fs::write(&entry, text).map_err(|error| files_problem(&entry, error))
}

/// Takes the icon out of the AppImage (`--appimage-extract .DirIcon`); a failure only means a menu entry without an
/// icon.
fn extract_linux_icon(setup: &Setup, log: &Arc<Mutex<Log>>, appimage: &Path) -> Option<PathBuf> {
    let folder = linux_apps_folder(setup).join("icon-work");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).ok()?;
    let mut command = Command::new(appimage);
    command
        .arg("--appimage-extract")
        .arg(".DirIcon")
        .current_dir(&folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let extracted = command.status().ok().filter(|status| status.success());
    let icon = extracted
        .map(|_| folder.join("squashfs-root").join(".DirIcon"))
        .filter(|path| path.is_file());
    let kept = icon.and_then(|path| {
        let target = linux_apps_folder(setup).join(format!("{DESKTOP_PROGRAM}.png"));
        fs::copy(&path, &target).ok().map(|_| target)
    });
    let _ = fs::remove_dir_all(&folder);
    line(
        log,
        &format!("icon {}", if kept.is_some() { "kept" } else { "none" }),
    );
    kept
}

/// What an app action reports: the version that is installed after it.
pub fn version_result(version: &str) -> Value {
    json!({ "version": version })
}

/// Installs or updates the desktop app.
pub fn install_desktop(
    setup: &Setup,
    catalogue: &Catalogue,
    reporter: &mut dyn Reporter,
    log: &Arc<Mutex<Log>>,
) -> Result<Value, Problem> {
    let program = catalogue.program(DESKTOP).ok_or_else(|| {
        Problem::new(
            problem::APP_NOT_AVAILABLE,
            "the catalogue lists no desktop app",
        )
    })?;
    let file = package_file(program, setup.platform)?;
    engine_is_enough(setup, program)?;
    if let Some(installed) = installed_desktop(setup)
        && compare_versions(&installed.version, &program.version)
            .is_some_and(|order| order == std::cmp::Ordering::Greater)
    {
        return Err(Problem::new(
            problem::APP_NOT_NEWER,
            format!(
                "the desktop app {} is newer than {}",
                installed.version, program.version
            ),
        ));
    }
    if desktop_running(setup) {
        return Err(Problem::new(problem::APP_RUNNING, "the desktop app runs"));
    }
    let scratch = ScratchFolder::new()?;
    let package = fetch_into(setup, file, scratch.path(), log)?;
    reporter.step("files-checked", &Value::Null);
    put_desktop(setup, log, &package, &program.version)?;
    reporter.step("app-installed", &Value::Null);
    Ok(version_result(&program.version))
}

/// Removes the desktop app when it is installed. Its databases, settings and logs stay.
pub fn remove_desktop(
    setup: &Setup,
    reporter: &mut dyn Reporter,
    log: &Arc<Mutex<Log>>,
) -> Result<Value, Problem> {
    let removed = |reporter: &mut dyn Reporter| {
        reporter.step("app-removed", &Value::Null);
        Ok(Value::Null)
    };
    if installed_desktop(setup).is_none() {
        return removed(reporter);
    }
    if desktop_running(setup) {
        return Err(Problem::new(problem::APP_RUNNING, "the desktop app runs"));
    }
    match setup.system {
        System::Windows => {
            let entry = windows_entry(setup).ok_or_else(|| {
                Problem::new(problem::APP_REMOVE_FAILED, "the uninstall entry is gone")
            })?;
            run_checked(
                setup,
                log,
                &entry.uninstall.display().to_string(),
                &os(&["/S"]),
            )?;
            // The uninstaller copies itself and ends at once; the app is gone when its entry is gone.
            for _ in 0..UNINSTALL_ATTEMPTS {
                if windows_entry(setup).is_none() {
                    return removed(reporter);
                }
                thread::sleep(UNINSTALL_PAUSE);
            }
            Err(Problem::new(
                problem::APP_REMOVE_FAILED,
                "the uninstall did not end in time",
            ))
        }
        System::MacOs => {
            let app = mac_app(setup);
            fs::remove_dir_all(&app).map_err(|error| {
                Problem::new(
                    problem::APP_REMOVE_FAILED,
                    format!("{}: {error}", app.display()),
                )
            })?;
            removed(reporter)
        }
        System::Linux => {
            for path in [
                linux_apps_folder(setup).join(format!("{DESKTOP_PROGRAM}.AppImage")),
                linux_apps_folder(setup).join(format!("{DESKTOP_PROGRAM}.png")),
                linux_desktop_file(setup),
            ] {
                if let Err(error) = fs::remove_file(&path)
                    && error.kind() != io::ErrorKind::NotFound
                {
                    return Err(Problem::new(
                        problem::APP_REMOVE_FAILED,
                        format!("{}: {error}", path.display()),
                    ));
                }
            }
            if let Some(mut record) = read_linux_record(setup) {
                if let Some(object) = record.as_object_mut() {
                    object.remove("desktop");
                }
                let path = linux_record(setup);
                fs::write(&path, record.to_string())
                    .map_err(|error| files_problem(&path, error))?;
            }
            removed(reporter)
        }
    }
}

/// Where the running suite installer sits, when it can replace itself there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelfTarget {
    /// Windows: the setup program runs over the installed program.
    Windows { executable: PathBuf },
    /// macOS: the `.app` folder that holds the running program.
    Mac { app: PathBuf },
    /// Linux: the AppImage file.
    Linux { appimage: PathBuf },
}

/// Finds out whether the running suite installer can replace itself, and where it sits.
pub fn self_target(setup: &Setup, executable: &Path) -> Option<SelfTarget> {
    if cfg!(debug_assertions) && !cfg!(test) {
        return None;
    }
    match setup.system {
        System::Windows => executable.is_file().then(|| SelfTarget::Windows {
            executable: executable.to_path_buf(),
        }),
        System::MacOs => {
            let app = executable
                .ancestors()
                .find(|path| path.extension().is_some_and(|extension| extension == "app"))?
                .to_path_buf();
            // A program that runs from a disk image cannot replace itself.
            (!app.starts_with("/Volumes") && app.parent().is_some_and(writable))
                .then_some(SelfTarget::Mac { app })
        }
        System::Linux => {
            let appimage = PathBuf::from(setup.environment.get("APPIMAGE")?);
            appimage.is_file().then_some(SelfTarget::Linux { appimage })
        }
    }
}

/// The record of where the suite installer is, for other apps: the desktop app's **Open installer** button reads it.
pub fn suite_record(setup: &Setup) -> PathBuf {
    suite_folder(setup).join("suite-installer.json")
}

/// Writes the record of where the running suite installer is: `{"format": 1, "version": ..., "program": ...}`. The
/// program is the `.exe` on Windows, the `.app` folder on macOS and the AppImage file on Linux. A development build, or a
/// program that runs where it cannot stay (a macOS disk image), writes no record. A record that cannot be written is no
/// problem for the suite installer itself.
pub fn write_suite_record(setup: &Setup, executable: &Path) {
    let Some(target) = self_target(setup, executable) else {
        return;
    };
    let program = match target {
        SelfTarget::Windows { executable } => executable,
        SelfTarget::Mac { app } => app,
        SelfTarget::Linux { appimage } => appimage,
    };
    let record = json!({
        "format": 1,
        "version": env!("CARGO_PKG_VERSION"),
        "program": program.display().to_string(),
    });
    let path = suite_record(setup);
    if let Some(folder) = path.parent() {
        let _ = fs::create_dir_all(folder);
    }
    let _ = fs::write(&path, format!("{record:#}\n"));
}

fn writable(folder: &Path) -> bool {
    fs::metadata(folder).is_ok_and(|metadata| !metadata.permissions().readonly())
}

/// The folder where a downloaded suite installer package waits for the new program to start. The new program deletes it
/// at its start.
pub fn self_update_folder(setup: &Setup) -> PathBuf {
    suite_folder(setup).join("self-update")
}

/// The file that a self-update leaves for the new program: the version that the update should have installed. The new
/// program reads it at its start and deletes it.
pub fn self_update_marker(setup: &Setup) -> PathBuf {
    suite_folder(setup).join("self-update-expected")
}

fn detach(command: &mut Command) {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        // The command shell gets a hidden console that its own commands (ping, the setup program) share. With
        // DETACHED_PROCESS the shell has no console, and each command opens a visible console window of its own.
        command.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
}

/// Replaces the running suite installer with the one in the catalogue and starts the new one a moment later. The
/// caller ends this process after it reported the result.
pub fn self_update(
    setup: &Setup,
    catalogue: &Catalogue,
    executable: &Path,
    reporter: &mut dyn Reporter,
    log: &Arc<Mutex<Log>>,
    start_new: bool,
) -> Result<Value, Problem> {
    let unavailable =
        |detail: &str| Problem::new(problem::SELF_UPDATE_UNAVAILABLE, detail.to_string());
    let program = catalogue
        .program(SUITE)
        .ok_or_else(|| unavailable("the catalogue lists no suite installer"))?;
    let file = package_file(program, setup.platform)?;
    let current = env!("CARGO_PKG_VERSION");
    if compare_versions(&program.version, current) != Some(std::cmp::Ordering::Greater) {
        return Err(Problem::new(
            problem::APP_NOT_NEWER,
            format!(
                "the suite installer {current} is not older than {}",
                program.version
            ),
        ));
    }
    let target = self_target(setup, executable).ok_or_else(|| {
        unavailable("the suite installer does not run from a place it can replace")
    })?;
    let folder = self_update_folder(setup);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).map_err(|error| files_problem(&folder, error))?;
    let result = (|| {
        let package = fetch_into(setup, file, &folder, log)?;
        reporter.step("files-checked", &Value::Null);
        match &target {
            SelfTarget::Windows { executable } => {
                if start_new {
                    start_windows_setup(&package, executable, log)?;
                }
            }
            SelfTarget::Mac { app } => {
                let staging = app
                    .parent()
                    .map(|parent| parent.join(".investment-analysis-staging"))
                    .unwrap_or_default();
                let unpacked = unpack_app(setup, log, &package, &staging);
                let placed = unpacked.and_then(|new| {
                    let found = mac_version(&new).unwrap_or_default();
                    if found != program.version {
                        return Err(Problem::new(
                            problem::APP_SETUP_FAILED,
                            format!(
                                "the package holds version {found:?}, not {}",
                                program.version
                            ),
                        ));
                    }
                    replace_path(&new, app)
                });
                let _ = fs::remove_dir_all(&staging);
                placed?;
                if start_new {
                    let mut command = Command::new("sh");
                    command.arg("-c").arg("sleep 1; open -n \"$0\"").arg(app);
                    detach(&mut command);
                    command.spawn().map_err(|error| {
                        Problem::new(problem::APP_SETUP_FAILED, error.to_string())
                    })?;
                }
            }
            SelfTarget::Linux { appimage } => {
                let staged = appimage.with_file_name(format!(
                    "{}.new",
                    appimage
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_default()
                ));
                fs::copy(&package, &staged).map_err(|error| files_problem(&staged, error))?;
                make_executable(&staged)?;
                fs::rename(&staged, appimage).map_err(|error| files_problem(appimage, error))?;
                if start_new {
                    let mut command = Command::new("sh");
                    command.arg("-c").arg("sleep 1; exec \"$0\"").arg(appimage);
                    for name in ["APPIMAGE", "APPDIR", "OWD", "ARGV0"] {
                        command.env_remove(name);
                    }
                    detach(&mut command);
                    command.spawn().map_err(|error| {
                        Problem::new(problem::APP_SETUP_FAILED, error.to_string())
                    })?;
                }
            }
        }
        let marker = self_update_marker(setup);
        fs::write(&marker, &program.version).map_err(|error| files_problem(&marker, error))?;
        reporter.step("suite-replaced", &Value::Null);
        Ok(version_result(&program.version))
    })();
    // A Windows setup program still needs its file when this process ends; the new program deletes the folder.
    if !matches!(target, SelfTarget::Windows { .. }) || result.is_err() {
        let _ = fs::remove_dir_all(&folder);
    }
    result
}

/// Runs the new setup in silent mode after this process ended, then starts the new program.
fn start_windows_setup(
    setup_program: &Path,
    executable: &Path,
    log: &Arc<Mutex<Log>>,
) -> Result<(), Problem> {
    let mut command = Command::new("cmd.exe");
    let text = format!(
        "/C \"ping -n 3 127.0.0.1 >nul & \"{}\" /S & start \"\" \"{}\"\"",
        setup_program.display(),
        executable.display()
    );
    line(log, &format!("start cmd.exe {text}"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.raw_arg(text);
    }
    #[cfg(not(windows))]
    {
        command.arg(text);
    }
    detach(&mut command);
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| Problem::new(problem::APP_SETUP_FAILED, error.to_string()))
}

/// Downloads a catalogue file into `folder` and checks it.
fn fetch_into(
    setup: &Setup,
    file: &crate::catalogue::CatalogueFile,
    folder: &Path,
    log: &Arc<Mutex<Log>>,
) -> Result<PathBuf, Problem> {
    let path = folder.join(&file.name);
    line(log, &format!("download {} ({})", file.url, file.sha256));
    crate::download::fetch_checked(setup.fetcher.as_ref(), &file.url, &path, &file.sha256)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::tests::fake_setup;
    use crate::catalogue::tests::test_folder;

    #[test]
    fn registry_text_gives_the_version_and_the_uninstall_command() {
        let text = "\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Investment Analysis Desktop\n    DisplayName    REG_SZ    Investment Analysis Desktop\n    DisplayVersion    REG_SZ    0.1.0\n    UninstallString    REG_SZ    \"C:\\Users\\a\\AppData\\Local\\Investment Analysis Desktop\\uninstall.exe\"\n";

        assert_eq!(
            registry_value(text, "DisplayVersion").as_deref(),
            Some("0.1.0")
        );
        assert_eq!(
            registry_value(text, "UninstallString").as_deref(),
            Some("\"C:\\Users\\a\\AppData\\Local\\Investment Analysis Desktop\\uninstall.exe\"")
        );
        assert_eq!(registry_value(text, "Missing"), None);
    }

    #[test]
    fn the_plist_gives_the_version() {
        let text = "<dict><key>CFBundleName</key><string>X</string>\n<key>CFBundleShortVersionString</key>\n<string>0.3.1</string></dict>";

        assert_eq!(
            plist_string(text, "CFBundleShortVersionString").as_deref(),
            Some("0.3.1")
        );
        assert_eq!(plist_string(text, "Nope"), None);
    }

    #[test]
    fn a_file_address_names_a_local_path() {
        if cfg!(windows) {
            assert_eq!(
                file_url_path("file:///C:/x/y.exe"),
                Some(PathBuf::from("C:/x/y.exe"))
            );
        } else {
            assert_eq!(
                file_url_path("file:///tmp/y"),
                Some(PathBuf::from("/tmp/y"))
            );
        }
        assert_eq!(file_url_path("https://x"), None);
    }

    #[cfg(unix)]
    mod unix {
        use super::*;
        use crate::actions::tests::{Silent, scratch_log};
        use crate::catalogue::{CatalogueFile, Program};
        use std::sync::atomic::{AtomicBool, Ordering};

        struct Fake {
            running: AtomicBool,
        }

        impl Machine for Fake {
            fn run(&self, program: &str, args: &[OsString]) -> io::Result<Ran> {
                match program {
                    "pgrep" => Ok(Ran {
                        code: i32::from(!self.running.load(Ordering::SeqCst)),
                        stdout: String::new(),
                    }),
                    _ => RealMachine.run(program, args),
                }
            }
        }

        fn catalogue_with(desktop: Program) -> Catalogue {
            Catalogue {
                format: 1,
                sequence: 1,
                published: "2026-12-16T00:00:00Z".into(),
                programs: vec![desktop],
            }
        }

        fn make_engine(setup: &Setup, version: &str) {
            fs::create_dir_all(setup.runtime.join("installs/x/venv")).unwrap();
            fs::write(
                setup.runtime.join("current.json"),
                format!(r#"{{"install": "x", "engine_version": "{version}"}}"#),
            )
            .unwrap();
        }

        /// A `.app.tar.gz` that holds `Investment Analysis Desktop.app` with the given version.
        fn mac_package(folder: &Path, version: &str) -> (PathBuf, String) {
            let app = folder.join("build").join("Investment Analysis Desktop.app");
            fs::create_dir_all(app.join("Contents")).unwrap();
            fs::write(
                app.join("Contents").join("Info.plist"),
                format!("<key>CFBundleShortVersionString</key><string>{version}</string>"),
            )
            .unwrap();
            let archive = folder.join(format!("desktop-{version}.app.tar.gz"));
            let ran = RealMachine
                .run(
                    "tar",
                    &[
                        OsString::from("-czf"),
                        archive.clone().into_os_string(),
                        OsString::from("-C"),
                        folder.join("build").into_os_string(),
                        OsString::from("Investment Analysis Desktop.app"),
                    ],
                )
                .unwrap();
            assert_eq!(ran.code, 0);
            fs::remove_dir_all(folder.join("build")).unwrap();
            let sha = crate::download::sha256_of(&archive).unwrap();
            (archive, sha)
        }

        fn desktop_program(file: &Path, sha: &str, version: &str) -> Program {
            Program {
                id: DESKTOP.into(),
                name: "Investment Analysis Desktop".into(),
                version: version.into(),
                minimum_engine: "0.2.0a14".into(),
                files: vec![CatalogueFile {
                    name: file.file_name().unwrap().to_string_lossy().into_owned(),
                    url: format!("file://{}", file.display()),
                    sha256: sha.into(),
                    platforms: vec![],
                }],
            }
        }

        #[test]
        fn the_mac_app_is_installed_updated_and_removed() {
            let folder = test_folder("mac-app");
            let mut setup = fake_setup(&folder, System::MacOs);
            setup.machine = Arc::new(Fake {
                running: AtomicBool::new(false),
            });
            make_engine(&setup, "0.2.0a14");
            let log = scratch_log(&folder);
            let (one, sha_one) = mac_package(&folder, "0.1.0");
            let (two, sha_two) = mac_package(&folder, "0.2.0");

            assert_eq!(installed_desktop(&setup), None);
            let result = install_desktop(
                &setup,
                &catalogue_with(desktop_program(&one, &sha_one, "0.1.0")),
                &mut Silent,
                &log,
            )
            .unwrap();
            assert_eq!(result["version"], "0.1.0");
            assert_eq!(installed_desktop(&setup).unwrap().version, "0.1.0");

            install_desktop(
                &setup,
                &catalogue_with(desktop_program(&two, &sha_two, "0.2.0")),
                &mut Silent,
                &log,
            )
            .unwrap();
            assert_eq!(installed_desktop(&setup).unwrap().version, "0.2.0");
            let applications: Vec<_> = fs::read_dir(home(&setup).join("Applications"))
                .unwrap()
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            assert_eq!(applications, ["Investment Analysis Desktop.app"]);

            // The suite installer never installs an older version.
            let older = install_desktop(
                &setup,
                &catalogue_with(desktop_program(&one, &sha_one, "0.1.0")),
                &mut Silent,
                &log,
            )
            .unwrap_err();
            assert_eq!(older.reason, problem::APP_NOT_NEWER);

            remove_desktop(&setup, &mut Silent, &log).unwrap();
            assert_eq!(installed_desktop(&setup), None);
        }

        #[test]
        fn a_running_app_or_a_missing_engine_changes_nothing() {
            let folder = test_folder("mac-blocked");
            let mut setup = fake_setup(&folder, System::MacOs);
            let machine = Arc::new(Fake {
                running: AtomicBool::new(true),
            });
            setup.machine = machine.clone();
            let log = scratch_log(&folder);
            let (package, sha) = mac_package(&folder, "0.1.0");
            let catalogue = catalogue_with(desktop_program(&package, &sha, "0.1.0"));

            let no_engine = install_desktop(&setup, &catalogue, &mut Silent, &log).unwrap_err();
            assert_eq!(no_engine.reason, problem::ENGINE_TOO_OLD);

            make_engine(&setup, "0.2.0a13");
            let too_old = install_desktop(&setup, &catalogue, &mut Silent, &log).unwrap_err();
            assert_eq!(too_old.reason, problem::ENGINE_TOO_OLD);

            make_engine(&setup, "0.2.0a14");
            let running = install_desktop(&setup, &catalogue, &mut Silent, &log).unwrap_err();
            assert_eq!(running.reason, problem::APP_RUNNING);
            assert_eq!(installed_desktop(&setup), None);

            machine.running.store(false, Ordering::SeqCst);
            install_desktop(&setup, &catalogue, &mut Silent, &log).unwrap();
            machine.running.store(true, Ordering::SeqCst);
            let kept = remove_desktop(&setup, &mut Silent, &log).unwrap_err();
            assert_eq!(kept.reason, problem::APP_RUNNING);
            assert!(installed_desktop(&setup).is_some());
        }

        #[test]
        fn a_package_with_another_version_leaves_the_old_app_in_place() {
            let folder = test_folder("mac-wrong-version");
            let mut setup = fake_setup(&folder, System::MacOs);
            setup.machine = Arc::new(Fake {
                running: AtomicBool::new(false),
            });
            make_engine(&setup, "0.2.0a14");
            let log = scratch_log(&folder);
            let (one, sha_one) = mac_package(&folder, "0.1.0");
            install_desktop(
                &setup,
                &catalogue_with(desktop_program(&one, &sha_one, "0.1.0")),
                &mut Silent,
                &log,
            )
            .unwrap();
            let (two, sha_two) = mac_package(&folder, "0.2.0");

            // The catalogue says 0.3.0, the package holds 0.2.0.
            let error = install_desktop(
                &setup,
                &catalogue_with(desktop_program(&two, &sha_two, "0.3.0")),
                &mut Silent,
                &log,
            )
            .unwrap_err();

            assert_eq!(error.reason, problem::APP_SETUP_FAILED);
            assert_eq!(installed_desktop(&setup).unwrap().version, "0.1.0");
        }

        #[test]
        fn a_linux_app_gets_a_menu_entry_and_a_record() {
            let folder = test_folder("linux-app");
            let mut setup = fake_setup(&folder, System::Linux);
            setup.machine = Arc::new(Fake {
                running: AtomicBool::new(false),
            });
            make_engine(&setup, "0.2.0a14");
            let log = scratch_log(&folder);
            let package = folder.join("desktop.AppImage");
            fs::write(&package, "#!/bin/sh\nexit 0\n").unwrap();
            let sha = crate::download::sha256_of(&package).unwrap();
            let catalogue = catalogue_with(desktop_program(&package, &sha, "0.1.0"));

            install_desktop(&setup, &catalogue, &mut Silent, &log).unwrap();

            let installed = installed_desktop(&setup).unwrap();
            assert_eq!(installed.version, "0.1.0");
            let entry = fs::read_to_string(linux_desktop_file(&setup)).unwrap();
            assert!(entry.contains("Name=Investment Analysis Desktop"));
            assert!(entry.contains("investment-analysis-desktop.AppImage"));

            remove_desktop(&setup, &mut Silent, &log).unwrap();
            assert_eq!(installed_desktop(&setup), None);
            assert!(!linux_desktop_file(&setup).exists());
        }

        #[test]
        fn the_suite_installer_replaces_itself_on_linux_and_mac() {
            let folder = test_folder("self-update");
            let log = scratch_log(&folder);

            // Linux: the AppImage file is replaced.
            let mut setup = fake_setup(&folder, System::Linux);
            setup.machine = Arc::new(Fake {
                running: AtomicBool::new(false),
            });
            let appimage = folder.join("Suite.AppImage");
            fs::write(&appimage, "old").unwrap();
            setup
                .environment
                .insert("APPIMAGE".into(), appimage.display().to_string());
            let package = folder.join("suite-new.AppImage");
            fs::write(&package, "new").unwrap();
            let sha = crate::download::sha256_of(&package).unwrap();
            let mut program = desktop_program(&package, &sha, "9.0.0");
            program.id = SUITE.into();
            let result = self_update(
                &setup,
                &catalogue_with(program),
                Path::new("/unused"),
                &mut Silent,
                &log,
                false,
            )
            .unwrap();
            assert_eq!(result["version"], "9.0.0");
            assert_eq!(fs::read_to_string(&appimage).unwrap(), "new");
            assert!(!self_update_folder(&setup).exists());

            // macOS: the app folder that holds the running program is replaced.
            let mut setup = fake_setup(&folder, System::MacOs);
            setup.machine = Arc::new(Fake {
                running: AtomicBool::new(false),
            });
            let applications = home(&setup).join("Applications");
            let old_app = applications.join("Investment Analysis Desktop.app");
            fs::create_dir_all(old_app.join("Contents").join("MacOS")).unwrap();
            fs::write(
                old_app.join("Contents").join("Info.plist"),
                "<key>CFBundleShortVersionString</key><string>0.1.0</string>",
            )
            .unwrap();
            let (archive, sha) = mac_package(&folder, "9.0.0");
            let mut program = desktop_program(&archive, &sha, "9.0.0");
            program.id = SUITE.into();
            let executable = old_app.join("Contents").join("MacOS").join("suite");
            fs::write(&executable, "").unwrap();
            self_update(
                &setup,
                &catalogue_with(program),
                &executable,
                &mut Silent,
                &log,
                false,
            )
            .unwrap();
            assert_eq!(mac_version(&old_app).unwrap(), "9.0.0");
            // The new program reads the version that the update should have installed.
            assert_eq!(
                fs::read_to_string(self_update_marker(&setup)).unwrap(),
                "9.0.0"
            );
        }

        #[test]
        fn a_suite_installer_that_is_not_older_is_not_installed() {
            let folder = test_folder("self-not-newer");
            let log = scratch_log(&folder);
            let setup = fake_setup(&folder, System::Linux);
            let package = folder.join("p");
            fs::write(&package, "x").unwrap();
            let sha = crate::download::sha256_of(&package).unwrap();
            let mut program = desktop_program(&package, &sha, "0.0.1");
            program.id = SUITE.into();

            let error = self_update(
                &setup,
                &catalogue_with(program),
                Path::new("/unused"),
                &mut Silent,
                &log,
                false,
            )
            .unwrap_err();

            assert_eq!(error.reason, problem::APP_NOT_NEWER);
        }
    }

    #[test]
    fn a_mac_program_on_a_disk_image_cannot_replace_itself() {
        let folder = test_folder("self-volume");
        let setup = fake_setup(&folder, System::MacOs);

        assert_eq!(
            self_target(
                &setup,
                Path::new("/Volumes/Suite/Suite.app/Contents/MacOS/suite")
            ),
            None
        );
    }

    #[test]
    fn the_record_names_the_running_appimage() {
        let folder = test_folder("record-linux");
        let mut setup = fake_setup(&folder, System::Linux);
        let appimage = folder.join("Suite.AppImage");
        fs::write(&appimage, "x").unwrap();
        setup
            .environment
            .insert("APPIMAGE".into(), appimage.display().to_string());

        write_suite_record(&setup, Path::new("/tmp/.mount_x/usr/bin/suite"));

        let record: Value =
            serde_json::from_str(&fs::read_to_string(suite_record(&setup)).unwrap()).unwrap();
        assert_eq!(record["format"], 1);
        assert_eq!(record["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(record["program"], appimage.display().to_string());
    }

    #[test]
    fn the_record_names_the_mac_app_folder() {
        let folder = test_folder("record-mac");
        let setup = fake_setup(&folder, System::MacOs);
        let app = folder.join("Applications").join("Suite.app");
        let executable = app.join("Contents").join("MacOS").join("suite");
        fs::create_dir_all(executable.parent().unwrap()).unwrap();

        write_suite_record(&setup, &executable);

        let record: Value =
            serde_json::from_str(&fs::read_to_string(suite_record(&setup)).unwrap()).unwrap();
        assert_eq!(record["program"], app.display().to_string());
    }

    #[test]
    fn a_program_on_a_disk_image_writes_no_record() {
        let folder = test_folder("record-volume");
        let setup = fake_setup(&folder, System::MacOs);

        write_suite_record(
            &setup,
            Path::new("/Volumes/Suite/Suite.app/Contents/MacOS/suite"),
        );

        assert!(!suite_record(&setup).exists());
    }

    #[test]
    fn windows_reads_the_app_from_the_uninstall_entry() {
        struct Registry;
        impl Machine for Registry {
            fn run(&self, program: &str, _args: &[OsString]) -> io::Result<Ran> {
                Ok(match program {
                    "reg" => Ran {
                        code: 0,
                        stdout: "    DisplayVersion    REG_SZ    0.4.0\n    UninstallString    REG_SZ    \"C:\\a\\uninstall.exe\"\n".into(),
                    },
                    _ => Ran {
                        code: 0,
                        stdout: "\"investment-analysis-desktop.exe\",\"4242\"".into(),
                    },
                })
            }
        }
        let folder = test_folder("windows-entry");
        let mut setup = fake_setup(&folder, System::Windows);
        setup.machine = Arc::new(Registry);

        let installed = installed_desktop(&setup).unwrap();
        assert_eq!(installed.version, "0.4.0");
        assert!(desktop_running(&setup));
        assert_eq!(
            windows_entry(&setup).unwrap().uninstall,
            PathBuf::from("C:\\a\\uninstall.exe")
        );
    }
}
