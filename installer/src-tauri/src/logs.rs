//! One log file for each action, in the suite installer's own folder. The newest files are kept.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// How many log files are kept.
pub const KEEP: usize = 10;

pub struct Log {
    path: PathBuf,
    file: Option<fs::File>,
}

impl Log {
    /// Starts a new log for `action` in `folder` and deletes the oldest files beyond [`KEEP`].
    pub fn start(folder: &Path, action: &str) -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis())
            .unwrap_or_default();
        let path = folder.join(format!("{stamp:015}-{action}.log"));
        let file = fs::create_dir_all(folder)
            .and_then(|()| fs::File::create(&path))
            .ok();
        let _ = prune(folder, KEEP);
        Self { path, file }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn line(&mut self, text: &str) {
        if let Some(file) = self.file.as_mut() {
            let _ = writeln!(file, "{text}");
            let _ = file.flush();
        }
    }
}

/// Deletes the oldest `.log` files in `folder` so that `keep` remain. The names start with a fixed-width time, so
/// the name order is the time order.
pub fn prune(folder: &Path, keep: usize) -> io::Result<()> {
    let mut logs: Vec<PathBuf> = fs::read_dir(folder)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "log"))
        .collect();
    logs.sort();
    let excess = logs.len().saturating_sub(keep);
    for path in logs.into_iter().take(excess) {
        let _ = fs::remove_file(path);
    }
    Ok(())
}

/// The text of a log file, or an empty text when it cannot be read.
pub fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::tests::test_folder;

    #[test]
    fn only_the_newest_logs_are_kept() {
        let folder = test_folder("logs");
        for index in 0..12 {
            fs::write(folder.join(format!("{index:015}-install.log")), "x").unwrap();
        }
        fs::write(folder.join("notes.txt"), "kept").unwrap();

        prune(&folder, KEEP).unwrap();

        let mut names: Vec<String> = fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names.len(), KEEP + 1);
        assert_eq!(names[0], "000000000000002-install.log");
        assert!(names.contains(&"notes.txt".to_string()));
    }

    #[test]
    fn a_log_holds_its_lines() {
        let folder = test_folder("log-lines");
        let mut log = Log::start(&folder, "install");
        log.line("one");
        log.line("two");

        assert_eq!(read(log.path()), "one\ntwo\n");
    }
}
