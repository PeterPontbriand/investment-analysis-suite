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
