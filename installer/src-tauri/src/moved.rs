//! The rename of the program from "Investment Analysis Suite Installer" to "Investment Analysis Suite Manager", so
//! that an update leaves one entry on the computer and no old name behind.
//!
//! **Windows.** The new setup program installs into a folder with the new name. It removes the old entry and
//! shortcuts, and leaves a copy of the new program in the old folder with `moved-to.txt`, because an old program that
//! updates itself starts the program at its old path. That copy starts the new program and ends. The setup program
//! also writes `moved-from.txt` beside the new program, which then deletes the old folder.
//!
//! **macOS.** An old program that updates itself puts the new program in the old `.app` folder. The new program
//! renames that folder and starts again from there.
//!
//! **Linux.** The AppImage keeps its file name, so nothing has to move.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use crate::places::System;

const OLD_APP: &str = "Investment Analysis Suite Installer.app";
const NEW_APP: &str = "Investment Analysis Suite Manager.app";
const IDENTIFIER: &str = "io.github.peterpontbriand.investment-analysis-suite";
const MOVED_TO: &str = "moved-to.txt";
const MOVED_FROM: &str = "moved-from.txt";
/// What the old Windows install folder holds; only these files are deleted from it.
const OLD_FILES: [&str; 4] = [
    "investment-analysis-suite.exe",
    "uv.exe",
    "uninstall.exe",
    MOVED_TO,
];
const CLEAN_ATTEMPTS: u32 = 20;
const CLEAN_PAUSE: Duration = Duration::from_millis(500);

/// Reads a path from a file that holds UTF-16 (as the setup program writes it) or UTF-8.
fn read_path(file: &Path) -> Option<PathBuf> {
    let bytes = fs::read(file).ok()?;
    let text = match bytes.strip_prefix(&[0xFF, 0xFE]) {
        Some(rest) => String::from_utf16(
            &rest
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_le_bytes(*pair))
                .collect::<Vec<_>>(),
        )
        .ok()?,
        None => String::from_utf8(bytes).ok()?,
    };
    let text = text.trim_matches(['\u{feff}', '\r', '\n', ' ', '\0']);
    (!text.is_empty()).then(|| PathBuf::from(text))
}

/// The program that the copy in the old folder hands over to.
fn forward_target(executable: &Path) -> Option<PathBuf> {
    let target = read_path(&executable.parent()?.join(MOVED_TO))?;
    (target.is_file() && target != executable).then_some(target)
}

/// Deletes the old folder that `moved-from.txt` names. Returns true when nothing is left to do.
fn clean_old_folder(executable: &Path) -> bool {
    let Some(folder) = executable.parent() else {
        return true;
    };
    let note = folder.join(MOVED_FROM);
    let Some(old) = read_path(&note) else {
        return true;
    };
    if old != folder {
        for name in OLD_FILES {
            let _ = fs::remove_file(old.join(name));
        }
        // A folder that holds files of the person's own stays.
        let _ = fs::remove_dir(&old);
        if OLD_FILES.iter().any(|name| old.join(name).exists()) {
            return false;
        }
    }
    let _ = fs::remove_file(note);
    true
}

/// True when `app` is a copy of this program.
fn is_this_program(app: &Path) -> bool {
    fs::read_to_string(app.join("Contents").join("Info.plist"))
        .is_ok_and(|text| text.contains(IDENTIFIER))
}

/// The `.app` folder to start instead of the running one, after the folder with the old name was renamed or removed.
/// Run from the new name, it removes an old copy that is still beside it.
fn mac_move(app: &Path) -> Option<PathBuf> {
    let name = app.file_name()?.to_str()?;
    if name == NEW_APP {
        let old = app.with_file_name(OLD_APP);
        if is_this_program(&old) {
            let _ = fs::remove_dir_all(old);
        }
        return None;
    }
    if name != OLD_APP || app.starts_with("/Volumes") {
        return None;
    }
    let new = app.with_file_name(NEW_APP);
    if new.exists() {
        if !is_this_program(&new) {
            return None;
        }
        let _ = fs::remove_dir_all(app);
    } else {
        fs::rename(app, &new).ok()?;
    }
    Some(new)
}

