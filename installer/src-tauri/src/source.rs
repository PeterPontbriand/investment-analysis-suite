//! Where the catalogue comes from, and getting it.
//!
//! A release build reads the catalogue on the suite's GitHub Pages site. A check build (the `test-catalogue` feature) reads
//! `IAS_CATALOGUE_URL`, or else the address it was built with in `IAS_TEST_CATALOGUE_URL`; such an address may also be
//! a local file.

use std::fs;
use std::path::Path;

use crate::catalogue::{self, Catalogue};
use crate::download::{CATALOGUE_MAX_BYTES, Fetcher};
use crate::places::Environment;
use crate::problem::{self, Problem};

/// The real catalogue, on the suite's GitHub Pages site. A Pages deploy replaces the catalogue and its signature
/// together, so the two never disagree.
pub const RELEASE_CATALOGUE_URL: &str =
    "https://peterpontbriand.github.io/investment-analysis-suite/catalogue.json";

/// The address of the catalogue for this build.
pub fn catalogue_address(environment: &Environment) -> String {
    if cfg!(feature = "test-catalogue") {
        if let Some(chosen) = environment
            .get("IAS_CATALOGUE_URL")
            .filter(|value| !value.is_empty())
        {
            return chosen.clone();
        }
        if let Some(built) = option_env!("IAS_TEST_CATALOGUE_URL").filter(|value| !value.is_empty())
        {
            return built.to_string();
        }
    }
    RELEASE_CATALOGUE_URL.to_string()
}

fn read(
    fetcher: &dyn Fetcher,
    address: &str,
    scratch: &Path,
    name: &str,
) -> Result<Vec<u8>, Problem> {
    let unreachable = |detail: String| Problem::new(problem::CATALOGUE_UNREACHABLE, detail);
    if !address.starts_with("https://") {
        if !cfg!(feature = "test-catalogue") {
            return Err(unreachable(format!("{address} is not an HTTPS address")));
        }
        return fs::read(address).map_err(|error| unreachable(format!("{address}: {error}")));
    }
    let path = scratch.join(name);
    fetcher
        .fetch(address, &path, CATALOGUE_MAX_BYTES)
        .map_err(|problem| unreachable(problem.detail))?;
    let bytes =
        fs::read(&path).map_err(|error| unreachable(format!("{}: {error}", path.display())));
    let _ = fs::remove_file(&path);
    bytes
}

/// Downloads the catalogue and its signature, checks both and the sequence, and reads the catalogue. The sequence is
/// kept in `suite_folder`, in a file for the trusted key.
pub fn fetch_catalogue(
    fetcher: &dyn Fetcher,
    address: &str,
    suite_folder: &Path,
    scratch: &Path,
) -> Result<Catalogue, Problem> {
    let key = catalogue::trusted_key().ok_or_else(|| {
        Problem::new(
            problem::NO_CATALOGUE_KEY,
            "this build trusts no catalogue key",
        )
    })?;
    fs::create_dir_all(scratch).map_err(|error| {
        Problem::new(
            problem::LOCAL_FILES,
            format!("{}: {error}", scratch.display()),
        )
    })?;
    let bytes = read(fetcher, address, scratch, "catalogue.json")?;
    let signature = read(
        fetcher,
        &format!("{address}.sig"),
        scratch,
        "catalogue.json.sig",
    )?;
    catalogue::open(
        &bytes,
        &signature,
        Some(key),
        &catalogue::sequence_store(suite_folder, key),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_build_reads_the_pages_catalogue() {
        let environment: Environment = [(
            "IAS_CATALOGUE_URL".to_string(),
            "/tmp/elsewhere.json".to_string(),
        )]
        .into();
        let address = catalogue_address(&environment);
        if cfg!(feature = "test-catalogue") {
            assert_eq!(address, "/tmp/elsewhere.json");
        } else {
            assert_eq!(address, RELEASE_CATALOGUE_URL);
        }
    }
}
