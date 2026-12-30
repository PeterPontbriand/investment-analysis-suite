//! The catalogue: the signed list of the suite's programs, their versions and their files.
//!
//! `catalogue.json` is checked as it was downloaded: the Ed25519 signature in `catalogue.json.sig` (base64) covers its
//! exact bytes, so nothing is re-formatted before the check. Only a catalogue whose signature matches the trusted key
//! is read. A catalogue whose `sequence` is lower than the highest one already accepted is refused, so that an old,
//! signed catalogue cannot bring back an older program.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::problem::{self, Problem};
use crate::version::is_version;

/// The catalogue format that this build reads.
pub const FORMAT: u64 = 1;

/// The program identifier of the engine.
pub const ENGINE: &str = "engine";

/// The platform values a file may name.
pub const PLATFORMS: [&str; 6] = [
    "windows-x86_64",
    "windows-aarch64",
    "macos-x86_64",
    "macos-aarch64",
    "linux-x86_64",
    "linux-aarch64",
];

/// The public key of the test catalogue in `installer/test-catalogue/`. Its private key is in the repository, so only
/// check builds (the `test-catalogue` feature) and tests trust it.
pub const TEST_PUBLIC_KEY: &str = "fuelxS9PqNZydtEbkqi6srM7xGge8biSjtmFRnACEqs=";

/// The public key that signs real catalogues, from `installer/catalogue-release-key.txt` (see `build.rs`). Without that
/// file, a build without the `test-catalogue` feature trusts no key and reads no catalogue.
pub const RELEASE_PUBLIC_KEY: Option<&str> = option_env!("IAS_RELEASE_PUBLIC_KEY");

/// The key this build trusts.
pub fn trusted_key() -> Option<&'static str> {
    if cfg!(feature = "test-catalogue") {
        Some(TEST_PUBLIC_KEY)
    } else {
        RELEASE_PUBLIC_KEY
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Catalogue {
    pub format: u64,
    pub sequence: u64,
    pub published: String,
    pub programs: Vec<Program>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Program {
    pub id: String,
    pub name: String,
    pub version: String,
    /// The oldest engine the program works with; empty for the engine itself.
    #[serde(default)]
    pub minimum_engine: String,
    pub files: Vec<CatalogueFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct CatalogueFile {
    pub name: String,
    pub url: String,
    pub sha256: String,
    /// The platforms the file is for; empty means every platform.
    #[serde(default)]
    pub platforms: Vec<String>,
}

impl Catalogue {
    pub fn program(&self, id: &str) -> Option<&Program> {
        self.programs.iter().find(|program| program.id == id)
    }
}

impl Program {
    /// The files of this program that a computer of `platform` needs.
    pub fn files_for(&self, platform: &str) -> Vec<&CatalogueFile> {
        self.files
            .iter()
            .filter(|file| {
                file.platforms.is_empty() || file.platforms.iter().any(|p| p == platform)
            })
            .collect()
    }
}

/// The platform value of this computer.
pub fn current_platform() -> &'static str {
    let system = if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    };
    let processor = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    match (system, processor) {
        ("windows", "aarch64") => "windows-aarch64",
        ("windows", _) => "windows-x86_64",
        ("macos", "aarch64") => "macos-aarch64",
        ("macos", _) => "macos-x86_64",
        (_, "aarch64") => "linux-aarch64",
        _ => "linux-x86_64",
    }
}

/// Checks the signature of the exact catalogue bytes against a base64 public key.
pub fn verify(catalogue: &[u8], signature_text: &[u8], public_key: &str) -> Result<(), Problem> {
    let key_bytes: [u8; 32] = STANDARD
        .decode(public_key.trim())
        .ok()
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or_else(|| {
            Problem::new(
                problem::CATALOGUE_SIGNATURE,
                "the trusted key is not a 32-byte key",
            )
        })?;
    let key = VerifyingKey::from_bytes(&key_bytes).map_err(|_| {
        Problem::new(
            problem::CATALOGUE_SIGNATURE,
            "the trusted key is not a valid key",
        )
    })?;
    let text = std::str::from_utf8(signature_text).map_err(|_| {
        Problem::new(
            problem::CATALOGUE_SIGNATURE,
            "the signature file is not text",
        )
    })?;
    let signature_bytes: [u8; 64] = STANDARD
        .decode(text.trim())
        .ok()
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or_else(|| {
            Problem::new(
                problem::CATALOGUE_SIGNATURE,
                "the signature file holds no 64-byte signature",
            )
        })?;
    key.verify_strict(catalogue, &Signature::from_bytes(&signature_bytes))
        .map_err(|_| {
            Problem::new(
                problem::CATALOGUE_SIGNATURE,
                "the signature does not match the catalogue",
            )
        })
}

fn invalid(detail: impl Into<String>) -> Problem {
    Problem::new(problem::CATALOGUE_INVALID, detail)
}

/// A file name that is safe to write into a folder: no folder part, not hidden, not empty.
pub fn is_safe_file_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && !name.contains(['/', '\\', ':'])
        && name.chars().all(|character| !character.is_control())
}

