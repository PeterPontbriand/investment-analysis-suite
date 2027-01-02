# Suite Manager

The Investment Analysis Suite Manager (earlier the suite installer) is the one program that a person downloads. It installs, updates and removes the Investment Analysis Engine, its MCP adapter and the Desktop application, it starts and stops the Engine, and it updates itself ([plan](../docs/plans/SUI_SUITE_INSTALLER_PLAN.md)). The text below calls it the suite installer where the code does.

## How it works

1. At start, it downloads the catalogue (`catalogue.json`) and its signature (`catalogue.json.sig`) from the suite's GitHub Pages site (`https://peterpontbriand.github.io/investment-analysis-suite/`). It checks the Ed25519 signature of the exact bytes against the key built into the program. It refuses a catalogue whose `sequence` is lower than the highest one it already accepted with the same key. Each key has its own record, so a test catalogue never blocks a real one.
   It also writes `suite-installer.json` in its own folder: `{"format": 1, "version": ..., "program": ...}`, where the program is the `.exe` on Windows, the `.app` folder on macOS and the AppImage on Linux. The Desktop app reads it to open the suite installer. A development build, or a Mac build that runs from the disk image, writes no record.
2. It reads `current.json` in the Engine's runtime folder to show the installed version. This needs no script and no network.
3. For an action, it downloads every Engine file that the catalogue lists into a new temporary folder and checks each one against the catalogue's SHA-256. Then it runs the downloaded `install_engine.py` with the bundled `uv`, and shows each step that the script reports. The script checks the files again against the release's `SHA256SUMS`.
4. Each action writes its full output to a log file in the suite installer's own folder (`investment-analysis-suite/logs` in the user's local application data). The newest 10 files stay.

5. For the desktop app, it checks the Engine version first, then downloads the package for this system, checks its SHA-256, and installs it for the user: the NSIS setup in silent mode on Windows, the app unpacked into `~/Applications` on macOS, the AppImage with a menu entry on Linux. It reads what is installed from the uninstall entry (Windows), `Info.plist` (macOS) or its own record (Linux). It never ends the process of a running app: it asks the person to close it.
   It also shows whether the Engine runs, and starts, stops and restarts it and sets its start at sign-in. It does this only with the installed Engine's `ian service` commands (`status`, `start`, `stop`, `enable`, `disable`, each with `--json`), so it works without a network. A stop first uses `--when-idle`; when a refresh runs or waits, the screen asks before it stops the Engine.

6. **Remove** on the Engine removes the desktop app first, then the Engine. Databases, backups, settings and logs stay.
7. When the catalogue lists a newer suite installer, the top panel offers **Update now** or **Later**. The update replaces the program where it runs (the setup program on Windows, the `.app` folder on macOS, the AppImage file on Linux) and starts the new one.

**The old name.** `src-tauri/src/moved.rs` and `src-tauri/windows/hooks.nsh` move an installation from the old name "Investment Analysis Suite Installer", so that one entry is left. The Package workflow checks this on Windows with `scripts/acceptance/rename-check.ps1`. The application identifier, the program file name, the release file names and `suite-installer.json` keep their names.

The window has a side menu: **Apps** at the top, and **Help**, **Settings** and **About** at the bottom. The screens use the Desktop application's colors.

- **Apps** installs, updates and removes the applications, starts and stops the Engine, shows what the running Engine reports, and opens the Desktop application.
- **Help** opens the documentation, saves the Engine's diagnostic file and shows where the Suite Manager's and the Engine's log files are.
- **Update my data** shows in the Engine's panel when the saved data needs its one-time update (`ian db status --json`). It runs `ian db upgrade --json`, which makes a backup first. It never runs for a database that does not exist. On a computer that uses an Engine host, the panel names the host instead.
- **Settings** holds the appearance, and the Engine's settings: start at sign-in, the SEC identity, backups and removal of data, and connected applications. Each one is one of the Engine's own `ian` commands with `--json` (`user`, `db`, `client` and `service diagnostics`). No log holds the SEC identity. A restore or a removal of data is refused while a refresh runs or waits.