fn start(mut command: Command) -> bool {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

/// Finishes the rename at the program's start. Returns true when another copy was started, so that this one ends.
pub fn finish(system: System, executable: &Path) -> bool {
    match system {
        System::Windows => {
            if let Some(target) = forward_target(executable) {
                return start(Command::new(target));
            }
            let executable = executable.to_path_buf();
            // The copy in the old folder may still be ending, so the deletion is tried again for a while.
            thread::spawn(move || {
                for _ in 0..CLEAN_ATTEMPTS {
                    if clean_old_folder(&executable) {
                        break;
                    }
                    thread::sleep(CLEAN_PAUSE);
                }
            });
            false
        }
        System::MacOs => {
            let app = executable
                .ancestors()
                .find(|path| path.extension().is_some_and(|extension| extension == "app"));
            app.and_then(mac_move).is_some_and(|new| {
                let mut command = Command::new("open");
                command.arg("-n").arg(new);
                start(command)
            })
        }
        System::Linux => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::tests::test_folder;

    fn utf16(text: &str) -> Vec<u8> {
        [0xFF, 0xFE]
            .into_iter()
            .chain(text.encode_utf16().flat_map(u16::to_le_bytes))
            .collect()
    }

    fn install(folder: &Path) -> PathBuf {
        fs::create_dir_all(folder).unwrap();
        let executable = folder.join(OLD_FILES[0]);
        fs::write(&executable, "program").unwrap();
        executable
    }

    #[test]
    fn the_copy_in_the_old_folder_hands_over_to_the_new_program() {
        let root = test_folder("moved-forward");
        let old = install(&root.join("Installer of Zoë"));
        let new = install(&root.join("Manager of Zoë"));
        assert_eq!(forward_target(&old), None);

        let note = old.with_file_name(MOVED_TO);
        fs::write(&note, utf16(&new.display().to_string())).unwrap();
        assert_eq!(forward_target(&old), Some(new.clone()));

        fs::remove_file(&new).unwrap();
        assert_eq!(forward_target(&old), None);
    }

    #[test]
    fn the_new_program_deletes_the_old_folder_and_keeps_other_files() {
        let root = test_folder("moved-clean");
        let new = install(&root.join("new"));
        let old = install(&root.join("old"));
        let old_folder = old.parent().unwrap().to_path_buf();
        fs::write(old_folder.join("mine.txt"), "keep").unwrap();
        let note = new.with_file_name(MOVED_FROM);
        fs::write(&note, utf16(&old_folder.display().to_string())).unwrap();

        assert!(clean_old_folder(&new));

        assert!(!old.exists() && !note.exists());
        assert!(old_folder.join("mine.txt").exists());
        assert!(new.exists());
    }

    #[test]
    fn a_note_that_names_the_own_folder_deletes_nothing() {
        let root = test_folder("moved-same");
        let new = install(&root.join("new"));
        let note = new.with_file_name(MOVED_FROM);
        fs::write(&note, new.parent().unwrap().display().to_string()).unwrap();

        assert!(clean_old_folder(&new));

        assert!(new.exists() && !note.exists());
    }

    fn bundle(app: &Path, identifier: &str) {
        fs::create_dir_all(app.join("Contents")).unwrap();
        fs::write(app.join("Contents/Info.plist"), identifier).unwrap();
    }

    #[test]
    fn a_mac_app_with_the_old_name_is_renamed() {
        let root = test_folder("moved-mac");
        let old = root.join(OLD_APP);
        bundle(&old, IDENTIFIER);

        assert_eq!(mac_move(&old), Some(root.join(NEW_APP)));

        assert!(!old.exists() && root.join(NEW_APP).is_dir());
        assert_eq!(mac_move(&root.join(NEW_APP)), None);
    }

    #[test]
    fn the_new_mac_app_removes_only_its_own_old_copy() {
        let root = test_folder("moved-mac-both");
        let old = root.join(OLD_APP);
        let new = root.join(NEW_APP);
        bundle(&new, IDENTIFIER);
        bundle(&old, "com.example.other");
        assert_eq!(mac_move(&new), None);
        assert!(old.exists());

        bundle(&old, IDENTIFIER);
        assert_eq!(mac_move(&new), None);
        assert!(!old.exists());
    }
}
