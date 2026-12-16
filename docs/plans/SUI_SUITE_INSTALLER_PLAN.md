# Suite installer (SUI) plan

## At a glance

- **What this is:** the suite installer, the one program that a person downloads. It installs or updates the Engine first, then installs, updates or removes the applications that the person chooses: the Desktop application, the MCP adapter, and later the Assistant. It stays installed, so that it also updates them.
- **What it is not:** an updater inside any application, an installer for an older Engine, or a tool that creates, upgrades or erases a database. It does not register as an Engine client.
- **Rules it follows:** the [suite installer record](../DIRECTION.md#the-suite-installer-2026-12-13-project-owner), the [shared rules](../shared-rules/SHARED_RULES.md), and the approved decisions EI1 to EI18 in the Engine's [v0.2 plan](https://github.com/PeterPontbriand/investment-analysis-engine/blob/main/docs/project/milestones/v0.2/IMPLEMENTATION_PLAN.md#appendix-d-suite-installer-decisions).

## Sequence and status

| Order | Work | Status | Completed |
| :--- | :--- | :--- | :--- |
| SUI.1 | [Engine and adapter install](#sui1-engine-and-adapter-install) | Complete | 2026-12-16 |
| SUI.2 | [Applications and self-update](#sui2-applications-and-self-update) | Next | |
| SUI.3 | [Release, signing and clean-machine checks](#sui3-release-signing-and-clean-machine-checks) | Planned | |
| SUI.4 | [MCP adapter setup without a terminal](#sui4-mcp-adapter-setup-without-a-terminal) | Planned | |
| SUI.5 | [Custom folders for advanced users](#sui5-custom-folders-for-advanced-users) | Planned | |

## SUI.1 Engine and adapter install

- **Problem:** a person must install the Engine before any application can use it, and today only the Desktop application can install it.
- **Decision:** a small Tauri application, with one code base for Windows, macOS and Linux (EI3). It reads a signed catalogue (EI5), bundles `uv`, and runs the Engine's `install_engine.py` to install, update or remove the Engine and the MCP adapter (EI6 to EI9, EI12). The Desktop application's existing engine install code moves here (EI3).
- **Scope:** the repository's code setup (Tauri project, CI, quality checks, code rules in `AGENTS.md`), the catalogue format and its Ed25519 signature, the Engine and adapter install, update and removal, and their screens. A decision list (screens, texts, catalogue fields) comes first. The unit's first commit holds this plan's records.
- **Branch:** `claude/project-thread-w6js9c`.
- **Detail:** the approved decisions SI1 to SI16 are in [Appendix A](#appendix-a-sui1-decisions). The code and its rules are in [`installer/`](../../installer/README.md). It uses Engine pre-release `0.2.0a14`, the first release with `install_engine.py`.

## SUI.2 Applications and self-update

- **Problem:** after the Engine, a person chooses the applications they want, and later updates or removes them from the same place.
- **Decision:** the suite installer downloads each chosen application's package from the catalogue and installs it for the user: the NSIS setup program in silent mode on Windows, the application copied into the user's Applications folder on macOS, and the AppImage with a menu entry on Linux (EI10). It updates itself first when a newer suite installer exists (EI2).
- **Scope:** install, update and removal of the Desktop application; the list of installed and newest versions; self-update. The Desktop application's own unit GUI.7e ("Use an installed engine") follows once this unit can install it.
- **Branch:** to be set.
- **Detail:** ⚠ no slice plan yet.

## SUI.3 Release, signing and clean-machine checks

- **Problem:** a person needs one download page, and Windows warns about an unsigned program.
- **Decision:** this repository's releases become the download page. Each release holds the suite installer for each platform and `catalogue.json`. SignPath Foundation signs the Windows suite installer (EI14). macOS stays unsigned.
- **Scope:** the release workflow; the catalogue signing secret; a checklist for releasing a new catalogue when the Engine or an application releases; Windows signing; clean-machine checks on Windows, macOS and Linux.
- **Branch:** to be set.
- **Detail:** ⚠ no slice plan yet.

## SUI.4 MCP adapter setup without a terminal

- **Problem:** after the suite installer adds the MCP adapter, the person must run `ian-mcp setup` in a terminal and copy its lines into the AI application's configuration (EI9, MA6). The suite installer is for people who do not use a terminal.
- **Decision:** the project owner asked on 2026-12-15 for the adapter setup to be part of the suite installer's screens. A decision list settles how: for example, the suite installer runs the setup itself, shows the lines for the AI application with a **Copy** button, and later writes them into known AI applications. It amends EI9 for the step after the install.
- **Scope:** the adapter setup screen and its texts. A machine-readable setup result from the adapter (for example `ian-mcp setup --json`) is an Engine change, if the adapter does not offer one; the decision list names it.
- **Branch:** to be set.
- **Detail:** ⚠ no slice plan yet.

## SUI.5 Custom folders for advanced users

- **Problem:** the suite installer always uses the default folders. The Engine's program files go to the runtime folder, and its databases, settings and logs go to their own default folders. A person can change them only by setting environment variables such as `IAN_RUNTIME_DIR` and `IAN_DATA_DIR` before the install.
- **Decision:** the project owner asked on 2026-12-15 that advanced users can choose every folder in the suite installer. It is not a priority. A decision list settles how: for example, a folder choice hidden behind an **Advanced** link on the install screen, and how a change of folder is handled after the install.
- **Scope:** the folder choices on the suite installer's screens. The Engine finds its runtime folder only through `IAN_RUNTIME_DIR`, so a chosen folder must be stored where the Engine's own commands (for example `ian service uninstall`) find it. That is an Engine change; the decision list names it. The same applies to the data, settings and log folders.
- **Branch:** to be set.
- **Detail:** ⚠ no slice plan yet.

## Scope limits

- No automatic update checks before 1.0.0.
- No database creation, upgrade or erase, and no Engine client registration.
- No paid service or certificate. macOS stays unsigned.
- The Engine's install procedure stays in the Engine repository. The suite installer runs it and never copies it.

## Acceptance criteria

- One download installs the Engine and the chosen applications on clean Windows, macOS and Linux machines.
- Opening the suite installer again updates each program to the catalogue's version and removes a program on request. Removing the Engine keeps every database, backup, setting and log.
- The Windows suite installer is signed. Every download is checked against the signed catalogue.
- The suite installer's `1.0.0` releases together with the Desktop application's `1.0.0`, after the Engine's `1.0.0`.

## Background

Until 2026-12-13 the Desktop application installed and updated the Engine itself. When the MCP adapter needed the Engine too, the project owner ruled that the Desktop application has nothing to do with the adapter, and asked for one download that installs the Engine first and then the applications a person chooses. The decisions EI1 to EI18 are recorded word for word in the Engine's [v0.2 plan, Appendix D](https://github.com/PeterPontbriand/investment-analysis-engine/blob/main/docs/project/milestones/v0.2/IMPLEMENTATION_PLAN.md#appendix-d-suite-installer-decisions).

## Appendix A: SUI.1 decisions

The project owner approved SI1 to SI16 on 2026-12-15, each as recommended. The list is recorded word for word. It settles what EI1 to EI18 leave open for SUI.1 and changes none of them.

### A. What SUI.1 builds

#### SI1. What a person can do after SUI.1

- **Recommended:** open the suite installer, see the engine row (installed version, newest version), and **Install**, **Update** or **Remove** the engine. Two check boxes: **MCP adapter** (off by default) and **Start the engine at login** (on by default, first install only).
- The desktop row comes in SUI.2. SUI.1 shows no desktop row at all, not a "coming soon" row.

#### SI2. Who does the work: Rust, not the screen

- **Recommended:** the Rust side downloads, checks and runs everything. The screen (web view) only shows state and sends button presses. The web view gets no network or file permission.

#### SI3. How the engine is installed

- **Recommended:** the suite installer downloads every engine file that the catalogue lists into a new temporary folder. It checks each file against the catalogue's SHA-256. Then it runs the downloaded `install_engine.py` with its bundled `uv`:
  `uv run --python 3.12 --no-project install_engine.py --json --uv <uv> install --release-dir <folder> [--adapter] [--no-login-start]`
- It sets the same `uv` folders as the engine's `install.sh` (cache and Python inside the runtime folder).
- The script then checks `SHA256SUMS` itself. So each file is checked twice: against the signed catalogue, and against the release.
- It deletes the temporary folder at the end, also after a failure.

#### SI4. Updating while a refresh runs (EI8)

- **Recommended:** when the script ends with exit code 3, the screen says "The engine is refreshing data. It can update when the refresh ends." with **Wait** and **Later**.
- **Wait** runs the update again with `--wait` and shows "Waiting for the refresh to end". A **Cancel** button stops the wait. Nothing has switched at that point; the next update deletes the unused folder.

#### SI5. Removing the engine (EI12)

- **Recommended:** **Remove** opens a confirmation: "Remove the engine program? Your databases, backups, settings and logs stay in <folder>." It runs `install_engine.py remove`.
- When a refresh runs, it offers **Stop the refresh and remove** (`--force`) or **Later**.
- SUI.1 cannot see a desktop that the person installed alone. The rule "no engine removal while another suite program is installed" starts in SUI.2, when the suite installer installs the desktop.

#### SI6. Reading what is installed

- **Recommended:** at start, Rust reads `current.json` in the runtime folder for the installed version and whether the adapter folder exists. It runs no script and needs no network for this.
- When the installed engine is newer than the catalogue (a test build), the row shows both versions and no **Update** button.

#### SI7. The screens and texts

- **Recommended:** four screens, the same on all three systems:
  1. **Programs:** the engine row and its check boxes.
  2. **Working:** one line for each step the script reports, in plain words (for example "Building the engine", "Starting the engine service").
  3. **Done:** what changed. With the adapter: "Run `ian-mcp setup` to connect an AI application." When `PATH` changed: "Open a new terminal window to use `ian`."
  4. **Problem:** the one-line error, **Try again**, and **Show details** (the full log).
- English only. All texts sit in one file, so that a second language needs no code change.

#### SI8. A log of each action

- **Recommended:** each action writes its full script output to a log file in the suite installer's own log folder (for example `%LOCALAPPDATA%\investment-analysis-suite\logs` on Windows). It keeps the newest 10 files. **Show details** opens the current one.

### B. The catalogue

#### SI9. Catalogue fields

- **Recommended:** `catalogue.json`, format version 1:
  - `format` (1), `sequence` (a whole number that grows with each catalogue), `published` (date and time);
  - `programs`: a list. Each has `id` (`engine`, later `desktop`, `assistant`), `name`, `version`, `minimum_engine` (empty for the engine) and `files`;
  - each file: `name`, `url`, `sha256`, and `platforms` (empty means every platform; else values such as `windows-x86_64`, `macos-aarch64`, `linux-x86_64`).
- The adapter is not its own program. Its wheel and `requirements-mcp.txt` are engine files, because the engine release ships them with the same version.
- The format holds the desktop's packages already, so SUI.2 needs no format change.

#### SI10. The signature

- **Recommended:** a separate file `catalogue.json.sig`: the Ed25519 signature of the exact bytes of `catalogue.json`, in base64. No re-formatting of the JSON before the check, so nothing can differ between signer and checker.
- The suite installer refuses a catalogue whose signature fails, and a catalogue whose `sequence` is lower than the highest one it already accepted. This stops someone from sending an old, signed catalogue with an older engine.

#### SI11. The signing key

- **Recommended:** SUI.1 uses a test key pair that only the tests use; its private key is in the repository and is marked "test only". The real key comes in SUI.3, with the release workflow: the project owner runs one command on a PC that makes the key pair, stores the private key as a repository secret and in a password manager, and the public key goes into the code.
- Until SUI.3 no real catalogue exists, so the test key protects nothing real.
- Tools in SUI.1: `tools/catalogue/build` (makes a catalogue from a given engine release, taking each checksum from its `SHA256SUMS`) and `tools/catalogue/sign`.

#### SI12. Where the catalogue is fetched

- **Recommended:** `https://github.com/PeterPontbriand/investment-analysis-suite/releases/latest/download/catalogue.json` and the same for `.sig`. This address needs no GitHub API and has no request limit.
- Consequence for SUI.3: suite installer releases are not marked "pre-release" on GitHub, even before 1.0.0, because "latest" skips pre-releases.
- For tests and development, a setting `IAS_CATALOGUE_URL` points to another address or a local file. Release builds ignore it.

### C. The repository

#### SI13. Tools and libraries (Owner's call: new dependencies)

- **Recommended:** the same stack and versions as the desktop: Tauri 2, Rust 1.99.1, Node 26 with pnpm, Vue 3 with Vite and TypeScript, vue-i18n. No router (four screens).
- New Rust libraries beyond the desktop's: `ed25519-dalek` (signature check), `serde` and `serde_json` (read the catalogue), `base64`. The desktop already uses `ureq` and `sha2`.
- Checks: ESLint, Prettier, `vue-tsc`, Vitest, `cargo fmt`, `cargo clippy`, `cargo test`, and the existing link check.

#### SI14. The bundled uv

- **Recommended:** bundled like the desktop's (a pinned file with a SHA-256 for each platform, fetched at build time). Version 0.11.32, the one that the engine's `install.sh` and `install.ps1` pin and that the engine's release check tests. The desktop's 0.13.10 is not tested with the script.

#### SI15. CI

- **Recommended:** every pull request runs the full checks on Ubuntu, Windows and macOS. The repository is public, so GitHub runners cost nothing, and this code differs on each system.
- One job per system installs the real engine `0.2.0a14` from a test-signed catalogue into a temporary runtime folder, checks it, adds and removes the adapter, and removes the engine.
- A docs-only change runs only the link check.
- A **Package** workflow builds the unsigned setup programs (Windows NSIS, macOS disk image, Linux AppImage) as workflow artifacts for a check on a PC. Releases come in SUI.3.

#### SI16. Name, identity and icon

- **Recommended:** product name "Investment Analysis Suite", identifier `io.github.peterpontbriand.investment-analysis-suite`, version `0.1.0`. Windows: per-user NSIS setup, no administrator, which opens the suite installer at the end.
- Icon: the desktop's icon for now. A suite icon gets its own issue.
- The desktop keeps its own engine install code until GUI.7e. SUI.1 copies only the `uv` fetch tool and the checked download; it does not copy the desktop's engine install, which the engine's script replaces.
