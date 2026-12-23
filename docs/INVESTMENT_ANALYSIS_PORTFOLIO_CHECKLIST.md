# Investment Analysis Portfolio setup checklist

Use this checklist to track Suite updates and repository setup for Investment Analysis Portfolio (`investment-analysis-portfolio`). The repository exists and is private (see [Direction](DIRECTION.md#investment-analysis-portfolio-repository-created-2026-12-23)). This checklist records accepted decisions and pending work. The [Investment Analysis Assistant](https://github.com/PeterPontbriand/investment-analysis-assistant) is an example of an early planning repository. Reuse only the parts that fit Investment Analysis Portfolio.

## Accepted working scope

- **Application:** Investment Analysis Portfolio. Repository: `investment-analysis-portfolio`.
- **Job, limits and route:** See [Product boundaries](PRODUCT_BOUNDARIES.md#investment-analysis-portfolio) and [Direction](DIRECTION.md#assistant-requests-portfolio-analysis-2026-12-15).

### Data ownership (accepted)

- **Portfolio app:** Owns the investor's holdings and transactions, plus the classifications, targets and preferences it uses to organize those holdings.
- **Engine:** Owns its user databases, Analysis Runs and calculated evidence. It receives holdings only as request input when an analysis needs them.
- **Assistant:** Owns its Answer Records. It has no direct access to the Portfolio app's store.
- **Storage boundary:** Each application uses its own store. An application does not read another application's database.
- **Open question:** Decide whether an Engine Analysis Run retains the holdings used as its input when the first such analysis is specified.

### Suite separation (accepted)

- **Other applications:** [Product boundaries](PRODUCT_BOUNDARIES.md) gives the job, limits and route of each other application.
- **Desktop:** Its role as the Portfolio app's interface remains undecided.
- **Open candidates:** Suitability checks and wash-sale or superficial-loss windows are not part of the accepted core scope.

### Engine API requirements (accepted)

- **Route:** Use the Engine's versioned local HTTP API. Do not read its database or import its code.
- **Scopes:** The scope names come from [Users, clients and scopes](https://github.com/PeterPontbriand/investment-analysis-engine/blob/main/docs/user/API.md#users-clients-and-scopes) in the Engine's user guide. Request `read` for GET operations and saved-run reads. Request `analyze` for instrument analyses, lookups and future portfolio analyses. Do not request `edit`, `admin` or `engine_admin` unless an approved feature needs them.
- **API dependencies:** Name the required API operations and Engine feature names in the Portfolio plan. The current API does not document the portfolio-level look-through, concentration or drift operations named in the Suite boundary.
- **Minimum Engine version:** Set the minimum in the Portfolio plan when the required API operations and features have a planned release. Check the required feature names from `GET /v1/info` at runtime.

### Provider data and models (accepted)

- The accepted core scope does not use a model.
- The Portfolio app does not pass provider data to a model in its initial scope.
- A later model feature needs a separate decision that applies the relevant provider terms before it sends provider data to a model.

### Work order (accepted)

- Create the Portfolio repository when its own application plan is needed and before implementation work starts.
- Until then, keep accepted cross-app decisions and open questions in the Suite repository.
- The Portfolio app remains unscheduled. Its implementation has no place yet in the Engine, Desktop and Assistant release order.
- The current release order for the Engine, Desktop and Assistant does not change.

### Document ownership (accepted)

- The Suite keeps the app's job, limits and route in Product Boundaries.
- The Suite keeps the dated 2026-11-24 ruling as a historical record.
- The Portfolio plan records detailed work and open questions in the new repository and links to the Suite rulings.
- Move the interface and saved-run questions out of the Suite's open-questions list after the new plan records them.

## Settle the application

- [x] Write the proposed application name and repository name.
- [x] State the application's job, what it must not do, and how it reaches the other applications.
- [x] Compare its job with the Engine, Desktop, Assistant, Evaluator and MCP adapter.
- [x] Resolve overlap with an existing or planned application.
- [x] State which application owns each item of data and each stored result.
- [x] State the route and initial Engine client scopes.
- [x] Defer the exact minimum version until the required API operations and features have a planned release.
- [x] Set the initial scope to no model use. Apply provider terms before any later feature passes provider data to a model.
- [x] Record the approved name and repository in a new dated section of [Direction](DIRECTION.md).
- [x] Name the earlier dated records whose no-name and no-repository statements this updates.
- [x] Record the new application's job, limits and route in [Product boundaries](PRODUCT_BOUNDARIES.md).
- [x] Keep the Portfolio app unscheduled. Create its repository when its own plan is needed and before implementation. The current release order does not change.
- [x] Keep the application's internal behaviour and work plan in its own repository.

## Update the Suite

- [x] Update the application list in [Direction](DIRECTION.md) through a dated record.
- [x] Add the application to the [Suite README](../README.md) after its role is approved.
- [x] Add this checklist to the [documentation index](README.md).
- [x] Use absolute GitHub links for other repositories.
- [x] Check that each relative link resolves inside this repository.

## Create and populate the repository

Create this repository when the Portfolio app's own plan is needed and before implementation starts.

- [x] Choose the repository's visibility and create it under the project owner's account.
- [x] Record how the Suite's licensing ruling applies to this application.
- [ ] Choose the application's code license before adding new code.
- [x] Add the required license and copyright notice for the material in the repository.
- [ ] Publish the contributor license agreement before accepting code pull requests.
- [x] Add an `AGENTS.md` with the application-specific rules and the applicable Suite rules.
- [x] Add a `README.md` that states the application's job, status and Suite link.
- [x] Add `docs/PLAN.md` for the application's own decisions, sequence, open questions and first work.
- [x] Record the source and license of any inherited or copied material.
- [x] Mark reference material that is not part of a build.
- [x] Keep other applications' internal plans out of this repository.
- [x] Keep the initial population within the approved scope and release order.

## Review the result

- [ ] Check the Suite documents against the repository rules and the approved decisions.
- [ ] Check all relative links in the Suite repository.
- [ ] Check that the new repository links to the Suite and describes only its own plan.
- [ ] Confirm that no new code is public before the license is chosen.
- [ ] Confirm that no AI or tool attribution appears in files or GitHub text.
