//! Downloads: one HTTPS GET into a file, with a size cap and timeouts, and the SHA-256 check.
//!
//! Only HTTPS addresses are fetched. Redirects are followed a few times, because a release download is redirected to
//! a storage host. A file larger than the cap is thrown away.

use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::problem::{self, Problem};

/// The largest catalogue or signature file.
pub const CATALOGUE_MAX_BYTES: u64 = 1024 * 1024;
/// The largest program file: well above the engine wheels and the application packages.
pub const FILE_MAX_BYTES: u64 = 512 * 1024 * 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const TOTAL_TIMEOUT: Duration = Duration::from_secs(600);
const MAX_REDIRECTS: u32 = 5;
const USER_AGENT: &str = "investment-analysis-suite-installer";

pub trait Fetcher: Send + Sync {
    /// Writes the body of `url` into `destination`. On failure the file does not exist.
    fn fetch(&self, url: &str, destination: &Path, max_bytes: u64) -> Result<(), Problem>;
}

pub struct HttpFetcher;

impl Fetcher for HttpFetcher {
    fn fetch(&self, url: &str, destination: &Path, max_bytes: u64) -> Result<(), Problem> {
        // A check build also copies a local file named by a `file://` address.
        if cfg!(feature = "test-catalogue")
            && let Some(source) = crate::apps::file_url_path(url)
        {
            return fs::copy(&source, destination).map(|_| ()).map_err(|error| {
                Problem::new(
                    problem::DOWNLOAD_FAILED,
                    format!("{}: {error}", source.display()),
                )
            });
        }
        if !url.starts_with("https://") {
            return Err(Problem::new(
                problem::DOWNLOAD_FAILED,
                format!("{url} is not an HTTPS address"),
            ));
        }
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .https_only(true)
            .max_redirects(MAX_REDIRECTS)
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .timeout_global(Some(TOTAL_TIMEOUT))
            .http_status_as_error(false)
            .user_agent(USER_AGENT)
            .build()
            .into();
        let response = agent
            .get(url)
            .call()
            .map_err(|error| Problem::new(problem::DOWNLOAD_FAILED, format!("{url}: {error}")))?;
        if !response.status().is_success() {
            return Err(Problem::new(
                problem::DOWNLOAD_FAILED,
                format!("{url}: the server answered {}", response.status()),
            ));
        }
        let mut body = response.into_body();
        let mut reader = body.as_reader().take(max_bytes + 1);
        let result = write_limited(&mut reader, destination, max_bytes)
            .map_err(|detail| Problem::new(problem::DOWNLOAD_FAILED, format!("{url}: {detail}")));
        if result.is_err() {
            let _ = fs::remove_file(destination);
        }
        result
    }
}

fn write_limited(reader: &mut impl Read, destination: &Path, max_bytes: u64) -> Result<(), String> {
    let mut file = fs::File::create(destination)
        .map_err(|error| format!("the file could not be created: {error}"))?;
    let copied =
        io::copy(reader, &mut file).map_err(|error| format!("the transfer failed: {error}"))?;
    if copied > max_bytes {
        return Err("the file is larger than allowed".to_string());
    }
    Ok(())
}

/// The SHA-256 of a file as lowercase hexadecimal.
pub fn sha256_of(path: &Path) -> io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut digest = Sha256::new();
    let mut buffer = vec![0u8; 1 << 16];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
    }
    Ok(digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// Downloads `url` into `destination` and checks its SHA-256. A file that does not match is deleted.
pub fn fetch_checked(
    fetcher: &dyn Fetcher,
    url: &str,
    destination: &Path,
    sha256: &str,
) -> Result<(), Problem> {
    fetcher.fetch(url, destination, FILE_MAX_BYTES)?;
    let actual = sha256_of(destination).map_err(|error| {
        Problem::new(
            problem::LOCAL_FILES,
            format!("{}: {error}", destination.display()),
        )
    })?;
    if actual != sha256 {
        let _ = fs::remove_file(destination);
        return Err(Problem::new(
            problem::CHECKSUM_MISMATCH,
            format!("{url} has SHA-256 {actual}, not {sha256} as the catalogue says"),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::tests::test_folder;
    use std::io::Cursor;

    struct Serve(&'static [u8]);

    impl Fetcher for Serve {
        fn fetch(&self, _url: &str, destination: &Path, _max: u64) -> Result<(), Problem> {
            fs::write(destination, self.0)
                .map_err(|error| Problem::new(problem::LOCAL_FILES, error.to_string()))
        }
    }

    #[test]
    fn a_plain_address_is_never_fetched() {
        let folder = test_folder("plain");
        let error = HttpFetcher
            .fetch("http://example.test/file", &folder.join("x"), 10)
            .unwrap_err();

        assert_eq!(error.reason, problem::DOWNLOAD_FAILED);
        assert!(!folder.join("x").exists());
    }

    #[test]
    fn a_file_over_the_cap_is_rejected() {
        let folder = test_folder("cap");
        let mut big = Cursor::new(vec![0u8; 11]).take(11);

        assert!(write_limited(&mut big, &folder.join("big"), 10).is_err());
    }

    #[test]
    fn a_matching_file_is_kept_and_a_different_one_is_deleted() {
        let folder = test_folder("checked");
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

        fetch_checked(
            &Serve(b"abc"),
            "https://example.test/a",
            &folder.join("a"),
            abc,
        )
        .unwrap();
        let error = fetch_checked(
            &Serve(b"abd"),
            "https://example.test/b",
            &folder.join("b"),
            abc,
        )
        .unwrap_err();

        assert_eq!(fs::read(folder.join("a")).unwrap(), b"abc");
        assert_eq!(error.reason, problem::CHECKSUM_MISMATCH);
        assert!(!folder.join("b").exists());
    }
}
