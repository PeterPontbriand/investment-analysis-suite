# Product boundaries

> Moved from the Investment Analysis Engine repository on 2026-12-06. Source: `docs/project/MASTER_PLAN.md` at commit [f2c38ae](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/MASTER_PLAN.md). This is section 2.5 of the Master Plan, with its decision records of 2026-11-01 and 2026-11-24, kept word for word except that "The engine is this repository" now reads "The engine is built in its own repository". Relative links were rewritten to point at that commit, so they show the source as it was when this text was moved.

The rows and sections below that say "future" describe applications that do not exist yet. Section "Future MCP adapter" and the "Open question" are the project owner's open items as of the date above; later rulings are in the [direction record](DIRECTION.md).

Separate applications divide the work. Each does one job and talks to the others only through a stated route. The engine is built in its own repository; the Investment Analysis Desktop is built in its own repository, and the others are only planned.

| Application | Its job | What it must not do | How it talks to the others |
| :--- | :--- | :--- | :--- |
| **Investment Analysis Engine (IAN)** | Compute deterministic, point-in-time evidence for an instrument, keep it as Analysis Runs, and let an investor filter on it | Generate trading signals or orders; simulate portfolios or backtests; keep an investor's holdings or transactions; score its own predictions; show an investor any outcome it is later measured against; design, weight or validate its own composite scores or rankings. IAN implements published, fully specified methods, such as the Piotroski F-Score's nine tests, exactly as specified, and makes no claim that they predict anything | Serves the versioned [local HTTP API](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/milestones/v0.2/api/API_CONTRACT_AND_SLICE_PLAN.md). Calls no other application |
| **Investment Analysis Desktop (IAD)** | The desktop application an investor uses: installs the engine, shows its results side by side, and starts its actions | Calculate anything; read the engine's database; import its Python code; merge several strategies' results into one score | Reads and acts only through the engine's local HTTP API |
| **Future predictive evaluator** | Test whether a stated predictive claim about the engine's evidence held up over time, including the composite scores, rankings and screens that the project would design or validate itself | Change a strategy's calculation; feed its results back into the engine's investor views; let the engine see the outcomes it scores | Requests results from the engine's local HTTP API only, as of past dates |
| **Future portfolio application** | Keep an investor's holdings and transactions, value them, track their performance, organize them (classifications, targets) and rebalance toward targets the investor states | Compute an instrument's evidence itself (it asks the engine); recommend trades or place orders; read the engine's database or import its code | Requests evidence from the engine's local HTTP API, passing holdings as request input when an analysis needs them. See [Future portfolio application](#future-portfolio-application) |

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

## Future portfolio application

The portfolio application is a planned future application. It is unscheduled, has no repository and has no name yet. Two rules bind it:

1. Its only route into IAN is the versioned local HTTP API: no database reads and no Python imports.
2. Holdings stay with it. IAN keeps no record of an investor's holdings or transactions. It receives holdings only as input to a request, for evidence that depends on them, such as look-through aggregation or concentration.

Open questions, each decided when the work that needs it starts:

- **Its user interface.** The Investment Analysis Desktop extended to cover it, or a separate GUI application. Both remain options until that decision is taken.
- **Holdings in saved runs.** Whether a saved Analysis Run of evidence computed from holdings keeps those holdings as its input. Decided when the first such analysis is specified.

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

- Portfolios belong in a separate [future portfolio application](#future-portfolio-application), not in IAN. Keeping holdings and transactions, valuing them and tracking performance are bookkeeping, not point-in-time evidence, and IAN does not simulate portfolios. The application has no name yet.
- IAN computes portfolio-level evidence only from holdings supplied with a request: look-through aggregation, issuer concentration and drift against targets the request supplies, and sector-level measures only from a classification the request supplies. IAN chooses no classification scheme ([API plan A.13](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/milestones/v0.2/api/API_CONTRACT_AND_SLICE_PLAN.md#a13-instrument-profiles-2026-11-20), I9).
- Wash-sale and superficial-loss windows, and suitability checks, are portfolio-application candidates, not engine scope. The first is bookkeeping on the investor's own trades; the second would apply judgements the project designs itself ([design principle 16](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/MASTER_PLAN.md#3-core-design-principles)).
- Discovery across a universe of instruments (a market scan) is a candidate for a future loop outside IAN, applying the filters an investor states to IAN's evidence for each instrument. Screens and rankings the project would design or validate itself stay with the future predictive evaluator ([decision record of 2026-11-01](#decision-record-product-boundaries-2026-11-01)).
- No new plan document was created: this section is the record.

