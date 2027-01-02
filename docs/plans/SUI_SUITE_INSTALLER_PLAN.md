# Suite installer (SUI) plan

## At a glance

- **What this is:** the suite installer, the one program that a person downloads. It installs or updates the Engine first, then installs, updates or removes the applications that the person chooses: the Desktop application, the MCP adapter, and later the Assistant. It stays installed, so that it also updates them.
- **What it is not:** an updater inside any application, an installer for an older Engine, or a tool that creates or erases a database. It updates an existing database only when the person asks ([SUI.11](#sui11-update-of-the-saved-data)). It does not register as an Engine client.
- **Rules it follows:** the [suite installer record](../DIRECTION.md#the-suite-installer-2026-12-13-project-owner), the [shared rules](../shared-rules/SHARED_RULES.md), and the approved decisions EI1 to EI18 in the Engine's [v0.2 plan](https://github.com/PeterPontbriand/investment-analysis-engine/blob/main/docs/project/milestones/v0.2/IMPLEMENTATION_PLAN.md#appendix-d-suite-installer-decisions).

## Sequence and status

| Order | Work | Status | Completed |
| :--- | :--- | :--- | :--- |
| SUI.1 | [Engine and adapter install](#sui1-engine-and-adapter-install) | Complete | 2026-12-16 |
| SUI.2 | [Applications and self-update](#sui2-applications-and-self-update) | Complete | 2026-12-17 |
| SUI.4 | [MCP adapter setup without a terminal](#sui4-mcp-adapter-setup-without-a-terminal) | Complete | 2026-12-19 |
| SUI.7 | [Suite Manager name and Engine controls](#sui7-suite-manager-name-and-engine-controls) | Complete | 2026-12-30 |
| SUI.9 | [Suite Manager side menu and About screen](#sui9-suite-manager-side-menu-and-about-screen) | Complete | 2026-12-31 |
| SUI.10 | [Help, Settings and Open](#sui10-help-settings-and-open) | In progress | |
| SUI.3 | [Release, signing and clean-machine checks](#sui3-release-signing-and-clean-machine-checks) | In progress | |
| SUI.6 | [Documentation website and installer links](#sui6-documentation-website-and-installer-links) | In progress | |
| SUI.11 | [Update of the saved data](#sui11-update-of-the-saved-data) | In progress | |
| SUI.5 | [Custom folders for advanced users](#sui5-custom-folders-for-advanced-users) | Planned | |
| SUI.8 | [Suite link controls](#sui8-suite-link-controls) | Planned | |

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
- **Branch:** `claude/project-thread-402wqv`.
- **Detail:** the approved decisions SU1 to SU15 are in [Appendix B](#appendix-b-sui2-decisions). The code is in [`installer/`](../../installer/README.md).

## SUI.3 Release, signing and clean-machine checks

- **Problem:** a person needs one download page, and Windows warns about an unsigned program.
- **Decision:** this repository's releases become the download page. Each release holds the suite installer for each platform and `catalogue.json`. SignPath Foundation signs the Windows suite installer (EI14). macOS stays unsigned.
- **Scope:** the release workflow; the catalogue signing secret; a checklist for releasing a new catalogue when the Engine or an application releases; Windows signing; clean-machine checks on Windows, macOS and Linux.
- **Branch:** `feat/sui-3-release`.
- **Detail:** the decisions SR1 to SR14 are in [Appendix C](#appendix-c-sui3-decisions). The release procedure is in [`RELEASING.md`](../RELEASING.md).

## SUI.4 MCP adapter setup without a terminal

- **Problem:** after the suite installer added the MCP adapter, the person had to run `ian-mcp setup` in a terminal and copy its lines into the AI application's configuration (EI9, MA6). The suite installer is for people who do not use a terminal.
- **Decision:** the suite installer runs the setup itself after every install or update that includes the adapter. Its panel then shows the adapter's state and one button for each AI app that it can connect: **Add to Claude Desktop** and **Add to LM Studio**. A row "Other AI apps" shows the lines to copy. A person changes the data-use mode with a click and a confirmation (AS9 amends MA17). The Engine's `ian-mcp setup`, `status` and `data-use` commands gained `--json` in Engine pre-release `0.2.0a15` (INS.3).
- **Scope:** the adapter's part of the Engine panel, its texts, the change of Claude Desktop's settings file, the link for LM Studio, and the data-use change. Ollama gets no button, because it is not an MCP host. The suite installer still does not register as an Engine client and does not change the adapter's permissions (AS3).
- **Branch:** `feat/sui-4-adapter-setup`.
- **Detail:** the approved decisions AS1 to AS14 are in [Appendix D](#appendix-d-sui4-decisions). The code and its rules are in [`installer/`](../../installer/README.md).

## SUI.5 Custom folders for advanced users

- **Problem:** the suite installer always uses the default folders. The Engine's program files go to the runtime folder, and its databases, settings and logs go to their own default folders. A person can change them only by setting environment variables such as `IAN_RUNTIME_DIR` and `IAN_DATA_DIR` before the install.
- **Decision:** the project owner asked on 2026-12-15 that advanced users can choose every folder in the suite installer. It is not a priority. A decision list settles how: for example, a folder choice hidden behind an **Advanced** link on the install screen, and how a change of folder is handled after the install.
- **Scope:** the folder choices on the suite installer's screens. The Engine finds its runtime folder only through `IAN_RUNTIME_DIR`, so a chosen folder must be stored where the Engine's own commands (for example `ian service uninstall`) find it. That is an Engine change; the decision list names it. The same applies to the data, settings and log folders.
- **Branch:** to be set.
- **Detail:** ⚠ no slice plan yet.

## SUI.6 Documentation website and installer links

- **Problem:** the user documentation is in the Engine repository, and a person who has installed the suite can read it only by browsing that repository. The download page has no documentation.
- **Decision:** the project owner approved the Engine's decisions DA1 to DA14 on 2026-12-21 ([Engine plan, Appendix O](https://github.com/PeterPontbriand/investment-analysis-engine/blob/main/docs/project/milestones/v0.2/IMPLEMENTATION_PLAN.md#appendix-o-user-documentation-access-decisions)). This unit carries DA8, DA11 and DA14. The site is on the GitHub Pages site of this repository, under `/docs/`, and it costs nothing.
- **Scope:** the Pages deploy that publishes the pages the Engine's release workflow builds, the link check over those pages, and the links from the suite installer's finish screen and from each program's entry to the website. The page builder, with its Markdown library, is in the Engine repository (DOC.1c, merged as Engine pull request 465).
- **Branch:** `feat/sui-6-docs-website`.
- **Detail:** the build choices are in [Appendix D](#appendix-d-sui6-build-choices). ⚠ no slice plan yet.

## SUI.7 Suite Manager name and Engine controls

- **Problem:** a person cannot see whether the Engine runs, and cannot stop or restart it from one place. Each application offers different controls. The name "installer" does not fit a program that also controls the Engine.
- **Decision:** the program is renamed to "Investment Analysis Suite Manager". Its Engine panel gets the status, Start, Stop, Restart and start at sign-in (ES1, ES2, ES8 to ES10).
- **Scope:** the rename, then the controls. The window title, application name, shortcuts, interface text and download page change. The repository, the internal application identifier and the release file addresses stay. An update leaves one entry on the computer. The other applications record their own parts (ES3 to ES7) in their own plans. The Desktop application removes its own controls (ES7) only after this unit is released.
- **Branch:** `feat/sui-7-suite-manager`.
- **Detail:** the approved decisions ES1 to ES11 are in [Appendix E](#appendix-e-engine-and-link-control-decisions). The build choices are in [Appendix F](#appendix-f-sui7-build-choices). The code and its rules are in [`installer/`](../../installer/README.md).

## SUI.8 Suite link controls

- **Problem:** a person needs one place to add a computer and to see whether the link runs.
- **Decision:** a "Connected computers" panel beside the Engine's panel (ES11).
- **Scope:** the link's install, status, Start, Stop, start at sign-in, "Add a computer" and the list of paired computers. It waits for the Suite link's login start and its status, start and stop commands, which belong to [that repository](https://github.com/PeterPontbriand/investment-analysis-link/blob/main/docs/PLAN.md).
- **Branch:** to be set.
- **Detail:** ⚠ no slice plan yet.

## SUI.9 Suite Manager side menu and About screen

- **Problem:** a person cannot see which version of the Suite Manager is installed. Its screen also does not look like the other applications' screens.
- **Decision:** the Suite Manager gets the suite's side menu, with an Apps screen and an About screen. It uses the Desktop application's colors.
- **Scope:** the layout, the colors and the About screen (the Suite Manager's version and license, and the installed Engine and Desktop versions). No action changes.
- **Branch:** `feat/suite-manager-about-screen`.
- **Detail:** the screen conventions are in the [shared rules](../shared-rules/SHARED_RULES.md#screen-conventions). ⚠ no slice plan yet.

## SUI.10 Help, Settings and Open

- **Problem:** the applications' screens differ from each other, and the Engine's settings sit in the Desktop application, although they belong to the Engine that every application uses.
- **Decision:** the project owner approved the UI sweep on 2026-12-31 ([Appendix G](#appendix-g-sui10-ui-sweep-decisions)).
- **Scope:** the title above the menu, the Help and Settings screens, the About screen's icon, an Open button for the Desktop application, the appearance setting, and the Engine settings that leave the Desktop application. Each one uses the Engine's own `ian` commands. The Suite Manager still does not register as an Engine client.
- **Branch:** `feat/sui-10-settings-help-and-open`.
- **Detail:** [Appendix G](#appendix-g-sui10-ui-sweep-decisions). The code and its rules are in [`installer/`](../../installer/README.md).

## SUI.11 Update of the saved data

- **Problem:** after an Engine update that changes the database, only the Desktop application could update it. A person without the Desktop application saw the Engine refuse every request.
- **Decision:** the Suite Manager offers **Update my data** ([record](../DIRECTION.md#the-suite-manager-updates-the-saved-data-2027-01-02-project-owner)).
- **Scope:** the offer in the Engine's panel, and the note on a computer that uses an Engine host. It reads the state with `ian db status --json` and updates with `ian db upgrade --json`. It updates only a database that needs it, so it never creates one. It refuses while a refresh runs or waits.
- **Branch:** `claude/project-thread-tmas2u`.
- **Detail:** [`installer/`](../../installer/README.md).

## Scope limits

- No automatic update checks before 1.0.0.
- No database creation, and no Engine client registration. The one upgrade is the update of the saved data that the person chooses ([SUI.11](#sui11-update-of-the-saved-data)). Since 2026-12-31, the Settings screen restores and deletes backups and removes all data, each after a question ([Appendix G](#appendix-g-sui10-ui-sweep-decisions)). This replaces the earlier limit "no database erase".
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

- **Recommended:** bundled like the desktop's (a pinned file with a SHA-256 for each platform, fetched at build time). Version 0.12.9, the one that the engine's `install.sh` and `install.ps1` pin and that the engine's release check tests. Versions before 0.12.4 make a `pythonw.exe` that opens a console window, so the engine's service would show one at each login. The desktop's 0.13.10 is not tested with the script.

#### SI15. CI

- **Recommended:** every pull request runs the full checks on Ubuntu, Windows and macOS. The repository is public, so GitHub runners cost nothing, and this code differs on each system.
- One job per system installs the real engine `0.2.0a14` from a test-signed catalogue into a temporary runtime folder, checks it, adds and removes the adapter, and removes the engine.
- A docs-only change runs only the link check.
- A **Package** workflow builds the unsigned setup programs (Windows NSIS, macOS disk image, Linux AppImage) as workflow artifacts for a check on a PC. Releases come in SUI.3.

#### SI16. Name, identity and icon

- **Recommended:** product name "Investment Analysis Suite", identifier `io.github.peterpontbriand.investment-analysis-suite`, version `0.1.0`. Windows: per-user NSIS setup, no administrator, which opens the suite installer at the end.
- Icon: the desktop's icon for now. A suite icon gets its own issue.
- The desktop keeps its own engine install code until GUI.7e. SUI.1 copies only the `uv` fetch tool and the checked download; it does not copy the desktop's engine install, which the engine's script replaces.

## Appendix B: SUI.2 decisions

The project owner approved SU1 to SU15 on 2026-12-16, each as recommended, after changing SU7 (the Engine's **Remove** removes the desktop app too). The list is recorded word for word. The approved rules EI1 to EI18 and SI1 to SI16 stay as they are. This list settles only what they leave open for SUI.2. Facts checked on 2026-12-16 against suite `main` (e5ce810), desktop `main` and engine release `v0.2.0a14`.

**Facts that shape this list.**
- The desktop has no GitHub release yet. Its Package workflow builds an NSIS setup program, a macOS app and an AppImage as workflow artifacts. A person cannot download a workflow artifact without signing in, so the real catalogue entry for the desktop comes in SUI.3.
- The desktop's Windows setup is per user (`currentUser`). Its uninstall hook stops the engine service, but only when the uninstall is not an update.
- SUI.1 has no desktop row. The catalogue format already holds a desktop entry (SI9).

### A. What SUI.2 builds

#### SU1. What a person can do after SUI.2

- **Recommended:** the screen shows three rows: the suite installer itself (only when a newer one exists), the engine, and the desktop app. The desktop row offers **Install**, **Update** and **Remove**. The suite installer row offers **Update**.
- The text says "apps", never "programs". Buttons stay visible and show as disabled when they cannot work. Each action shows its steps, result and problems inside the row's collapsible panel. There is no Back button.
- The assistant has no row. It comes with its own unit.

#### SU2. When the desktop can be installed

- **Recommended:** the desktop's **Install** and **Update** buttons are disabled until the engine is installed and its version is at least the catalogue's `minimum_engine` for the desktop. The row says why: "Install or update the engine first."
- The suite installer never installs the engine as a side effect of the desktop. The person presses the engine's own button.

#### SU3. Reading what is installed

- **Recommended:** Rust reads the installed desktop from the system, with no script and no network:
  - Windows: the per-user uninstall entry in the registry (`DisplayVersion`, `UninstallString`). The entry is also how the suite installer sees a desktop that the person installed alone.
  - macOS: `Info.plist` of `~/Applications/Investment Analysis Desktop.app`.
  - Linux: a small record file in the suite installer's own folder, written by the suite installer, plus a check that the AppImage file still exists.
- The desktop is "installed by hand" when it exists but the record is missing. The row shows its version and offers **Update**.

#### SU4. Installing on each system (EI10)

- **Recommended:** the suite installer downloads the desktop's file for the system into a new temporary folder and checks its SHA-256 against the signed catalogue. Then:
  - **Windows:** it runs the NSIS setup silently (`/S`), per user, and reads the result code. The setup closes nothing by itself.
  - **macOS:** the catalogue file is a `.app.tar.gz`. The suite installer unpacks it with the system `tar` and puts the app in `~/Applications` (it makes the folder when missing). A file that the suite installer downloads has no quarantine mark, so no second "Open Anyway" appears.
  - **Linux:** the AppImage goes to `~/.local/share/investment-analysis-suite/apps/`, made executable, with a menu entry (`.desktop` file and icon) in `~/.local/share/applications`.
- It deletes the temporary folder at the end, also after a failure.

#### SU5. Updating the desktop

- **Recommended:** the same steps as an install, over the old version. It never installs an older version than the installed one (the rule that EI8 sets for the engine).
- When the desktop runs, the row says "Close the desktop app, then try again." with **Try again**. The suite installer never ends the desktop's process.
- Windows runs the setup, which replaces the old version. macOS moves the old app aside, puts the new one in place, and deletes the old one after the new one passes a check of its `Info.plist` version. Linux does the same with the AppImage file. A failed step puts the old version back.

#### SU6. Removing the desktop

- **Recommended:** **Remove** opens a confirmation: "Remove the desktop app? Your databases, settings and logs stay." It runs the Windows uninstall silently (`UninstallString /S`), deletes the macOS app, or deletes the Linux AppImage with its menu entry and record.
- The uninstall keeps every database, backup, setting and log. The desktop's Windows uninstall hook also stops the engine service. The row says so: "The engine service stops. Start it again with the engine's button or the next time you open an app." (The exact text is set in the build and checked in the check list.)
- The desktop's own data stays on all three systems.

#### SU7. Removing the engine removes the whole suite (EI12, SI5; amended on 2026-12-16 at the project owner's request)

- **Recommended:** **Remove** on the engine row stays enabled. When the desktop is installed (whoever installed it), the confirmation says: "Remove the engine and the desktop app? Removing the engine also removes every app that needs it. Your databases, backups, settings and logs stay in <folder>." The buttons are **Remove everything** and **Cancel**.
- After the person accepts, the suite installer removes the desktop first (SU6), then the engine (SI5). The panel shows each step. When the desktop runs, the row says "Close the desktop app, then try again." and nothing is removed. When the desktop removal fails, the engine stays.
- When a refresh runs, the existing choice applies: **Stop the refresh and remove everything** or **Later**.
- When no other app is installed, the confirmation is the one from SI5.
- The suite installer itself stays installed. Windows Settings > Apps, or deleting it on macOS and Linux, removes it (EI12).
- This replaces the earlier recommendation, which disabled engine **Remove** while the desktop was installed. A separate "Remove whole suite" button is not needed, since engine **Remove** does the same thing.

#### SU8. Self-update (EI2)

- **Recommended:** the catalogue lists the suite installer as a program with id `suite` (no format change). At start, when the catalogue's `suite` version is newer than the running version, the top row says "A new suite installer is available" with **Update now** and **Later**.
- **Update now** downloads the new package, checks it, and starts it. On Windows the new setup runs silently, replaces the old version and starts the new one. On macOS the app in `~/Applications` is replaced the same way as in SU5, and the new one starts. On Linux the running AppImage file (`$APPIMAGE`) is replaced and the new one starts. Then the old process ends.
- **Later** enables the other buttons for this session. Before the update, the other buttons stay disabled, so the person decides first (EI2: "updates itself first").
- When the suite installer runs from a place it cannot replace (a development build, or a macOS disk image that is not copied), the row says "Copy the suite installer to your Applications folder to update it." and **Update now** stays disabled.
- It never installs a suite installer older than the running one. The `sequence` rule (SI10) applies as for every catalogue.

#### SU9. Asking before closing during an action

- **Recommended:** the rule from SUI.1 applies to every new action, also to self-update: closing during an action asks "Closing now can leave it unusable. Close anyway?". Self-update has no **Cancel** after the new setup has started.

### B. The catalogue and the tools

#### SU10. What the catalogue holds for each system

- **Recommended:** for the desktop and for the suite installer, the catalogue has one file for each system that the unit supports: Windows x86_64 (`.exe`), macOS aarch64 and x86_64 (`.app.tar.gz`), Linux x86_64 (`.AppImage`). A system with no file shows "Not available for this system" and a disabled **Install**.
- `tools/catalogue/build` takes the desktop and suite installer packages from given release folders. It writes each checksum from the file itself, since neither release has a `SHA256SUMS` yet. SUI.3 fixes the release layout.

#### SU11. Fixture packages for CI

- **Recommended:** a tool `tools/fixture` makes a small fake desktop for each system, with a version number: a real NSIS setup that writes the per-user uninstall entry (made with the NSIS that Tauri downloads for its bundler), a minimal `.app` folder with `Info.plist`, and an executable file for Linux. The test catalogue lists these. A CI job on each system installs, updates and removes them in a temporary home. The tests also cover a failed step that restores the old version, and a running app.
- The suite installer's own self-update is tested the same way, with a second fixture of the suite installer. The real replacement of the running program is not testable in CI, so the Windows PC check covers it (SU15).
- Fallback if the fixture NSIS proves hard: Windows tests the logic with a fake uninstall command, and the PC check covers the real one.

#### SU12. File addresses in check builds

- **Recommended:** a check build (the `test-catalogue` feature) accepts `file://` addresses for packages, as it already accepts a local catalogue file. A release build accepts only `https://`. This lets the PC check use a real desktop package from a Package run, with a local test-signed catalogue made by `tools/catalogue/build`.

### C. Repository and plan

#### SU13. Branch, first commit and plan records

- **Recommended:** branch `claude/project-thread-402wqv`. The first commit marks SUI.2 In progress in the plan, fills the SUI.2 section (Branch and Detail), and records this list as Appendix B. The code rules in `AGENTS.md` change only where SUI.2 adds a rule.
- The desktop's own records (GUI.7e) stay in the desktop repository. SUI.2 does not touch it.

#### SU14. CI

- **Recommended:** the existing installer workflow gains the fixture jobs on Ubuntu, Windows and macOS (SU11). The real `0.2.0a14` engine install check stays. The Package workflow builds the suite installer as before, and also a second package with a higher version, so that the PC check can test self-update.
- A docs-only change still runs only the link check.

#### SU15. The PC check and the suite icon

- **Recommended:** one short PC check list for Windows, with `gh run download` as step 1: install the real desktop from a Package run through a local test catalogue, update it, remove it, try to remove the engine while the desktop is installed, and update the suite installer from an older package. The list is written for people who did not follow the build.
- The suite icon (SI16) is its own issue and no part of this unit. I give a prefilled issue link with the unit's pull request.

### What happens after approval

1. One branch in the suite repository. First commit: the plan records.
2. Then the code, the fixtures and the CI. I check that CI is green on all three systems.
3. You get a compare link with a complete pull request title and text, the PC check list, and the prefilled link for the suite icon issue.

### Build choices

The build departs from the approved list in two places. Both keep the aim of the list.

- **SU11 fixtures:** the tests make their own fake packages (a `.app.tar.gz` and an executable file) in a temporary home folder, and run the macOS and Linux install code on Ubuntu, macOS and Windows runners (the Windows runner skips the parts that need Unix permissions). No separate `tools/fixture` exists. The Windows setup and uninstall code runs against a fake machine in the tests, and the Windows PC check covers the real setup. This is the fallback that SU11 names.
- **SU14 second package:** the Package workflow does not build a second suite installer with a higher version. The PC check lists the same check build in a local catalogue under a higher version number. That tests the replacement of the running program in the same way.
- **SU3 "installed by hand":** Windows and macOS read the app from the system whoever installed it, so the row shows no difference and offers **Update** and **Remove** the same way. Linux sees only an AppImage that the suite installer put in place.
- **Packages in the catalogue:** the Windows file is the NSIS setup program, the macOS file is a `.app.tar.gz` of the app, and the Linux file is the AppImage. `pnpm catalogue:build --app` lists local packages with `file://` addresses for a check catalogue. Only a check build reads such an address.

### Changes after the PC check

The project owner changed these on 2026-12-16 while checking the build. They amend SU8 and the texts of SU1.

- **SU8 as a screen.** A newer installer shows an installer update screen first, with **Update now** and **Later** and no app panels. **Later** is always enabled. After **Later**, the apps screen has one line with a link back to the update screen. Without a newer installer, the apps screen has no such line.
- **Names.** The installer is "Investment Analysis Suite Installer" or "the installer", and its product name changes to that. "Investment Analysis Suite" names the whole set of apps. Every Suite app name starts with a capital letter in the screen texts.
- **Colour.** Panels have a very dark blue background in the dark scheme.

- **Text pass.** The project owner approved a rewrite of every installer screen text and a layout pass on 2026-12-16. Buttons use sentence case and start with a verb. The apps screen shows a banner, not a link, when a newer installer exists and the person chose **Later**; the banner has one button, **Update installer**. The MCP Adapter shows as a nested card inside the Engine panel with an "Optional" badge. Each row shows its status next to its name.
- **Engine service.** The engine service belongs to the Engine, not to one app. The remove confirmation for the Desktop app no longer says that removing it stops the service, because that detail is of little use to the person and will change. The desktop issue [#112](https://github.com/PeterPontbriand/investment-analysis-desktop/issues/112) removes the Windows uninstaller's stop and the desktop's start at login at first connection.

## Appendix C: SUI.3 decisions

The project owner approved SR1 to SR14 on 2026-12-17, each as recommended, after the rulings recorded in SR10, SR11 and SR13. The list is recorded word for word.

Unit SUI.3 of the [suite installer plan](https://github.com/PeterPontbriand/investment-analysis-suite/blob/main/docs/plans/SUI_SUITE_INSTALLER_PLAN.md#sui3-release-signing-and-clean-machine-checks). The approved rules EI1 to EI18, SI1 to SI16 and SU1 to SU15 stay as they are, except where an item below says "amends". Facts checked on 2026-12-17 against suite `main` (772ef53), desktop `main` (9053863) and engine release `v0.2.0a14`.

**Facts that shape this list.**
- The desktop app has no GitHub release and no release workflow. GUI.7e ("Use an installed engine") is not built. The desktop app installs its own engine until GUI.7e.
- SignPath Foundation signs only a project that is "already released in the form that should be signed". Every signing needs a manual approval in SignPath. The project's home and download pages must show a "Code signing policy" with the team roles. All team members need two-factor sign-in on GitHub and SignPath. ([terms](https://signpath.org/terms))
- The suite installer keeps the highest accepted catalogue `sequence` in one file, whatever key signed it. The project owner's PC already accepted test catalogues with sequence 2. A real catalogue that starts at 1 would be refused there. (Found while preparing this list.)
- The release build trusts no key yet (`RELEASE_PUBLIC_KEY = None`).

### A. The catalogue

#### SR1. Where the real catalogue is published (Owner's call: amends SI12)

- **Recommended:** on this repository's GitHub Pages site: `https://peterpontbriand.github.io/investment-analysis-suite/catalogue.json` and `catalogue.json.sig`. A Pages deploy replaces the whole site at once, so the catalogue and its signature never disagree. A catalogue change needs no new suite release. GitHub Pages is free for a public repository. Pages can serve a file up to 10 minutes old after a change.
- **Alternative (SI12 as approved):** `releases/latest/download/catalogue.json`. Then every catalogue change needs a full new GitHub release that also carries copies of the suite installer files, and a suite release must make its own catalogue in the workflow.
- Release builds read only this address. Check builds keep `IAS_CATALOGUE_URL` and the test catalogue.

#### SR2. The catalogue in the repository

- **Recommended:** the catalogue lives unsigned in `catalogue/catalogue.json`. It changes only through a pull request, so every change is reviewed and kept in the history. `pnpm catalogue:build` makes it; for apps it takes `https` addresses of published release files and downloads them to compute each checksum.
- A pull request that changes it runs a check: the format is valid, the `sequence` is higher than on `main`, every file downloads and matches its checksum, and the real engine install (SI15) passes on Ubuntu, Windows and macOS with a test-signed copy of it.

#### SR3. Who signs, and when

- **Recommended:** a workflow "Publish catalogue" signs and deploys. It runs on a push to `main` that changes `catalogue/` or `site/`, and by hand. It runs in a GitHub environment `catalogue` that holds the secret `CATALOGUE_SIGNING_KEY` and accepts only the `main` branch. It signs the exact bytes of `catalogue/catalogue.json`, checks the signature with the public key in the code, and refuses to deploy when they differ. Merging the pull request is the approval; there is no second click.
- **Alternative:** the environment also needs the project owner's approval click for each deploy.

#### SR4. The signing key

- **Recommended:** one Ed25519 key pair, made tonight on the project owner's PC by a script in the SUI.3 branch (`installer/tools/catalogue/New-ReleaseKey.ps1`). The script also makes the `catalogue` environment and turns on GitHub Pages (source: GitHub Actions), so no other setting is needed later. The private key is never written to a file. It goes to the password manager (through the clipboard) and to the environment secret. The script commits the public key as `installer/catalogue-release-key.txt` and pushes it to the branch. The release build reads that file; a build without it trusts no key, as today.
- If the private key is lost, the password manager copy restores it. If both are lost or the key leaks, installed suite installers cannot accept a new key, and each person must download the suite installer again.
- **Alternative:** a second, offline backup key that the code also trusts. It allows a key change by self-update, but adds a second secret to keep and more code.

#### SR5. The sequence for each key

- **Recommended:** the suite installer keeps the highest sequence in a separate file for each trusted key (`catalogue-sequence-<first 16 hex digits of the key's SHA-256>`). Test catalogues then never block real ones. The real catalogue starts at sequence 1. The old `catalogue-sequence` file is no longer read.

### B. The suite installer release

#### SR6. What the first public release holds

- **Recommended:** suite installer `0.1.0` with a catalogue that lists the engine `0.2.0a14` (with the MCP adapter) and the suite installer itself. The desktop app is not listed yet; its row shows "The Desktop app is not available for this computer yet." A catalogue-only change adds the desktop app after its first release with GUI.7e.
- The release text says that the engine is a pre-release.

#### SR7. How a suite installer release is made

- **Recommended:** the project owner pushes a tag `v<version>` on `main`. A workflow "Release" checks that the tag matches the version in `tauri.conf.json`, `Cargo.toml` and `package.json`, and that the release key file exists. It builds release builds on four targets and publishes one GitHub release, not marked as pre-release, with fixed file names:
  - `Investment-Analysis-Suite-Installer-windows-x86_64-setup.exe`
  - `Investment-Analysis-Suite-Installer-macos-aarch64.dmg` and `...-macos-x86_64.dmg` (for people)
  - `Investment-Analysis-Suite-Installer-macos-aarch64.app.tar.gz` and `...-macos-x86_64.app.tar.gz` (for self-update)
  - `Investment-Analysis-Suite-Installer-linux-x86_64.AppImage`
  - `SHA256SUMS`
- The release text comes from `docs/releases/<version>.md`, which must exist. The workflow first makes a draft, uploads every file, then publishes it, so nobody sees a half-filled release.
- After the release, a catalogue pull request lists the new version, so installed suite installers update themselves (SU8).
- The Windows setup program is stored as a workflow artifact before it is attached. SignPath needs that, so its signing step can be added later without a new layout.

#### SR8. macOS

- **Recommended:** unsigned, as today, with Tauri's ad-hoc signature (`signingIdentity: "-"`) so that Apple silicon Macs offer **Open Anyway** instead of "damaged". The download page tells the person how to open it once.

#### SR9. The download page

- **Recommended:** one plain page on the same Pages site (`index.html`, no scripts, no tracking, no outside fonts): what the suite is, four download buttons that point to `releases/latest/download/<fixed name>`, what each system shows the first time (Windows SmartScreen until signing, macOS **Open Anyway**, Linux "make it executable"), and links to the source and the releases. It follows the interface text rules. The suite README links to it.

### C. Signing

#### SR10. Windows signing order (EI14)

- **Recommended:** the first release `0.1.0` is unsigned, because SignPath Foundation signs only a project that is already released. After it, the project owner applies to SignPath Foundation for the suite installer and the desktop app (EI14). A new suite issue "Sign the Windows suite installer with SignPath Foundation" holds the steps and the conditions. The signing step in the release workflow is its own later change, after SignPath accepts the project.
- The page and README get the "Code signing policy" section when signing starts, not before, so they never claim a signature that does not exist.
- **Risk to know:** SignPath's terms ask for "no proprietary code" in the project. The suite installer is Apache-2.0, but a later paid app could reach people through it. The project owner ruled on 2026-12-17: when a paid app comes into existence, the budget grows to pay at least for Windows and Apple signing, so paid certificates then replace SignPath where needed.

### D. Checks and procedure

#### SR11. Clean-machine checks

- **Recommended:**
  - **Windows:** the project owner checks the published `0.1.0` in Windows Sandbox (Windows 11 Pro, free), or in a new local Windows user account if the PC has Windows Home. A short check list comes with the release.
  - **macOS:** the check joins the pending Mac checks issue (desktop #85), run in a new macOS user account.
  - **Linux:** the real engine install in CI (SI15) covers the install code on Ubuntu. The project owner checks the released AppImage before 1.0.0 (ruling of 2026-12-17) in a virtual machine with a current Ubuntu Desktop LTS (VirtualBox, free; Hyper-V on Windows Pro), restored to a "clean" snapshot before each check. A Docker container is not used: it has no desktop session, no service manager for the start at login, and no FUSE for the AppImage. Old hardware assembled into a Linux PC is the fallback if the virtual machine's graphics fail.
- After each catalogue deploy, a job downloads the published catalogue, checks the signature with the release key and checks every listed file.

#### SR12. The release procedure

- **Recommended:** `docs/RELEASING.md` in this repository: the steps for a suite installer release, for a catalogue change after an engine or desktop release, and what to do if the key is lost. Threads prepare the branch; the project owner merges and pushes tags, from one ordered step list in the project chat.

#### SR13. Branch and records

- **Recommended:** branch `feat/sui-3-release`. (Renamed on 2026-12-17 at the project owner's request: a branch name says what the branch holds, for example the unit's name.) The first commit marks SUI.3 In progress, fills its section, and records this list as Appendix C of the plan. The public key commit comes from the project owner's key script.

#### SR14. A record of where the suite installer is (for the desktop app's GUI.7e)

- **Recommended:** at each start, the suite installer writes `suite-installer.json` in its own folder (`investment-analysis-suite` in the user's local application data): `{"format": 1, "version": "<its version>", "program": "<path>"}`. The path is the `.exe` on Windows, the `.app` folder on macOS and the AppImage file (`$APPIMAGE`) on Linux. A development build writes no record. The desktop app's **Open installer** button (GUI.7e, proposal D551) starts that program, and opens the download page when the record or the program is missing.

## Appendix D: SUI.4 decisions

The project owner approved AS1 to AS14 on 2026-12-19, each as recommended, with one note on AS4: Ollama gets no button, because it is not an MCP host. The list is recorded word for word.

Unit SUI.4 of the [suite installer plan](https://github.com/PeterPontbriand/investment-analysis-suite/blob/main/docs/plans/SUI_SUITE_INSTALLER_PLAN.md#sui4-mcp-adapter-setup-without-a-terminal). The approved rules EI1 to EI18, SI1 to SI16, SU1 to SU15 and MA1 to MA23 stay as they are, except where an item says "amends". Facts checked on 2026-12-17 against suite `main` (772ef53) and engine `main` (cd51b9f, adapter as released in `0.2.0a14`).

**Facts that shape this list.**
- Today the suite installer installs the adapter, and then its panel says: "To connect an AI assistant, run ian-mcp setup in a terminal window."
- `ian-mcp setup` does two things. It registers the adapter with the engine service as the client `MCP adapter` with scope `read` only, and keeps the token in the adapter's own settings folder. Then it prints the JSON lines that an AI app needs. It runs again safely: when the kept token works, it says "already set up".
- `ian-mcp setup` prints only text. It has no `--json` option, and neither have `status` and `data-use`.
- The lines name the command through `shutil.which("ian-mcp")`, with the running program's own path as the fallback. The suite installer's own process does not see a `PATH` entry that an install adds during the same session. So the fallback gives the path inside `installs/<id>/`, and that path stops working after the next engine update.
- The command in the lines is the shim `ian-mcp.cmd` on Windows. An AI app built on Node.js cannot start a `.cmd` file directly since a 2024 security fix, unless it uses a shell. Whether Claude Desktop does is not documented.
- Claude Desktop reads `%APPDATA%\Claude\claude_desktop_config.json` (Windows) and `~/Library/Application Support/Claude/claude_desktop_config.json` (macOS), with a top-level `mcpServers` object. It reads the file only when it starts, so it must be quit fully and opened again. There is no Claude Desktop for Linux.
- LM Studio (Windows, macOS, Linux) runs models on the person's own computer. It offers an "Add to LM Studio" link: `lmstudio://add_mcp?name=<name>&config=<base64 JSON>`. Its documentation does not give the path of its `mcp.json` file.
- The data-use mode (MA17) changes only through `ian-mcp data-use <mode>` and a typed `yes`. The adapter withholds personal-use-only data by default.
- The engine install starts the engine service, so setup can run right after the adapter is installed.

### A. What SUI.4 builds

#### AS1. Setup runs as part of the adapter install

- **Recommended:** after **Install adapter** succeeds, and after an engine install or update that includes the adapter, the suite installer runs `ian-mcp setup --json` itself. The result shows in the adapter's panel, like every other step.
- The terminal sentence "run ian-mcp setup in a terminal window" goes away.
- When setup fails, the panel shows the reason in plain words and a **Set up again** button. The button stays visible and is disabled while any action runs.
- Alternative: a separate **Set up** button that the person must press. It adds a step that the person can forget, and the adapter is useless without it.

#### AS2. The adapter panel after setup

- **Recommended:** the adapter's panel gets a section "Connect an AI app" with one row for each supported AI app (AS4) and a row "Other AI apps" (AS6).
- When the suite installer opens, it runs `ian-mcp status --json` and shows one line: "Ready for AI apps" or the reason it is not ready, for example "The Engine is not running."
- The panel shows no token, client ID, scope name or JSON unless the person opens "Other AI apps".

#### AS3. What the panel says about permissions

- **Recommended:** one sentence: "AI apps can read your results. To let them run analyses or change your watchlists, allow it in the Desktop app." The suite installer does not change the adapter's permissions, because it is not an engine client (scope limit of the SUI plan).

### B. AI apps

#### AS4. Which AI apps get a one-click button

- **Recommended:** two:
  - **Claude Desktop** (Windows, macOS): button **Add to Claude Desktop**. The suite installer writes the entry into Claude Desktop's configuration file (AS5).
  - **LM Studio** (Windows, macOS, Linux): button **Add to LM Studio**. The suite installer opens the `lmstudio://add_mcp` link, and LM Studio adds the entry itself.
- A button is disabled when its app is not found on the computer, with the reason: "Claude Desktop is not installed on this computer." Claude Desktop is found by its settings folder; LM Studio by its `~/.lmstudio` folder.
- Record of 2026-12-31, which replaces the LM Studio rule above: Windows and macOS keep LM Studio's data folder after an uninstall. The Suite Manager therefore looks for the program there. On Windows it reads LM Studio's uninstall entry and the usual program folders. On macOS it looks in the two `Applications` folders. Linux has no fixed place for the program, so there the data folder is the only sign. The data folder is `~/.lmstudio`, `~/.cache/lm-studio` (older versions), or the folder that `~/.lmstudio-home-pointer` names. If LM Studio is installed but has no data folder, the button asks the person to open LM Studio once.
- Why these two: Claude Desktop is the most used MCP host for people who do not program. LM Studio is the common choice for a model on the person's own computer, which matters for the data-use mode (AS9).
- Ollama gets no button. It runs models but is not an MCP host, so it cannot start the adapter. The project owner plans to use Ollama models through the Assistant, which connects the adapter in its own unit.
- Alternative: more apps now (Cursor, VS Code, ChatGPT desktop). Each has its own file and format, and they are tools for programmers. "Other AI apps" covers them.

#### AS5. How the suite installer writes Claude Desktop's file

- **Recommended:**
  - It reads the file, adds or replaces only the entry `investment-analysis-engine` in `mcpServers`, and keeps every other entry and setting.
  - It keeps a copy of the old file beside it (`claude_desktop_config.json.before-investment-analysis`) before the first change, and writes the new file through a temporary file and a rename.
  - It refuses to change a file that is not valid JSON. The panel then says: "Claude Desktop's settings file could not be read, so it was not changed." and shows the lines to copy (AS6).
  - After the change the panel says: "Quit Claude Desktop fully and open it again to use the Engine." On Windows "fully" means from the icon in the notification area; the text says so.
- **Remove adapter** also removes this entry, but only when the entry still names the suite's command. The panel says so.
- Alternative: show the lines only, and let the person edit the file. That is the terminal-free version of today's problem.

#### AS6. Other AI apps

- **Recommended:** a collapsed row "Other AI apps". Opened, it shows the JSON lines that `ian-mcp setup --json` returns, a **Copy** button, and one sentence: "Paste these lines into the MCP settings of your AI app."
- This is the only place where JSON shows.

#### AS7. The command that AI apps start

- **Recommended:** every entry names the stable shim in the runtime folder's `bin` folder, never a path inside `installs/<id>/`, so an engine update does not break the AI app.
- On Windows the entry starts the shim through `cmd.exe`: `"command": "C:\\Windows\\System32\\cmd.exe", "args": ["/d", "/c", "<runtime>\\bin\\ian-mcp.cmd", "serve"]`, with the real `cmd.exe` path taken from the system folder. It works whether or not the AI app uses a shell.
- On macOS and Linux the entry names `<runtime>/bin/ian-mcp` directly.
- The SUI.4 check on a PC confirms that Claude Desktop and LM Studio start the adapter from these entries, with a space in the user folder's name. If the Windows form fails there, the implementer stops and escalates; it is not changed in code without approval.
- Alternative: an `.exe` launcher in `bin`. It needs a new build product in the engine release, and the PC check shows first whether it is needed.

### C. Engine change

#### AS8. Machine-readable adapter commands (engine unit INS.3)

- **Recommended:** a small engine unit INS.3 under plan row 18A, one pull request, in the next engine pre-release:
  - `ian-mcp setup --json`: one JSON object with `outcome` (the existing `SetupOutcome` values), `detail`, and `host_entry` (the `mcpServers` entry of AS7, present only on success). Exit codes stay as today.
  - `ian-mcp status --json`: `connected`, `problem` (the failure code or null), `scopes` and `data_use`.
  - `ian-mcp data-use --json` with no mode: the current mode. With a mode it changes nothing in MA17's confirmation (AS9).
  - The text form of `ian-mcp setup` also names the stable shim (AS7). This fixes the fact above for terminal users too.
  - The adapter finds the runtime folder by the install script's rule: `IAN_RUNTIME_DIR` when it is set, else the per-user default. A test checks that both rules agree, as `folders.py` already does for the settings folder.
- The suite installer requires an engine with these options. With an older engine the adapter panel says: "Update the Engine to connect AI apps." and the AI-app buttons are disabled.
- The adapter's version still equals the engine's version, so no catalogue field is added.

### D. Data-use mode

#### AS9. Changing the data-use mode without a terminal (Owner's call: amends MA17)

- **Recommended:** the adapter panel shows the mode in plain words, with a **Change** button:
  - "AI apps get all your data except data whose provider allows personal use only (for example Yahoo Finance prices). Use this when your AI app sends data to an online service." (withhold)
  - "AI apps get all your data, including data for personal use only. Use this only when your AI app runs its model on your own computer." (share)
- **Change** opens a confirmation inside the panel with the explanation and the buttons **Share all data** or **Withhold personal-use data**, and **Cancel**. After the person confirms, the suite installer runs `ian-mcp data-use <mode>` and gives it `yes` on standard input. Then: "Restart your AI app to use the change."
- This amends MA17: the person's confirmation is a click in the suite installer, not a typed word. No adapter tool can change the mode, so a model still cannot.
- Alternative: leave the mode change in the terminal. A person with LM Studio then needs the terminal after all.

#### AS10. No mode change as a side effect

- **Recommended:** **Add to LM Studio** does not switch to `share`, and **Add to Claude Desktop** does not switch to `withhold`. The LM Studio row has one sentence: "LM Studio runs models on your computer, so you can choose to share all data below."

### E. Delivery

#### AS11. Units and order

- **Recommended:** INS.3 (engine, AS8) first, then an engine pre-release, then SUI.4 (suite installer) on a test catalogue that lists that pre-release. SUI.4 does not wait for SUI.3. When SUI.3 merges first, SUI.4 merges on top of it.
- Each is one pull request, each with its own branch and thread. The suite repository's SUI.3 thread keeps its own branch. The branches have readable names with the unit ID: `feat/ins-3-adapter-json` in the engine repository and `feat/sui-4-adapter-setup` in the suite repository.

#### AS12. Tests

- **Recommended:**
  - Engine: unit tests of the three `--json` outputs, of the shim path on each system, and of the runtime-folder rule test.
  - Suite installer: Rust tests of the Claude Desktop file change (new file, other entries kept, invalid JSON refused, copy kept, removal only of an entry that names the suite's command) and of the LM Studio link; Vitest tests of the panel states.
  - CI runs the real setup on Ubuntu, Windows and macOS after a real install, as SUI.1's CI does, and checks the returned entry.

#### AS13. Check on a PC

- **Recommended:** one written check for Windows (`windows-check.md`, as in SUI.1 and SUI.2): install the adapter, press **Add to Claude Desktop**, restart Claude Desktop, ask it a question about a saved run, then **Add to LM Studio** and the same question, then change the mode, then **Remove adapter**. macOS waits for the next batched Mac round.

#### AS14. Records

- **Recommended:** the SUI plan gets this list word for word as Appendix C, a branch for SUI.4, and a completed SUI.4 row in the same pull request. The engine plan gets INS.3 under row 18A with AS8 as its record. `docs/user/MCP_ADAPTER.md` names the suite installer as the way to connect an AI app and keeps the terminal commands for computers without a screen.

### Sources

- [Connect to local MCP servers (Claude Desktop)](https://modelcontextprotocol.io/docs/develop/connect-local-servers)
- [LM Studio: MCP](https://lmstudio.ai/docs/app/mcp)
- [LM Studio: Add to LM Studio link](https://lmstudio.ai/docs/app/mcp/deeplink)

## Appendix D. SUI.6 build choices

These follow the Engine's decisions DW1 to DW12 (approved on 2026-12-21).

- **Source of the pages.** The Engine release holds `docs-site-<version>.zip`, and the catalogue lists it like every other file of the Engine release, with its address and checksum. `scripts/docs_site.py fetch` takes the zip from the signed catalogue's Engine entry, checks its checksum and unpacks it under `/docs/`. The pages therefore always describe the Engine version that the installer installs. The catalogue format does not change.
- **Older releases.** An Engine release before `0.2.0a17` holds no zip. For those versions `fetch` prints a notice and the site gets no `/docs/` pages. From `0.2.0a17` on, a missing zip fails the check. A catalogue that lists `0.2.0a17` or later is what makes `/docs/` appear.
- **Checks.** `scripts/docs_site.py` fails on a page that links to a missing file or anchor and on a missing `index.html`, `search-index.json`, `style.css` or `search.js`. The Catalogue workflow runs it in a pull request and before the Pages deploy. The Links workflow runs the script's tests.
- **Installer links.** A "Read the documentation" button is in the Engine panel, in the Desktop app panel and in the result after an install or an update. It opens `https://peterpontbriand.github.io/investment-analysis-suite/docs/` through the system's browser, with the open-a-link code that the installer already has for LM Studio. It opens only that fixed address. When the system refuses, the screen shows the address. No dependency is added.
- **Download page.** `site/index.html` links to `docs/`.

## Appendix E: Engine and link control decisions

The project owner approved these decisions on 2026-12-30. "What exists now" describes that date. "Suite installer" is the program's name before ES10.

### What exists now

- The Engine already has `ian service start`, `stop`, `status`, `enable` and `disable`. No Engine change is needed.
- The Desktop app starts the Engine when it opens. It has a "The Engine is stopped" screen with a Start button. Its Settings screen has status, Restart, Stop and "Start the Engine when I log in".
- Portfolio has a "Start Engine" button on the Valuation and Beta panels only. Its price message says "Start it" and offers no button there. It finds the Engine only through the system PATH.
- The suite installer ("Investment Analysis Suite") has "Start the Engine when I sign in". It has no Start, Stop or status controls.
- The Assistant app has no screens yet.

### Decisions

- **ES1. Two levels.** Every app can start the Engine where the user is. Full controls (status, Start, Stop, Restart, start at sign-in) are in one place.
- **ES2. The one place is today's "Investment Analysis Suite Installer", renamed (ES10).** Every user has it, because it installs the Engine. It gets an Engine status line and the controls, inside the Engine's panel.
- **ES3. No forced detour.** A user who only needs to start the Engine does not leave the app. The app shows "The Engine is stopped" with a "Start the Engine" button, then reads its data again by itself.
- **ES4. Start on open.** Every app starts the Engine when the app opens, as the Desktop app does now. It does not start it again by itself while the app stays open, so a Stop by the user holds.
- **ES5. Same words and same place.** All apps use the same message and button label, in one notice at the top of the screen. A screen does not repeat it in each panel.
- **ES6. Find the Engine the same way.** All apps find the Engine as the Desktop app does (the Engine's runtime folder), not only through the PATH.
- **ES7. Desktop Settings.** Stop, Restart and "start at sign-in" leave the Desktop's Settings. Settings keeps a status line and an "Engine controls" button that opens the Suite Manager. Connected applications and the diagnostic report stay in the Desktop for now.
- **ES8. Stop during a refresh.** The Suite Manager asks before it stops or restarts while a refresh runs, with the Desktop's current wording.
- **ES9. This computer only.** The controls act on the Engine on this computer. An app that uses an Engine on another computer (Investment Analysis Link, later) shows that Engine's state and offers no Start or Stop.
- **ES10. Rename it to "Investment Analysis Suite Manager"** ("the Suite Manager" in running text). Managing covers installing, updating, starting, stopping and pairing. The short name is safe to use alone. Other choices: "Suite Control Panel" (says where the switches are, but Windows has its own Control Panel, so the full name is always needed), "Suite Host Manager" ("host" already means the always-on computer that runs the Engine) or "Suite Configurator" (suggests settings that you set once).
  - The window title, app name, shortcuts, interface text, download page and user docs of every app change.
  - The repository, the internal app identifier and the release file addresses stay, so that updates keep working.
  - The update from the installer must leave one entry on the computer, with no old name left behind.
- **ES11. The Suite link is controlled in the same app.** The approved Suite link plan (LK16) already puts "Add a computer" and the list of paired computers there. This adds a "Connected computers" panel beside the Engine's panel, with the link's status, Start, Stop and start at sign-in. The panel installs the link when the user first presses "Add a computer".
  - An app that needs a stopped link shows the same kind of notice and Start button as for the Engine (ES3, ES5).
  - A computer with no screen uses the terminal commands.

### Order of work

1. Suite Manager: rename, then status and controls (ES2, ES8, ES10).
2. Portfolio: notice, start on open, finding the Engine (ES3 to ES6).
3. Desktop: notice wording and Settings (ES5, ES7). ES7 ships after step 1 is released.
4. Assistant: ES3 to ES6 are written into its first app plan.
5. Link controls (ES11): after the link has login start, status and stop commands (its LINK.3), with the installer screens of the Suite link plan.

### Not included

- A shared code library for the apps. Each app implements the same written rule.
- A tray icon.

## Appendix F: SUI.7 build choices

These choices settle what ES1 to ES11 leave open. They change none of them.

- **Where the controls are.** A "Background service" part inside the Engine's panel, with the status, **Start**, **Stop**, **Restart** and the sign-in check box. The panel's title row also shows **Running** or **Stopped**.
- **How it acts.** Only through the installed Engine's `ian service` commands with `--json`. No catalogue and no network is needed.
- **No start on open.** The Suite Manager does not start the Engine when it opens. A person opens it to see and control the Engine, so a **Stop** holds. ES4 is for the applications.
- **Status.** The Suite Manager reads it at its start, after each action and when its window gets the focus.
- **Old name on Windows.** The setup program installs into a folder with the new name and removes the old entry and shortcuts. A copy of the program stays at the old path until its first start, because an old installer that updates itself starts that path. A shortcut or taskbar pin that a person made to the old path stops working after that start.
- **Old name on macOS.** The new program renames its `.app` folder at its first start, and starts again.
- **Linux.** The AppImage keeps its file name, which holds "Installer".

## Appendix G: SUI.10 UI sweep decisions

The project owner approved these decisions on 2026-12-31. The numbers are those of the approved list. The decisions for the Desktop and Portfolio applications are recorded in their own repositories.

- **UI1. Title.** Line 1 is "Investment Analysis Suite", on one line. Line 2 is the application ("Manager" here), sized to the same width.
- **UI2. Menu.** Help, Settings and About stand at the bottom, in that order. The Suite Manager has no Getting started screen.
- **UI3. About screen.** A larger application icon stands to the left of the title.
- **UI5. Appearance.** System, Light and Dark, as in the Desktop application. Each application keeps its own choice.
- **UI14. Open button.** At the top right of each listed application's panel, except the Engine's. Today that is the Desktop application. It is disabled while the application is not installed, and it never starts a second copy.
- **UI15.** The icon above the menu is removed.
- **UI16. Help screen.** The documentation link, the diagnostic report and the log files. The documentation buttons leave the application panels and the About screen. The link that shows once after an installation stays.
- **UI17. Settings screen.** Appearance, start at sign-in, SEC identity, backups and removal of data, and connected applications. The Engine's status facts are in the Engine's panel.
- **UI18.** The SEC identity stays in the Desktop application too, because it asks for it at first use.
- **UI19.** Every other application has an **Open Suite Manager** button, as the Suite Manager has an Open button for each application that it lists.

