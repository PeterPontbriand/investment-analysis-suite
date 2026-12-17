//! Builds the suite installer. A release build trusts the catalogue key in `../catalogue-release-key.txt`, when that
//! file exists; the build hands it to the code as `IAS_RELEASE_PUBLIC_KEY`.

use std::fs;
use std::path::Path;

fn main() {
    let key_file = Path::new("../catalogue-release-key.txt");
    println!("cargo:rerun-if-changed={}", key_file.display());
    if let Ok(text) = fs::read_to_string(key_file) {
        let key = text.trim();
        assert!(
            key.len() == 44 && key.ends_with('='),
            "catalogue-release-key.txt does not hold one base64 Ed25519 public key"
        );
        println!("cargo:rustc-env=IAS_RELEASE_PUBLIC_KEY={key}");
    }
    tauri_build::build()
}