fn is_sha256(text: &str) -> bool {
    text.len() == 64
        && text
            .chars()
            .all(|character| matches!(character, '0'..='9' | 'a'..='f'))
}

/// Reads and checks a catalogue whose signature was already checked.
pub fn parse(bytes: &[u8]) -> Result<Catalogue, Problem> {
    let catalogue: Catalogue = serde_json::from_slice(bytes)
        .map_err(|error| invalid(format!("the catalogue is not valid: {error}")))?;
    if catalogue.format != FORMAT {
        return Err(invalid(format!(
            "the catalogue has format {}; this suite installer reads format {FORMAT}",
            catalogue.format
        )));
    }
    let mut ids = HashSet::new();
    for program in &catalogue.programs {
        if program.id.is_empty() || !ids.insert(program.id.as_str()) {
            return Err(invalid(format!(
                "the program identifier {:?} is empty or repeated",
                program.id
            )));
        }
        if !is_version(&program.version) {
            return Err(invalid(format!(
                "{} has the version {:?}",
                program.id, program.version
            )));
        }
        if !program.minimum_engine.is_empty() && !is_version(&program.minimum_engine) {
            return Err(invalid(format!(
                "{} has the minimum engine {:?}",
                program.id, program.minimum_engine
            )));
        }
        let mut names = HashSet::new();
        for file in &program.files {
            if !is_safe_file_name(&file.name) || !names.insert(file.name.as_str()) {
                return Err(invalid(format!(
                    "{} has the file name {:?}",
                    program.id, file.name
                )));
            }
            // A check build also accepts `file://` addresses, because its catalogue is signed with the test key.
            let local = cfg!(feature = "test-catalogue") && file.url.starts_with("file://");
            if !file.url.starts_with("https://") && !local {
                return Err(invalid(format!("{} is not an HTTPS address", file.url)));
            }
            if !is_sha256(&file.sha256) {
                return Err(invalid(format!("{} has no lowercase SHA-256", file.name)));
            }
            if let Some(unknown) = file
                .platforms
                .iter()
                .find(|p| !PLATFORMS.contains(&p.as_str()))
            {
                return Err(invalid(format!(
                    "{} names the unknown platform {unknown:?}",
                    file.name
                )));
            }
        }
    }
    Ok(catalogue)
}

/// Accepts `sequence` when it is not lower than the highest sequence stored in `store`, and stores it.
/// The file in `folder` that keeps the highest sequence accepted with `key`. Each key has its own file, so that a
/// catalogue signed with the test key never blocks a real one.
pub fn sequence_store(folder: &Path, key: &str) -> std::path::PathBuf {
    let digest = Sha256::digest(key.trim().as_bytes());
    let hex: String = digest[..8]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    folder.join(format!("catalogue-sequence-{hex}"))
}

