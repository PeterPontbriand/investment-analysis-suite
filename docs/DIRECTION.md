# Direction of the suite

Rulings and design directions that concern more than one application. Each is dated and keeps its source.

## Models stay outside the Engine (2026-12-06, project owner)

The Investment Analysis Engine has no interaction with language models. Models reach it only through its versioned local HTTP API, or through an MCP adapter built on that API. The Engine stays entirely deterministic quantitative analysis. Every part of the suite that involves a model lives in a separate application. The [Investment Analysis Assistant](https://github.com/PeterPontbriand/investment-analysis-assistant) answers questions in plain English and later does multi-step work. A future Investment Analysis Evaluator tests predictive claims.

Consequences ruled on the same day:

- A model's reading of a filing is not Engine evidence.
- Answer Records live in the Assistant's own store, not in the Engine's database.
- Executive PDF reporting belongs to the Assistant and to whatever serves as its interface; whether that involves the Desktop application is not decided.
- The Engine's planned "Light Mode" step and two of its version 0.2 exit criteria leave the Engine. A Desktop 1.0 release meets the intent behind Light Mode.

## Applications and names (2026-12-06)

| Application | Repository | State |
| :--- | :--- | :--- |
| Investment Analysis Engine (IAN) | [investment-analysis-engine](https://github.com/PeterPontbriand/investment-analysis-engine) | Built |
| Investment Analysis Desktop (IAD) | [investment-analysis-desktop](https://github.com/PeterPontbriand/investment-analysis-desktop) | Built |
| Investment Analysis Assistant (IAA) | [investment-analysis-assistant](https://github.com/PeterPontbriand/investment-analysis-assistant) | Planning only |
| Investment Analysis Evaluator (IAE) | None yet | Described in [Product boundaries](PRODUCT_BOUNDARIES.md) |
| Portfolio application | None yet; no name yet | Described in [Product boundaries](PRODUCT_BOUNDARIES.md) |

This repository holds the suite's documentation only. The project owner decides separately on a rename of the existing applications or on a suite brand, when a public launch is near. Repository names can change later, because GitHub redirects the old address.

## Multiple user databases (2026-12-01, project owner)

The Engine may later manage several user databases. Each user database has its own sample database, and the SEC identity belongs to each user database. Nothing in an application should assume a single database: no database name, path or count in strings, preferences or code. The Desktop application records this as decision D460 in its [first-run plan](https://github.com/PeterPontbriand/investment-analysis-desktop/blob/main/docs/project/milestones/v0.1/gui-5/GUI_5_FIRST_RUN_AND_INSTALLER_SLICE_PLAN.md).

## Rules that bind every application

- Applications reach each other only through a stated route: the Engine's versioned local HTTP API. No application reads another's database or imports its code.
- A document in one application's repository may describe another application only as an external client of the API, with a link here. It does not plan that application's behaviour.
- Anything needed later lives in a repository, never only in a chat, a project file or a note.
