# Product boundaries

> Moved from the Investment Analysis Engine repository on 2026-12-06. Source: `docs/project/MASTER_PLAN.md` at commit [f2c38ae](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/MASTER_PLAN.md). This is section 2.5 of the Master Plan, with its decision records of 2026-11-01 and 2026-11-24. The source text was copied unchanged when it moved. The Suite changed the application table to four subsections and changed "The engine is this repository" on 2026-12-08. It added the Suite installer subsection on 2026-12-13. On 2026-12-15, it added the Assistant subsection and named Investment Analysis Portfolio and its Assistant route. On 2026-12-23, it updated the Assistant subsection with the private repository and the direct API route. On 2026-12-26, it added the Evaluator planning notes. On 2026-12-30, it added the Link subsection and the Engine's use of the link, and the Assistant's read of the portfolio snapshot. Relative links were rewritten to point at that commit, so they show the source as it was when this text was moved.

The rows and sections below that say "future" describe applications that do not exist yet. Section "Future MCP adapter" and the "Open question" are the project owner's open items as of the date above; later rulings are in the [direction record](DIRECTION.md).

Separate applications divide the work. Each does one job and talks to the others only through a stated route. The next seven subsections give the job, the limits and the route of each application. The engine is built in its own repository; the Investment Analysis Desktop is built in its own repository, and the others are only planned.

### Investment Analysis Engine (IAN)

- **Job:** Compute deterministic, point-in-time evidence for an instrument. Keep the evidence as Analysis Runs. Let an investor filter on it.
- **Must not:**
  - Generate trading signals or orders.
  - Simulate portfolios or backtests.
  - Keep an investor's holdings or transactions.
  - Score its own predictions.
  - Show an investor any outcome that it is later measured against.
  - Design, weight or validate its own composite scores or rankings.