pub fn accept_sequence(store: &Path, sequence: u64) -> Result<(), Problem> {
    let highest = match fs::read_to_string(store) {
        Ok(text) => text.trim().parse::<u64>().unwrap_or(0),
        Err(error) if error.kind() == io::ErrorKind::NotFound => 0,
        Err(error) => {
            return Err(Problem::new(
                problem::LOCAL_FILES,
                format!("{}: {error}", store.display()),
            ));
        }
    };
    if sequence < highest {
        return Err(Problem::new(
            problem::CATALOGUE_OLDER,
            format!(
                "the catalogue has sequence {sequence}, but sequence {highest} was already accepted"
            ),
        ));
    }
    if sequence > highest {
        if let Some(folder) = store.parent() {
            fs::create_dir_all(folder).map_err(|error| {
                Problem::new(
                    problem::LOCAL_FILES,
                    format!("{}: {error}", folder.display()),
                )
            })?;
        }
        fs::write(store, format!("{sequence}\n")).map_err(|error| {
            Problem::new(
                problem::LOCAL_FILES,
                format!("{}: {error}", store.display()),
            )
        })?;
    }
    Ok(())
}

/// Checks the signature, reads the catalogue and checks its sequence.
pub fn open(
    bytes: &[u8],
    signature: &[u8],
    key: Option<&str>,
    store: &Path,
) -> Result<Catalogue, Problem> {
    let key = key.ok_or_else(|| {
        Problem::new(
            problem::NO_CATALOGUE_KEY,
            "this build trusts no catalogue key",
        )
    })?;
    verify(bytes, signature, key)?;
    let catalogue = parse(bytes)?;
    accept_sequence(store, catalogue.sequence)?;
    Ok(catalogue)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn each_key_keeps_its_own_sequence() {
        let folder = test_folder("sequence-per-key");
        let test_store = sequence_store(&folder, TEST_PUBLIC_KEY);
        let (_, other_key) = key_pair();
        let other_store = sequence_store(&folder, &other_key);
        assert_ne!(test_store, other_store);
        assert_eq!(
            test_store,
            sequence_store(&folder, &format!("{TEST_PUBLIC_KEY}\n"))
        );
        accept_sequence(&test_store, 5).unwrap();
        accept_sequence(&other_store, 1).unwrap();
        assert!(accept_sequence(&test_store, 4).is_err());
    }

    #[test]
    fn a_release_key_is_one_ed25519_public_key() {
        if let Some(key) = RELEASE_PUBLIC_KEY {
            assert_eq!(STANDARD.decode(key).unwrap().len(), 32);
            VerifyingKey::from_bytes(&STANDARD.decode(key).unwrap().try_into().unwrap()).unwrap();
            assert_ne!(key, TEST_PUBLIC_KEY);
        }
    }

    pub fn test_folder(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("ias-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn key_pair() -> (SigningKey, String) {
        let signing = SigningKey::from_bytes(&[7u8; 32]);
        let public = STANDARD.encode(signing.verifying_key().to_bytes());
        (signing, public)
    }

    fn sign(signing: &SigningKey, bytes: &[u8]) -> Vec<u8> {
        STANDARD.encode(signing.sign(bytes).to_bytes()).into_bytes()
    }

    pub fn sample(sequence: u64) -> String {
        format!(
            r#"{{"format": 1, "sequence": {sequence}, "published": "2026-12-15T00:00:00Z", "programs": [
  {{"id": "engine", "name": "Investment Analysis Engine", "version": "0.2.0a14", "files": [
    {{"name": "install_engine.py", "url": "https://example.test/install_engine.py", "sha256": "{0}"}},
    {{"name": "uv-only-on-windows.zip", "url": "https://example.test/w.zip", "sha256": "{0}", "platforms": ["windows-x86_64"]}}
  ]}}
]}}"#,
            "a".repeat(64)
        )
    }

    #[test]
    fn a_signed_catalogue_is_read() {
        let (signing, public) = key_pair();
        let folder = test_folder("signed");
        let bytes = sample(3).into_bytes();

        let catalogue = open(
            &bytes,
            &sign(&signing, &bytes),
            Some(&public),
            &folder.join("sequence"),
        )
        .unwrap();

        assert_eq!(catalogue.program(ENGINE).unwrap().version, "0.2.0a14");
        assert_eq!(
            catalogue
                .program(ENGINE)
                .unwrap()
                .files_for("linux-x86_64")
                .len(),
            1
        );
        assert_eq!(
            catalogue
                .program(ENGINE)
                .unwrap()
                .files_for("windows-x86_64")
                .len(),
            2
        );
        assert_eq!(fs::read_to_string(folder.join("sequence")).unwrap(), "3\n");
    }

    #[test]
    fn a_changed_byte_fails_the_signature() {
        let (signing, public) = key_pair();
        let bytes = sample(1).into_bytes();
        let signature = sign(&signing, &bytes);
        let mut changed = bytes.clone();
        changed[11] ^= 1;

        let error = verify(&changed, &signature, &public).unwrap_err();

        assert_eq!(error.reason, problem::CATALOGUE_SIGNATURE);
    }

    #[test]
    fn another_key_fails_the_signature() {
        let (signing, _) = key_pair();
        let other = STANDARD.encode(
            SigningKey::from_bytes(&[9u8; 32])
                .verifying_key()
                .to_bytes(),
        );
        let bytes = sample(1).into_bytes();

        assert_eq!(
            verify(&bytes, &sign(&signing, &bytes), &other)
                .unwrap_err()
                .reason,
            problem::CATALOGUE_SIGNATURE
        );
        assert_eq!(
            verify(&bytes, b"not base64!", &other).unwrap_err().reason,
            problem::CATALOGUE_SIGNATURE
        );
    }

    #[test]
    fn a_build_without_a_key_reads_no_catalogue() {
        let folder = test_folder("nokey");
        let bytes = sample(1).into_bytes();

        let error = open(&bytes, b"", None, &folder.join("sequence")).unwrap_err();

        assert_eq!(error.reason, problem::NO_CATALOGUE_KEY);
    }

    #[test]
    fn an_older_sequence_is_refused_and_the_same_one_is_accepted() {
        let folder = test_folder("sequence");
        let store = folder.join("sequence");

        accept_sequence(&store, 5).unwrap();
        accept_sequence(&store, 5).unwrap();
        let error = accept_sequence(&store, 4).unwrap_err();

        assert_eq!(error.reason, problem::CATALOGUE_OLDER);
        assert_eq!(fs::read_to_string(&store).unwrap(), "5\n");
    }

    #[test]
    fn unsafe_or_wrong_fields_are_refused() {
        let cases = [
            sample(1).replace("install_engine.py\"", "../install_engine.py\""),
            sample(1).replace(
                "https://example.test/install_engine.py",
                "http://example.test/x",
            ),
            sample(1).replace(&"a".repeat(64), &"A".repeat(64)),
            sample(1).replace("windows-x86_64", "beos-x86"),
            sample(1).replace("\"0.2.0a14\"", "\"newest\""),
            sample(1).replace("\"format\": 1", "\"format\": 2"),
        ];
        for case in cases {
            assert_eq!(
                parse(case.as_bytes()).unwrap_err().reason,
                problem::CATALOGUE_INVALID,
                "{case}"
            );
        }
    }

    #[test]
    fn this_computer_has_a_known_platform() {
        assert!(PLATFORMS.contains(&current_platform()));
    }

    #[test]
    fn the_test_catalogue_in_the_repository_is_signed_by_the_test_key() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../test-catalogue");
        let bytes = fs::read(folder.join("catalogue.json")).unwrap();
        let signature = fs::read(folder.join("catalogue.json.sig")).unwrap();

        verify(&bytes, &signature, TEST_PUBLIC_KEY).unwrap();
        let catalogue = parse(&bytes).unwrap();
        assert!(catalogue.program(ENGINE).is_some());
    }
}
