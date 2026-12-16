# Suite installer

The suite installer is the one program that a person downloads. It installs, updates and removes the Investment Analysis Engine and its MCP adapter. Later units add the Desktop application and self-update ([plan](../docs/plans/SUI_SUITE_INSTALLER_PLAN.md)).

## How it works

1. At start, it downloads the catalogue (`catalogue.json`) and its signature (`catalogue.json.sig`) from the latest suite release. It checks the Ed25519 signature of the exact bytes against the key built into the program. It refuses a catalogue whose `sequence` is lower than the highest one it already accepted.
2. It reads `current.json` in the Engine's runtime folder to show the installed version. This needs no script and no network.
3. For an action, it downloads every Engine file that the catalogue lists into a new temporary folder and checks each one against the catalogue's SHA-256. Then it runs the downloaded `install_engine.py` with the bundled `uv`, and shows each step that the script reports. The script checks the files again against the release's `SHA256SUMS`.
4. Each action writes its full output to a log file in the suite installer's own folder (`investment-analysis-suite/logs` in the user's local application data). The newest 10 files stay.

The Rust side (`src-tauri/`) does all of this. The screens (`src/`) only show the state and send the person's choices.

## Catalogue format 1

| Field | Meaning |
| :--- | :--- |
| `format` | `1` |
| `sequence` | A whole number that grows with each catalogue |
| `published` | The date and time of the catalogue |
| `programs[]` | `id` (`engine`, later `desktop` and `assistant`), `name`, `version`, `minimum_engine` (empty for the Engine) and `files` |
| `files[]` | `name`, `url` (HTTPS), `sha256` (lowercase), and `platforms` (empty for every platform, else values such as `windows-x86_64`, `macos-aarch64`, `linux-x86_64`) |

The MCP adapter is not a program of its own. Its wheel and `requirements-mcp.txt` are files of the Engine release.

## Build and check

From this folder, with Node 26, pnpm and the Rust toolchain that `rust-toolchain.toml` names:

```text
pnpm install
pnpm uv:fetch
pnpm gate
```

`pnpm tauri dev` starts the program. A development build reads no catalogue until it is built with the `test-catalogue` feature, as below.

The real install check installs Engine `0.2.0a14` from the test catalogue into temporary folders, adds and removes the adapter, updates and removes the Engine. It needs the internet:

```text
cd src-tauri
cargo test -- --ignored a_real --nocapture
```

## Check builds and the test catalogue

A build with the `test-catalogue` feature is a check build. It trusts only the key of the [test catalogue](test-catalogue/README.md), whose private key is public. It reads the catalogue at `IAS_CATALOGUE_URL` when that variable is set (an HTTPS address or a local file), else the address it was built with in `IAS_TEST_CATALOGUE_URL`. It also accepts `IAS_UV` in place of the bundled `uv`. The Package workflow makes check builds for Windows, macOS and Linux on each push to a branch that changes this folder.

A build without the feature trusts no key yet, so it reads no catalogue. The real key comes with the release workflow (SUI.3).

## Catalogue tools

- `pnpm catalogue:build --engine <version> --sequence <n> --out <file>`: makes a catalogue for an Engine release. It checks every file against the release's `SHA256SUMS`.
- `pnpm catalogue:sign <catalogue.json> <private key file>`: writes `<catalogue.json>.sig`.
- `pnpm catalogue:keygen <private key file>`: makes a new key pair and prints the public key.
