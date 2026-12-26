//! A fallback for a WebView2 Runtime whose registry entry names a folder that is not on disk.
//!
//! WebView2 finds the runtime through the version that the registry names. A Windows image can hold runtime files
//! of a newer version than the registry names (the Windows Sandbox does). The window then fails to open with "Could
//! not find the WebView2 Runtime", although the runtime is on disk. In that case the installer names the newest
//! version folder on disk through `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER`, which WebView2 reads before it reads the
//! registry.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use crate::version::compare_versions;

/// The program file that marks a folder as a usable runtime.
const RUNTIME_PROGRAM: &str = "msedgewebview2.exe";

fn has_program(folder: &Path) -> bool {
    folder.join(RUNTIME_PROGRAM).is_file()
}

/// The folder to name through the environment, or `None` when the registered version is usable, or when no
/// version folder with the runtime program exists.
///
/// `root` holds one folder for each installed runtime version; `registered` is the version that the registry names.
pub fn fallback_folder(root: &Path, registered: Option<&str>) -> Option<PathBuf> {
    if let Some(version) = registered
        && has_program(&root.join(version))
    {
        return None;
    }
    let mut best: Option<(String, PathBuf)> = None;
    for entry in std::fs::read_dir(root).ok()?.flatten() {
        let path = entry.path();
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if !has_program(&path) || compare_versions(&name, &name).is_none() {
            continue;
        }
        let newer = best
            .as_ref()
            .is_none_or(|(held, _)| compare_versions(&name, held) == Some(Ordering::Greater));
        if newer {
            best = Some((name, path));
        }
    }
    best.map(|(_, path)| path)
}

/// Names the fallback folder for this process when the registered runtime has no files. It changes nothing when the
/// variable is already set, when the registered runtime is usable, or when no runtime is on disk.
#[cfg(windows)]
pub fn apply() {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const KEY: &str = r"HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
    if std::env::var_os("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER").is_some() {
        return;
    }
    let Some(program_files) =
        std::env::var_os("ProgramFiles(x86)").or_else(|| std::env::var_os("ProgramFiles"))
    else {
        return;
    };
    let root = Path::new(&program_files).join(r"Microsoft\EdgeWebView\Application");
    let registered = Command::new("reg")
        .args(["query", KEY, "/v", "pv"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()
        .and_then(|output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .find(|line| line.trim_start().starts_with("pv"))
                .and_then(|line| line.split_whitespace().last().map(str::to_owned))
        });
    if let Some(folder) = fallback_folder(&root, registered.as_deref()) {
        // SAFETY: this runs at the start of `run`, before any other thread exists.
        unsafe { std::env::set_var("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", folder) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runtime_root(name: &str, versions: &[(&str, bool)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("ias-webview2-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (version, has_program) in versions {
            let folder = root.join(version);
            std::fs::create_dir_all(&folder).unwrap();
            if *has_program {
                std::fs::write(folder.join(RUNTIME_PROGRAM), b"").unwrap();
            }
        }
        root
    }

    #[test]
    fn a_registered_version_with_its_program_needs_no_fallback() {
        let root = runtime_root(
            "usable",
            &[("159.0.4402.72", true), ("159.0.4402.78", true)],
        );
        assert_eq!(fallback_folder(&root, Some("159.0.4402.72")), None);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_registered_version_without_a_folder_falls_back_to_the_newest_folder_with_the_program() {
        let root = runtime_root(
            "stale",
            &[
                ("159.0.4402.66", true),
                ("159.0.4402.78", true),
                ("159.0.4402.99", false),
            ],
        );
        assert_eq!(
            fallback_folder(&root, Some("159.0.4402.72")),
            Some(root.join("159.0.4402.78"))
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn versions_compare_by_number_not_by_text() {
        let root = runtime_root("numbers", &[("99.0.1.0", true), ("159.0.4402.78", true)]);
        assert_eq!(
            fallback_folder(&root, None),
            Some(root.join("159.0.4402.78"))
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn no_runtime_on_disk_gives_no_fallback() {
        let root = runtime_root("empty", &[("159.0.4402.78", false)]);
        assert_eq!(fallback_folder(&root, Some("159.0.4402.72")), None);
        std::fs::remove_dir_all(root).unwrap();
        assert_eq!(fallback_folder(Path::new("does-not-exist-ias"), None), None);
    }
}
