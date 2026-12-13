# Suite installer (SUI) plan

## At a glance

- **What this is:** the suite installer, the one program that a person downloads. It installs or updates the Engine first, then installs, updates or removes the applications that the person chooses: the Desktop application, the MCP adapter, and later the Assistant. It stays installed, so that it also updates them.
- **What it is not:** an updater inside any application, an installer for an older Engine, or a tool that creates, upgrades or erases a database. It does not register as an Engine client.
- **Rules it follows:** the [suite installer record](../DIRECTION.md#the-suite-installer-2026-12-13-project-owner), the [shared rules](../shared-rules/SHARED_RULES.md), and the approved decisions EI1 to EI18 in the Engine's [v0.2 plan](https://github.com/PeterPontbriand/investment-analysis-engine/blob/main/docs/project/milestones/v0.2/IMPLEMENTATION_PLAN.md#appendix-d-suite-installer-decisions).

## Sequence and status

| Order | Work | Status | Completed |
| :--- | :--- | :--- | :--- |
| SUI.1 | [Engine and adapter install](#sui1-engine-and-adapter-install) | Planned | |
| SUI.2 | [Applications and self-update](#sui2-applications-and-self-update) | Planned | |
| SUI.3 | [Release, signing and clean-machine checks](#sui3-release-signing-and-clean-machine-checks) | Planned | |

## SUI.1 Engine and adapter install

- **Problem:** a person must install the Engine before any application can use it, and today only the Desktop application can install it.
- **Decision:** a small Tauri application, with one code base for Windows, macOS and Linux (EI3). It reads a signed catalogue (EI5), bundles `uv`, and runs the Engine's `install_engine.py` to install, update or remove the Engine and the MCP adapter (EI6 to EI9, EI12). The Desktop application's existing engine install code moves here (EI3).
- **Scope:** the repository's code setup (Tauri project, CI, quality checks, code rules in `AGENTS.md`), the catalogue format and its Ed25519 signature, the Engine and adapter install, update and removal, and their screens. A decision list (screens, texts, catalogue fields) comes first. The unit's first commit holds this plan's records.
- **Branch:** to be set.
- **Detail:** ⚠ no slice plan yet. It waits for the Engine's `install_engine.py` (Engine work package 18A, INS.2) on a branch, and pins Engine pre-release `0.2.0a14`.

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
