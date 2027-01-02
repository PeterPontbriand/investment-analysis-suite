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
| Investment Analysis Assistant (IAA) | Code and plan: private `investment-analysis-assistant-app` ([2026-12-23 record](#investment-analysis-assistant-repository-created-2026-12-23)). Earlier planning and reference code: [investment-analysis-assistant](https://github.com/PeterPontbriand/investment-analysis-assistant) | Planned |
| Investment Analysis Evaluator (IAE) | None yet | Described in [Product boundaries](PRODUCT_BOUNDARIES.md) |
| Portfolio application | None yet; named by the [2026-12-15 record](#investment-analysis-portfolio-named-2026-12-15) | Described in [Product boundaries](PRODUCT_BOUNDARIES.md) |
| Investment Analysis Link | `investment-analysis-link` ([2026-12-30 record](#investment-analysis-link-2026-12-30-project-owner)) | Planned |

This repository holds the suite's documentation only. The project owner decides separately on a rename of the existing applications or on a suite brand, when a public launch is near. Repository names can change later, because GitHub redirects the old address.

## Multiple user databases (2026-12-01, project owner)

The Engine may later manage several user databases. Each user database has its own sample database, and the SEC identity belongs to each user database. Nothing in an application should assume a single database: no database name, path or count in strings, preferences or code. The Desktop application records this as decision D460 in its [first-run plan](https://github.com/PeterPontbriand/investment-analysis-desktop/blob/main/docs/project/milestones/v0.1/gui-5/GUI_5_FIRST_RUN_AND_INSTALLER_SLICE_PLAN.md).

## The Engine as a shared service (2026-12-08, project owner)

The Engine becomes a long-lived service that every application uses. The Engine's [shared-service plan](https://github.com/PeterPontbriand/investment-analysis-engine/blob/main/docs/project/milestones/v0.2/service/SVC_CONTRACT_AND_SLICE_PLAN.md) holds the decisions (SS1 to SS31) and the order of work. These rulings bind every application:

- **One Engine for each computer user.** At most one long-lived Engine runs for each user account on a computer. Every application on that computer connects to it. No application bundles or runs an Engine of its own beside it.
- **Who installs the Engine.** (Replaced on 2026-12-13 by [The suite installer](#the-suite-installer-2026-12-13-project-owner).) The Engine runtime lives in a folder of its own, not in any application's folder. Any application may install it or update it with the same pinned, hash-checked procedure, but only when the installed Engine is older than the application's minimum. No application installs an older Engine.
- **Who owns which data.**

  | What | Owner |
  | :--- | :--- |
  | User databases, backups, sample copies, schedules | Engine |
  | Users, database registry, client registrations, service file, encryption certificate | Engine |
  | Engine log | Engine |
  | Each application's preferences and own store (for example the Assistant's Answer Records) | That application |

  Uninstalling an application never removes the Engine or the Engine's data. "Remove all my data" in an application erases the Engine's current user database and that application's own store. It never deletes another application's store.
- **Clients and scopes.** Each application registers with the Engine and gets its own token. A token belongs to one user and has scopes: `read`, `analyze`, `edit`, `admin` (the user's own data) and `engine_admin` (users, remote access and the service itself). An application asks only for the scopes it needs. An adapter that serves a language model never holds `admin` or `engine_admin`.
- **Users.** The Engine holds users from the start, and each user database belongs to one user. While a data provider whose terms allow personal use only is configured, the Engine holds one user, who may own several databases. The SEC identity is the name and email of the user who owns the database, so the [multiple user databases](#multiple-user-databases-2026-12-01-project-owner) direction still holds.
- **Workspace for each client.** Opening the sample in one application does not switch another application. Schedules never run on the sample.
- **Versions.** An application checks the Engine's `features`, not its exact version, and states its minimum Engine version in its own plan. From the Engine's `v0.2.0`, `/v1` takes only additive changes. Each application sends its name and version in the `IAN-Client` header.
- **Data sent to a model.** The Engine serves the license class of each input. The program that passes data to a language model applies the data-provider terms. The Engine does not withhold data from a user's own clients.

Not yet decided: remote access (listening address, encryption and pairing) and where the MCP adapter lives. They are decided before that stage starts.

## Licensing and the open/paid line (2026-12-09, project owner)

The project owner approved these rules on 2026-12-09.

- **The line.** The [Engine](https://github.com/PeterPontbriand/investment-analysis-engine) and the [Desktop application](https://github.com/PeterPontbriand/investment-analysis-desktop) are open source under Apache-2.0, and stay so. The Assistant, the Evaluator, the portfolio application and any hosted service may be paid. Each is decided when its first release is planned. No price is set by this ruling.
- **New application code.** No new code for the Assistant, the Evaluator or the portfolio application goes into a public repository until that application's license is chosen. The reference copies in the Assistant repository were published under Apache-2.0 and stay under it.
- **Contributor terms.** No repository accepts code pull requests until a contributor license agreement is published. The agreement grants rights to the project owner and the owner's assigns, so the copyright can move to a company without new signatures. Issues and ideas are welcome now.
- **Copyright holder.** The notices name the project owner personally. The project owner intends to move the copyright to 6460666 Canada Limited, a corporation that the project owner holds. That happens after the corporation is confirmed to be in good standing and the existing code is assigned to it in a signed writing with a moral-rights waiver. After that, each repository's notice changes to name the corporation.
- **Data terms.** A code license does not license a provider's data. A paid application that stores, shows or passes on Yahoo Finance data needs its own decision first, as the provider-terms rulings say. The Engine's shipped sample database holds only SEC-sourced facts.
- **Dependencies.** Dependencies must carry permissive licenses (MIT, BSD, Apache-2.0, ISC or the Python Software Foundation license). A license check in each repository's continuous integration and a third-party notices file in each installer are planned work.
- **Names.** The application names are descriptive. Apache-2.0 grants no trademark rights. A brand is decided later and checked before use on a paid product.
- **Lawyer.** No legal advice is bought yet. The project owner asks for it at the first of these events: outside code arrives, money is taken, a paid product shows market data, or the copyright moves to the corporation.

## Engine 1.0, the desktop release and the MCP adapter (2026-12-12, project owner)

The project owner approved these rules on 2026-12-12. They amend the [shared-service record](#the-engine-as-a-shared-service-2026-12-08-project-owner) where it names `v0.2.0` and where it leaves the MCP adapter's home open. The Engine's [v0.2 plan](https://github.com/PeterPontbriand/investment-analysis-engine/blob/main/docs/project/milestones/v0.2/IMPLEMENTATION_PLAN.md#appendix-a-path-to-release-100-decisions) holds the full decision list (N1 to N24).

- **Order.** First, the Engine ships release 1.0.0 with no more strategies than it has, except one that a simulated contributor run adds before the first release candidate. Second, the Desktop application catches up with the Engine before the Engine's API freezes, and both release 1.0.0 together. Third, serious work on the Assistant starts.
- **Engine 1.0.0.** It is the first Engine release that is not a pre-release. Every rule that started at the Engine's `v0.2.0` now starts at `v1.0.0`. From then on, `/v1` takes only additive changes.
- **Desktop 1.0.0.** The Desktop application releases as 1.0.0 together with Engine 1.0.0. It ships unsigned on Windows, as decided on 2026-12-23. SignPath Foundation declined the free signing application on 2026-12-29, and no signing route is open while the budget is USD 0. macOS builds stay unsigned.
- **The MCP adapter.** It is built before Engine 1.0.0. It lives in the Engine repository as a separate package with its own release file, built by the Engine's release tag. It imports nothing from the Engine's package and reaches the Engine only through the HTTP API, as an ordinary client with its own token, so the Engine itself still has no interaction with a model. It is open source under Apache-2.0, like the Engine, so any MCP host can use it. Suite applications, the Assistant included, do not use the adapter: they call the HTTP API directly ([WP21 of the Engine's price lookup fixes](https://github.com/PeterPontbriand/investment-analysis-engine/blob/main/docs/project/milestones/v0.2/IMPLEMENTATION_PLAN.md#appendix-p-price-lookup-fixes), approved 2026-12-22, and the [2026-12-23 record](#investment-analysis-assistant-repository-created-2026-12-23)).
- **Strategies after 1.0.0.** New strategies come in `1.x` releases of the Engine, and the Assistant's real use sets their order.
- **The Assistant.** Before its coding starts, the project owner chooses its license, as the licensing record requires.

Still not decided: remote access (listening address, encryption and pairing). It is not part of either 1.0.0 release.

## The suite installer (2026-12-13, project owner)

The project owner approved these rules on 2026-12-13. They replace the "Who installs the Engine" ruling of the [shared-service record](#the-engine-as-a-shared-service-2026-12-08-project-owner) and amend the [Engine 1.0 record](#engine-10-the-desktop-release-and-the-mcp-adapter-2026-12-12-project-owner) where it says how the Desktop application ships. The Engine's [v0.2 plan](https://github.com/PeterPontbriand/investment-analysis-engine/blob/main/docs/project/milestones/v0.2/IMPLEMENTATION_PLAN.md#appendix-d-suite-installer-decisions) holds the full decision list (EI1 to EI18). The [suite installer plan](plans/SUI_SUITE_INSTALLER_PLAN.md) holds the work.

- **One download.** A person downloads one program, the suite installer. It installs or updates the Engine first, every time. Then it installs, updates or removes the applications that the person chooses: the Desktop application, the MCP adapter, and later the Assistant. It stays installed, so that the person opens it again to update or remove a program.
- **Who installs the Engine.** Only the suite installer installs, updates or removes the Engine. It runs the Engine's own install script. The Engine runtime lives in a folder of its own, `investment-analysis-engine-runtime`, not in any application's folder. An application finds the installed Engine through that folder and checks its version. It never downloads, installs or updates the Engine. When the Engine is missing or older than the application's minimum, the application offers to open the suite installer.
- **Updates.** The suite installer updates every program, the Desktop application included. Applications have no updater of their own. Nothing updates automatically before 1.0.0.
- **The catalogue.** Each suite installer release holds a signed catalogue of the current version of each program. The suite installer checks every download against it.
- **Home.** The suite installer lives in this repository, which therefore holds code from the suite installer's first unit on.
- **Release.** The Engine's freeze does not wait for the suite installer. The Desktop application's 1.0.0 and the suite installer's 1.0.0 release together, after the Engine's 1.0.0. Both ship unsigned on Windows until a free signing route accepts the project. macOS builds stay unsigned.

## Investment Analysis Portfolio named (2026-12-15)

On 2026-12-15, the project owner approved the name Investment Analysis Portfolio and the repository name `investment-analysis-portfolio`. This record amends the no-name and no-repository statements in [Applications and names (2026-12-06)](DIRECTION.md#applications-and-names-2026-12-06) and [Decision record: portfolio application (2026-11-24)](PRODUCT_BOUNDARIES.md#decision-record-portfolio-application-2026-11-24). The application remains planned and unscheduled. The repository does not yet exist.

## Assistant requests portfolio analysis (2026-12-15)

When the Portfolio API is built, the Assistant may request a named portfolio analysis from Investment Analysis Portfolio. The Portfolio app reads only the holdings needed for that request from its own store. It sends them to the Engine through the Engine's versioned local HTTP API. The Engine calculates and stores the evidence. The Portfolio app returns the Engine's result to the Assistant. The Assistant does not read the Portfolio database or calculate numbers.

This amends the rule that names the Engine API as the only route between applications. The Portfolio API's shape belongs in the Portfolio plan when that plan is needed.

## Assistant reads the portfolio snapshot (2026-12-30, project owner)

The project owner approved this rule on 2026-12-30. It amends the [2026-12-15 record](#assistant-requests-portfolio-analysis-2026-12-15), which let the Assistant request a named portfolio analysis only.

- **Snapshot.** The Assistant may also read a snapshot of the portfolio from Investment Analysis Portfolio: accounts, holdings, cash and totals. The Portfolio app calculates every number in it.
- **Consent.** The Portfolio API is off until the user turns it on. The user allows each application before it can read. The API accepts connections from the same computer only.
- **Read only.** The API changes no account, instrument or transaction. The Assistant still does not read the Portfolio database.
- **Where the shape is defined.** The Portfolio repository documents the API and holds its decisions.

## Investment Analysis Portfolio repository created (2026-12-23)

On 2026-12-23, the project owner approved the first plan of Investment Analysis Portfolio. The plan is in `docs/PLAN.md` of the new [`investment-analysis-portfolio`](https://github.com/PeterPontbriand/investment-analysis-portfolio) repository. This record amends the "does not yet exist" statements in [Investment Analysis Portfolio named (2026-12-15)](DIRECTION.md#investment-analysis-portfolio-named-2026-12-15) and in [Product boundaries](PRODUCT_BOUNDARIES.md#investment-analysis-portfolio).

- **Repository.** It is private. It has no license file. Its notice says "All rights reserved" and names the project owner. The license is chosen before the repository goes public or the application is offered to anyone else, and no code is public before then.
- **Interface.** The Portfolio app is a separate desktop application on the Desktop application's stack (Tauri, Vue and TypeScript). It is not a part of the Desktop application.
- **Route.** It reaches the Engine only through the Engine's versioned local HTTP API, as an Engine client of its own.
- **Order.** The order of the Portfolio units, and the Engine items that they wait on, are recorded in the Portfolio plan and in Engine issues. This record is the only suite change that version 1 of the Portfolio app plans.

## Investment Analysis Assistant repository created (2026-12-23)

On 2026-12-23, the project owner approved the first plan of Investment Analysis Assistant. The plan is in `docs/PLAN.md` of the new private `investment-analysis-assistant-app` repository. This record applies the [2026-12-12 rule](#engine-10-the-desktop-release-and-the-mcp-adapter-2026-12-12-project-owner) that the project owner chooses the Assistant's license before its coding starts.

- **Repository.** The code and the working plan live in the private `investment-analysis-assistant-app` repository. The public [`investment-analysis-assistant`](https://github.com/PeterPontbriand/investment-analysis-assistant) repository stays public. It keeps the earlier planning documents and the reference code under Apache-2.0, because other documents link to them.
- **License.** The choice made now is "all rights reserved". The private repository has no license file, and its notice names the project owner. The open or paid decision comes before the code goes public or the application is offered to anyone else, together with the data-terms decision for a paid application. No reference code is copied into the private repository. A part that a later unit ports keeps its Apache-2.0 notice.
- **Interface.** The Assistant is a separate desktop application plus a command-line program, built from one core library on the Desktop application's stack (Tauri, Vue and TypeScript). The Desktop application hosts no plug-in for it.
- **Route.** The Assistant calls the Engine's versioned local HTTP API directly, as an Engine client of its own. It does not go through the MCP adapter.
- **Models.** Version 1 uses local models only.
- **Order.** The order of the Assistant units is recorded in its plan. This record is the only suite change that version 1 of the Assistant plans.

## Investment Analysis Link (2026-12-30, project owner)

The project owner approved these rules on 2026-12-30. They answer the "remote access" question of the [shared-service record](#the-engine-as-a-shared-service-2026-12-08-project-owner) and of the [Engine 1.0 record](#engine-10-the-desktop-release-and-the-mcp-adapter-2026-12-12-project-owner), for the local network only.

- **A separate application.** Investment Analysis Link connects the computers of one user on their local network. It lives in its own repository, `investment-analysis-link`. It is open source under Apache-2.0.
- **Its job.** It pairs computers, encrypts the connection, finds the computers and passes messages between applications. It holds no analysis, no user data and no model. It does not store or log the content that it passes.
- **Where it runs.** Only paired computers run it. The suite installer installs it when the user first adds a computer.
- **Pairing.** Both computers show the same number, and the user confirms it on both. The user types no code. A computer that joins through one member is paired with the whole group.
- **Applications stay local.** No other application listens on the network. Each application still decides who may connect to it. Pairing opens no application.
- **The Engine.** The Engine does not pair computers or listen on the network. It keeps the Engine host's role, failover and backups, and reaches the other computer through the link.
- **Models.** The link may pass the Assistant's requests to a model on another computer of the user. The [rule that models stay outside the Engine](#models-stay-outside-the-engine-2026-12-06-project-owner) stands.
- **Reach.** Nothing opens to the internet.

## The Suite Manager and the Engine controls (2026-12-30, project owner)

The project owner approved these rules on 2026-12-30. They amend the [suite installer record](#the-suite-installer-2026-12-13-project-owner) where it says the program's name and job. The [suite installer plan](plans/SUI_SUITE_INSTALLER_PLAN.md#appendix-e-engine-and-link-control-decisions) holds the decisions (ES1 to ES11).

- **Name.** The suite installer is renamed to "Investment Analysis Suite Manager". Version 0.2.0 carries the new name. Earlier records keep the name "suite installer".
- **One place for controls.** The Suite Manager holds the full controls of the Engine and of Investment Analysis Link: status, start, stop and start at sign-in. It also restarts the Engine.
- **Start where you are.** Every application can start the Engine from its own screen, and starts it when the application opens. No application stops the Engine outside the Suite Manager.
- **This computer only.** The controls act on the programs of this computer.

## The Suite Manager updates the saved data (2027-01-02, project owner)

- After an Engine update, and whenever the database needs it, the Suite Manager offers **Update my data** on its Apps screen. It runs the Engine's `ian db upgrade`, which makes a backup first.
- This replaces "Must not: create, upgrade or erase a database" for **upgrade** only. The Suite Manager still creates no database.
- The other applications, the Desktop application included, do not update the database. They send the person to the Suite Manager. An application changes this only after a Suite Manager release that offers the update is in the catalogue.
- On a computer that uses an Engine host, the data is on the host. The person updates it with the Suite Manager on the host.

## Rules that bind every application

- Applications reach each other only through a stated API route.
- The Engine's versioned local HTTP API provides evidence.
- When the Portfolio API is built, the Assistant may request a named portfolio analysis through it. The Portfolio app sends the needed holdings to the Engine and returns the Engine's result.
- An application reaches another computer only through Investment Analysis Link. The link changes no route between applications.
- No application reads another's database or imports its code.
- A document in one application's repository may describe another application only as an external client of the API, with a link here. It does not plan that application's behaviour.
- Anything needed later lives in a repository, never only in a chat, a project file or a note.

## Assistant filters and saved portfolio analyses (2026-12-30)

On 2026-12-30, the project owner approved the revised Assistant plan. Two points change what this repository records about the Assistant.

- **Filters, sorts and counts.** The Assistant may filter, sort and count rows by one value that the user names. It shows the filter that it used. Every other number comes from the Engine or the Portfolio app. It gives no score or ranking of its own.
- **Portfolio data before the Portfolio API.** The Engine saves each portfolio analysis with the holdings that were sent for it. The Assistant may read the newest saved analysis through the Engine's API and answer questions about those holdings. It says the date of the analysis and that the holdings are a dated copy. This changes no rule about where holdings are stored.

