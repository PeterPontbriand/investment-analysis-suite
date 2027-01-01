//! A failure that the screen explains: a reason code that selects the text, and a detail for the log.

use std::fmt;

use serde::Serialize;

/// The catalogue could not be downloaded.
pub const CATALOGUE_UNREACHABLE: &str = "catalogue_unreachable";
/// The catalogue's signature does not match the trusted key.
pub const CATALOGUE_SIGNATURE: &str = "catalogue_signature";
/// The catalogue is not a valid format 1 catalogue.
pub const CATALOGUE_INVALID: &str = "catalogue_invalid";
/// The catalogue is older than one that was already accepted.
pub const CATALOGUE_OLDER: &str = "catalogue_older";
/// This build has no key that signs real catalogues yet.
pub const NO_CATALOGUE_KEY: &str = "no_catalogue_key";
/// A program file could not be downloaded.
pub const DOWNLOAD_FAILED: &str = "download_failed";
/// A downloaded file does not match the catalogue's checksum.
pub const CHECKSUM_MISMATCH: &str = "checksum_mismatch";
/// The bundled `uv` was not found beside the application.
pub const UV_MISSING: &str = "uv_missing";
/// The engine's install script reported a failure; the detail is its one-line message.
pub const SCRIPT_FAILED: &str = "script_failed";
/// A refresh runs or waits, so the engine service was not stopped.
pub const BUSY: &str = "busy";
/// The person cancelled the action.
pub const CANCELLED: &str = "cancelled";
/// Another action is already running.
pub const ALREADY_RUNNING: &str = "already_running";
/// A file or folder of the suite installer could not be written.
pub const LOCAL_FILES: &str = "local_files";
/// The app runs, so it cannot be changed. The person closes it and tries again.
pub const APP_RUNNING: &str = "app_running";
/// The catalogue has no file of the app for this computer.
pub const APP_NOT_AVAILABLE: &str = "app_not_available";
/// The installed Engine is missing or older than the app needs.
pub const ENGINE_TOO_OLD: &str = "engine_too_old";
/// The catalogue's version is not newer than the installed one; the suite installer never installs an older one.
pub const APP_NOT_NEWER: &str = "app_not_newer";
/// The app's setup or copy did not work.
pub const APP_SETUP_FAILED: &str = "app_setup_failed";
/// The app could not be started.
pub const APP_OPEN_FAILED: &str = "app_open_failed";
/// The app's removal did not work.
pub const APP_REMOVE_FAILED: &str = "app_remove_failed";
/// The suite installer cannot replace itself from where it runs.
pub const SELF_UPDATE_UNAVAILABLE: &str = "self_update_unavailable";

/// The Engine has no `--json` commands for the MCP Adapter, so it is too old for the adapter setup.
pub const ADAPTER_OUTDATED: &str = "adapter_outdated";
/// The MCP Adapter's command did not run or did not answer.
pub const ADAPTER_FAILED: &str = "adapter_failed";
/// The MCP Adapter could not be set up; the detail says why.
pub const ADAPTER_SETUP_FAILED: &str = "adapter_setup_failed";
/// Claude Desktop's settings file is not valid JSON, so it was not changed.
pub const CLAUDE_FILE_UNREADABLE: &str = "claude_file_unreadable";
/// Claude Desktop is not installed on this computer.
pub const CLAUDE_NOT_FOUND: &str = "claude_not_found";
/// LM Studio is not installed on this computer.
pub const LM_STUDIO_NOT_FOUND: &str = "lm_studio_not_found";
/// LM Studio is installed but has never been opened.
pub const LM_STUDIO_NOT_OPENED: &str = "lm_studio_not_opened";
/// The link for LM Studio could not be opened.
pub const LM_STUDIO_OPEN_FAILED: &str = "lm_studio_open_failed";
/// The data-use mode could not be changed.
pub const DATA_USE_FAILED: &str = "data_use_failed";

/// The Engine could not be asked about its service, or could not start, stop or change it.
pub const SERVICE_FAILED: &str = "service_failed";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    pub reason: &'static str,
    pub detail: String,
}

impl Problem {
    pub fn new(reason: &'static str, detail: impl Into<String>) -> Self {
        Self {
            reason,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.reason, self.detail)
    }
}
