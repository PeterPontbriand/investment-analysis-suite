# Rules for contributors and agents

This repository holds the suite's documentation and the suite installer. The suite installer's code is in `installer/`; the code rules below apply to it.

- Describe each application by its job, what it must not do, and the route by which it reaches others. Do not plan an application's internal behaviour here; that belongs in its own repository. The suite installer is the exception: its plan is in `docs/plans/`.
- Keep dated rulings as records. A change to a ruling is a new dated record that names the one it replaces.
- Every relative link must resolve inside this repository. Links to other repositories are absolute GitHub URLs.
- Never add AI or tool attribution anywhere: no model-naming trailer, no "generated with" footer or badge, no vendor credit in commits, branch names, pull request text or issues.
- Write "project owner", never a person's name, in pull request text.
- Pull requests are squash-merged with titles in the form `type(scope): description`. The project owner opens and merges every pull request.

## Writing style

Write in STE-style: a plain style based on Simplified Technical English (ASD-STE100), without its controlled dictionary. These rules apply to documentation, plans, plan records, decision lists, pull request and issue texts, and messages to the project owner. They do not apply to code identifiers, API field names, command names, file paths or quoted error text, which stay exact.

- Keep each sentence short.
- Use the active voice.
- Give one action in each sentence.
- Use one term for one concept, and do not use synonyms for it. If a term is already defined, for example in the glossary, use that term.
- Explain a technical term where it first appears, or link to its definition.
- Keep every necessary condition, exception and statement of uncertainty. Do not delete them to make a text shorter.

## Interface text

Interface text is text that a user reads inside an application: screens, buttons, dialogs, status messages and error messages. The reader is a user who is not technical. Interface text follows this section instead of the STE-style bullets above. Quoted error text from other tools still stays exact.

- Write sentences that read naturally and stay concise. One sentence may list several actions, for example "install, update, or remove them". Do not split it only to give each sentence one action.
- Use the active voice. Use one term for one concept. Explain a technical term in plain words where it first appears.
- Do not repeat the same information in nearby text. Never call an app "this window" or "this copy".
- Capitalize the names of the suite apps. Use the full name ("Investment Analysis Engine") in titles and panel headings. Use the short name ("the Engine", "the Desktop app", "the installer") in running text.
- Write button labels with a capital on the first word only, and start each label with a verb: "Install", "Update installer", "Install adapter".
- Keep every necessary condition, exception and statement of uncertainty.

## Code rules (suite installer)

These rules apply to everything under `installer/` and `.github/workflows/`.

- The suite installer is a Tauri application. The Rust side does every download, check and install step. The screen only shows state and sends the person's choices; it gets no network or file permission.
- The Engine's install procedure stays in the Engine repository. The suite installer downloads the Engine's `install_engine.py` from the release that the catalogue names and runs it. Never copy the script or its logic here.
- The adapter's setup uses only the adapter's own `--json` commands (`ian-mcp setup`, `status` and `data-use`), run through the stable shim in the runtime folder's `bin` folder. The suite installer never builds the lines for an AI app itself: it takes the adapter's `host_entry`. It changes the settings file of an AI app only by adding or replacing its own entry, keeps a copy of the old file, and refuses a file that is not valid JSON.
- Every downloaded file is checked against the SHA-256 in the signed catalogue before it is used. A catalogue whose signature fails, or whose `sequence` is lower than the highest one accepted, is refused.
- A test key signs the test catalogue. Its private key is in `installer/test-catalogue/` and is for tests only. Never use it for a real catalogue.
- The real catalogue key's private half exists only as the secret `CATALOGUE_SIGNING_KEY` of the GitHub environment `catalogue` and in the project owner's password manager. Never write it to the repository, a log or a file in a workflow's output. Only the Catalogue workflow on `main` signs a real catalogue ([`RELEASING.md`](docs/RELEASING.md)).
- Never add a dependency, or change a pinned version in `installer/package.json`, `installer/pnpm-lock.yaml`, `installer/src-tauri/Cargo.toml`, `installer/src-tauri/Cargo.lock` or `installer/src-tauri/uv-pin.json`, without the project owner's approval.
- Every text that a person reads is in `installer/src/locales/en.json`. Templates hold no bare strings.
- Before a push, run `pnpm uv:fetch` once and then `pnpm gate` in `installer/`. The gate runs ESLint, Prettier, `vue-tsc`, Vitest, the screen build, `cargo fmt`, `cargo clippy` (also with the `test-catalogue` feature) and `cargo test`. Code that differs by system is checked only by CI on that system, so read the Windows and macOS results before you report a change as complete.
- CI runs the gate and a real install of the Engine on Ubuntu and Windows for every pull request that changes `installer/` or a workflow. macOS is a preview platform, so its check is advisory: the separate `macOS (advisory)` workflow runs the gate and the real install after a push to `main` that changes the installer, the catalogue or a workflow, and by hand. It is not a required check and never holds a merge or a release. It cancels itself when GitHub gives no macOS runner within 20 minutes, and a macOS failure that really ran opens or updates one `macos-advisory` issue. Do not wait for it or re-run it. The Acceptance workflow runs macOS only when its `with_macos` input is set. The real install also runs by hand: `cargo test -- --ignored a_real` in `installer/src-tauri`.