- IAN implements published, fully specified methods exactly as specified, such as the nine tests of the Piotroski F-Score. It makes no claim that they predict anything.
- **Route to the others:** IAN serves the versioned [local HTTP API](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/milestones/v0.2/api/API_CONTRACT_AND_SLICE_PLAN.md). It calls no other application, except that an Engine that uses an Engine host reaches it through the local [Investment Analysis Link](#investment-analysis-link).

### Investment Analysis Desktop (IAD)

- **Job:** It is the desktop application that an investor uses. It finds the installed engine, shows the engine's results side by side, and starts the engine's actions. It never installs or updates the engine; the suite installer does.
- **Must not:** Calculate anything. Read the engine's database. Import the engine's Python code. Merge the results of several strategies into one score.
- **Route to the others:** IAD reads and acts only through the engine's local HTTP API.

### Suite Manager

- **Job:** It is the one program that a person downloads. It installs or updates the engine first, then installs, updates or removes the applications that the person chooses. It stays installed so that it can update them later. It shows whether the engine runs, and starts, stops and restarts it.
- **Name:** Investment Analysis Suite Manager, earlier the suite installer. Later it also holds the controls of Investment Analysis Link ([record](DIRECTION.md#the-suite-manager-and-the-engine-controls-2026-12-30-project-owner)).
- **Must not:** Create or erase a database. Register as an engine client. Install an older engine than the installed one.
- **Database update:** It updates an existing database to the form that a newer engine needs, only when the person chooses it, through the engine's command line, which makes a backup first ([Direction](DIRECTION.md#the-suite-manager-updates-the-saved-data-2027-01-02-project-owner)). Other applications send the person to the Suite Manager for this.
- **Route to the others:** It runs the engine's own install script and installs each application's release package. It checks every download against a signed catalogue. It reads the engine only through the engine's command line and `GET /v1/info`.

### Investment Analysis Assistant (IAA)

- **Job:** Answer plain-English questions from Engine evidence. Later, do multi-step work.
- **Must not:** Calculate a number. State a number that does not come from Engine evidence. Read another application's database.
- **What is not a calculation:** It may filter, sort and count rows by one value that the user names, such as a beta above a limit. It shows the filter that it used. Sorting by one named value is not a ranking of quality, so it still declines "which is best" ([Direction](DIRECTION.md#assistant-filters-and-saved-portfolio-analyses-2026-12-30)).
- **Route to the others:** It reads Engine evidence through the Engine's versioned local HTTP API, called directly and not through the MCP adapter. It is a separate desktop application with a command-line program, in its own private repository ([Direction](DIRECTION.md#investment-analysis-assistant-repository-created-2026-12-23)). Until the Portfolio API is built, it reads the holdings of saved portfolio analyses from the Engine, as a dated copy. Through the Portfolio API it may read a snapshot of the portfolio ([Direction](DIRECTION.md#assistant-reads-the-portfolio-snapshot-2026-12-30-project-owner)) and may request named portfolio analyses. For an analysis, the Portfolio app sends the required holdings to the Engine and returns the Engine's result.

### Investment Analysis Link

- **Job:** Connect the computers of one user on their local network. Pair them, encrypt the connection, find them and pass messages between applications.
- **Must not:** Calculate or analyze anything. Store or log the content that it passes. Hold user data or a model. Open an application to a paired computer without that application's own consent step. Listen on the internet.
- **Route to the others:** Applications reach the link on their own computer only. Links on paired computers talk to each other over an encrypted connection ([Direction](DIRECTION.md#investment-analysis-link-2026-12-30-project-owner)).

### Future predictive evaluator

- **Job:** Test whether a stated predictive claim about the engine's evidence held up over time. This includes the composite scores, rankings and screens that the project would design or validate itself.
- **Must not:** Change the calculation of a strategy. Feed its results back into the engine's investor views. Let the engine see the outcomes that it scores.
- **Route to the others:** The evaluator requests results from the engine's local HTTP API only, as of past dates.

### Investment Analysis Portfolio

- **Job:**
  - Keep an investor's holdings and transactions.
  - Value the holdings and track their performance.
  - Organize the holdings, for example with classifications and targets.
  - Rebalance toward targets that the investor states.
- **Must not:** Compute the evidence of an instrument itself, because it asks the engine. Recommend trades or place orders. Read the engine's database or import its code.
- **Route to the others:** It requests evidence from the engine's local HTTP API. When an analysis needs holdings, it passes them as request input. Its local API lets an application that the user connects, such as the Assistant, read a snapshot of the portfolio. The API will also accept named portfolio-analysis requests from the Assistant. For such a request it will read only the required holdings from its own store. It will send them to the Engine and return the Engine's result. See [Investment Analysis Portfolio](#investment-analysis-portfolio).

The Investment Analysis Desktop is the GUI application recorded in [API plan A.1](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/milestones/v0.2/api/API_CONTRACT_AND_SLICE_PLAN.md#a1-a-separate-gui-application-over-a-local-api-2026-10-30). The engine may also serve current descriptive details of a company, such as its description and website, labelled as not evidence; no analysis, run, strategy or filter reads them ([API plan A.28](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/milestones/v0.2/api/API_CONTRACT_AND_SLICE_PLAN.md#a28-company-details-of-a-ticker-2026-11-29)).

## Interfaces and separate computers

Approved by the project owner on 2026-11-22.

1. **Every interface offers every function.** Every function the engine offers a user is available through both the command line and the versioned local HTTP API, so a person, or an agent acting for them, can use the command line, the desktop application or the API interchangeably. The [local HTTP API rules](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/ARCHITECTURE.md#local-http-api-rules)' "one front door" applies it to the API. `ian serve` itself is the named exception.
2. **No new same-computer assumption.** Every new interaction between the desktop application and the engine goes through the API. None goes through environment variables, files or command-line calls, apart from starting `ian serve`. Today the desktop application starts `ian serve` itself and reads its port and token from standard output, and the engine accepts only local connections with a per-launch token and no TLS. Those are deliberate local-only choices; serving another computer is a separate future work package, not a change made in passing.
3. **The engine controls its storage.** No document or output names a storage path that a client is expected to act on, so a future database other than SQLite keeps every interface working. The sample workspace ([API.20](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/milestones/v0.2/api/API_CONTRACT_AND_SLICE_PLAN.md#api20--sample-workspace)) is the first feature built this way.

## Future predictive evaluator

The evaluator is a planned future application. It is unscheduled and has no repository yet. Three rules bind it:

1. Its only input from IAN is the versioned local HTTP API: no database reads and no Python imports.
2. It requests results as of a past date and holds later outcomes itself, so IAN never sees the outcomes it is scored on.
3. Its results never flow back into IAN's investor views.

### Future predictive evaluator: starting principles

These move to the evaluator's own repository when it gets one.

- Calculations stay with each IAN strategy; the evaluator tests predictive claims without changing calculation semantics.
- Negative and inconclusive results are valid outcomes.
- Baselines and measures are chosen to fit the hypothesis; there is no universal benchmark or single success statistic.
- Each hypothesis's test period is reserved before its first run, and every run is recorded in an append-only log.
- Historical results depend on point-in-time data quality, including delisted companies; survivorship-biased universes are reported as a limitation.
- A model-generated hypothesis is tested only on data after that model's training cutoff.

### Future predictive evaluator: planning notes

Recorded on 2026-12-26. Read these notes when the Evaluator's first plan is written. They are reference material, not decisions. They move to the evaluator's own repository when it gets one.

**Reference: the basket backtest in gs-quant.** [gs-quant](https://github.com/goldmansachs/gs-quant) is Goldman Sachs' open-source Python library (Apache-2.0). Its function [`backtest_basket`](https://github.com/goldmansachs/gs-quant/blob/3c41af62822a5aea08e9ccb6c6fa04306d3ee165/gs_quant/timeseries/backtesting.py) is a short example of a basket backtest with weights, trading costs, and daily, weekly or monthly rebalancing. It runs without a Goldman Sachs account.

Limits found in that function:

- It charges no cost for the first purchase. Costs start at the first rebalance.
- It keeps only the dates that every price series has. When one series ends early, for example after a delisting, the whole result ends there. The evaluator must handle delisted companies, so it cannot copy this behaviour.

Reasons not to make gs-quant a dependency:

- A clean install added almost 50 packages and used about 300 MB.
- Its data and pricing services need credentials that Goldman Sachs gives to institutional clients. Some calculations need them too, for example `sharpe_ratio`.

Questions for the Evaluator's first plan:

- Does the evaluator need a portfolio simulation, or only a comparison of each claim with its later outcome?
- If it needs a simulation, does it use its own small calculation or a library? A library must meet the [dependency rule](DIRECTION.md#licensing-and-the-openpaid-line-2026-12-09-project-owner).
- How does it treat the first purchase cost, a delisted company, and dates on which only some instruments have a price?
- Are the larger backtest engines in gs-quant (`gs_quant/backtests`) useful as a reference? The review of 2026-12-26 did not test them.

## Investment Analysis Portfolio

Investment Analysis Portfolio is a planned application. Its private repository, [`investment-analysis-portfolio`](https://github.com/PeterPontbriand/investment-analysis-portfolio), exists and holds its plan. It is a separate desktop application ([Direction](DIRECTION.md#investment-analysis-portfolio-repository-created-2026-12-23)). Three rules bind it:

1. Its only route into IAN is the versioned local HTTP API: no database reads and no Python imports.
2. Holdings stay with it. IAN keeps no record of an investor's holdings or transactions. It receives holdings only as input to a request, for evidence that depends on them, such as look-through aggregation or concentration.
3. Its local API lets the Assistant read a snapshot of the portfolio. The API will also accept named portfolio-analysis requests from the Assistant. It will send the required holdings to IAN and return IAN's result. The Assistant does not read the Portfolio app's database or calculate numbers.

Open questions, each decided when the work that needs it starts:

- **Holdings in saved runs.** Whether a saved Analysis Run of evidence computed from holdings keeps those holdings as its input. Decided when the first such analysis is specified.
- **Assistant requests.** The API operations and documents for named portfolio-analysis requests. The Portfolio plan decides them ([Direction](DIRECTION.md#assistant-reads-the-portfolio-snapshot-2026-12-30-project-owner)).

## Future MCP adapter

An MCP (Model Context Protocol) adapter would let an assistant the investor already uses call the engine. It is planned for after v1.0, is unscheduled, and is recorded in the [deferred delivery-surfaces record](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/milestones/v0.2/deferred/DEFERRED_STANDARD_DELIVERY_SURFACES.md). Three rules bind it:

1. Its only route into IAN is the versioned local HTTP API, started and authenticated as any client starts `ian serve`: no database reads, no Python imports and no route through the orchestrator's tool dispatcher.
2. Each tool it offers is one API operation, with that operation's inputs, documents and reason codes. It adds no calculation, ranking or wording of its own.
3. It offers reads freely. An operation that changes stored data or starts a refresh runs only after the assistant's host confirms it with the investor.

Until it is built, changes to the API follow the [local HTTP API rules](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/ARCHITECTURE.md#local-http-api-rules), which keep the adapter a thin layer.

## Open question: where LLM orchestration lives

Do LLM orchestration, v0.3 ASK and v1.0 autonomy stay in IAN, or move to a separate assistant application over the same API? This is to be decided before v0.3 starts. No code or plan moves now. A [future MCP adapter](#future-mcp-adapter) would let an outside assistant do this orchestration over the same API; that bears on the answer but does not settle it.

## Decision record: product boundaries (2026-11-01)

Approved by the project owner on 2026-11-01.

- IAN stays a point-in-time evidence and filter provider ([design principle 18](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/MASTER_PLAN.md#3-core-design-principles)). It does not produce signals, portfolios or backtests, and does not score its own predictions. It does not design, weight or validate its own composite scores or rankings. IAN implements published, fully specified methods, such as the Piotroski F-Score's nine tests, exactly as specified, and makes no claim that they predict anything.
- Predictive testing belongs to a separate future evaluator that reaches IAN only through the local HTTP API. The forecast ledger (v0.3 FL.1 and its scoring) and Step 4.3's composite screens, universe screening and cross-sectional ranking, where the project would design or validate them itself, moved to that evaluator's scope. Published, fully specified screens stay in IAN.
- Per-instrument risk measures stay in IAN as ordinary deterministic analyses (Step 4.3).
- Direct-analysis and run endpoints accept an optional `as_of` and echo the effective value, matching `--as-of` on the CLI (API.3 and API.4).
- No new plan document was created: this section is the record.

## Decision record: portfolio application (2026-11-24)

Approved by the project owner on 2026-11-24.

- Portfolios belong in a separate [future portfolio application](#investment-analysis-portfolio), not in IAN. Keeping holdings and transactions, valuing them and tracking performance are bookkeeping, not point-in-time evidence, and IAN does not simulate portfolios. The application had no name yet. The project owner named it on 2026-12-15; see [Direction](DIRECTION.md#investment-analysis-portfolio-named-2026-12-15).
- IAN computes portfolio-level evidence only from holdings supplied with a request: look-through aggregation, issuer concentration and drift against targets the request supplies, and sector-level measures only from a classification the request supplies. IAN chooses no classification scheme ([API plan A.13](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/milestones/v0.2/api/API_CONTRACT_AND_SLICE_PLAN.md#a13-instrument-profiles-2026-11-20), I9).
- Wash-sale and superficial-loss windows, and suitability checks, are portfolio-application candidates, not engine scope. The first is bookkeeping on the investor's own trades; the second would apply judgements the project designs itself ([design principle 16](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/MASTER_PLAN.md#3-core-design-principles)).
- Discovery across a universe of instruments (a market scan) is a candidate for a future loop outside IAN, applying the filters an investor states to IAN's evidence for each instrument. Screens and rankings the project would design or validate itself stay with the future predictive evaluator ([decision record of 2026-11-01](#decision-record-product-boundaries-2026-11-01)).
- No new plan document was created: this section is the record.