The Rust side (`src-tauri/`) does all of this. The screens (`src/`) only show the state and send the person's choices.

## Catalogue format 1

| Field | Meaning |
| :--- | :--- |
| `format` | `1` |
| `sequence` | A whole number that grows with each catalogue |
| `published` | The date and time of the catalogue |
| `programs[]` | `id` (`engine`, `desktop`, `suite`, later `assistant`), `name`, `version`, `minimum_engine` (empty for the Engine) and `files` |
| `files[]` | `name`, `url` (HTTPS), `sha256` (lowercase), and `platforms` (empty for every platform, else values such as `windows-x86_64`, `macos-aarch64`, `linux-x86_64`) |

The Desktop application (`desktop`) and the suite installer (`suite`) have one file for each platform: the Windows setup program, a `.app.tar.gz` for macOS, and the AppImage for Linux. The MCP adapter is not a program of its own. Its wheel and `requirements-mcp.txt` are files of the Engine release.

## Build and check

From this folder, with Node 26, pnpm and the Rust toolchain that `rust-toolchain.toml` names:

```text
pnpm install
pnpm uv:fetch
pnpm gate
```

`pnpm tauri dev` starts the program. A development build reads no catalogue until it is built with the `test-catalogue` feature, as below.

The real install check installs Engine `0.2.0a15` from the test catalogue into temporary folders, adds and removes the adapter, checks the adapter's setup and status and the data-use change, adds and removes the adapter in a temporary Claude Desktop settings file (Windows and macOS), updates and removes the Engine. It needs the internet:

```text
cd src-tauri
cargo test -- --ignored a_real --nocapture
```

## Check builds and the test catalogue

A build with the `test-catalogue` feature is a check build. It trusts only the key of the [test catalogue](test-catalogue/README.md), whose private key is public. It reads the catalogue at `IAS_CATALOGUE_URL` when that variable is set (an HTTPS address or a local file). It also accepts `file://` addresses for package files, else the address it was built with in `IAS_TEST_CATALOGUE_URL`. It also accepts `IAS_UV` in place of the bundled `uv`. The Package workflow makes check builds for Windows and Linux on each push to a branch that changes this folder. A manual run with `full` also makes the two macOS builds.

A build without the feature is a release build. It trusts the key in `catalogue-release-key.txt` (read by `src-tauri/build.rs`), and only the catalogue on the GitHub Pages site. Without that file it trusts no key and reads no catalogue. [`RELEASING.md`](../docs/RELEASING.md) describes the release and the catalogue changes.

## Catalogue tools

- `pnpm catalogue:build --engine <version> --sequence <n> --out <file> [--app "<id>|<version>|<minimum engine>|<platform>|<file>[|<https address>]"]...`: makes a catalogue for an Engine release. It checks every file against the release's `SHA256SUMS`. Each `--app` lists one package of the `desktop` or `suite` app from a local file, by its HTTPS address when one is given, else by a `file://` address that only a check build reads. With an empty file and an HTTPS address, it downloads the published file to take its checksum.
- `pnpm catalogue:sign <catalogue.json> <private key file> [--check-catalogue]`: writes `<catalogue.json>.sig`. Only with `--check-catalogue` does it accept `file://` addresses.
- `pnpm catalogue:keygen <private key file>`: makes a new key pair and prints the public key. With `--json` instead of a file, it prints both keys on one line and writes no file.
- `pnpm catalogue:check <catalogue.json or https address> [--newer-than <older catalogue.json>] [--key <public key file>]`: downloads every listed file and compares its checksum. With `--newer-than`, the sequence must be higher; with `--key`, it also checks `<catalogue>.sig`.
- `tools/catalogue/New-ReleaseKey.ps1`: makes the real key once, on the project owner's PC. It stores the private key in the password manager and as the secret of the `catalogue` environment, and commits the public key as `catalogue-release-key.txt`.
