# Rules for contributors and agents

This repository holds the suite's documentation and the suite installer. Until the suite installer's first unit adds code rules here, it holds documentation only.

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
