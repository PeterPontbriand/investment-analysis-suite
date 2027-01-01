# Shared rules, version 4

These are the working rules the Investment Analysis applications follow in common. Version 4 adds the rules on header forms, filters and grouping (2027-01-01, project owner). Version 3 bases the screen conventions on Microsoft's published guidance and adds the rules on navigation, list options, form fields, form buttons, actions that are not possible now, the confirmation of a delete and other languages (2026-12-23, project owner). Version 2 added the screen conventions to version 1 (2026-12-23, project owner). Version 1 is the text of section 11 of the Engine's AGENTS.md as of commit [f2c38ae](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/AGENTS.md), unchanged apart from link targets. Each application keeps a working copy in its own repository, because an agent reads only its own checkout, and its copy opens with a line naming the version it follows. Rules that are particular to one application stay in that application's AGENTS.md.

The Desktop's AGENTS.md carries the same escalation table and PR rules in its own wording. Which differences are intended and which are drift is settled when the Desktop's copy gets its version line.

## No attribution

No AI or tool attribution appears anywhere in a repository or its GitHub text: no model-naming trailer, no "generated with" footer or badge, no vendor credit in commits, branch names, pull request text or issues.

## Approval gates

Require explicit user confirmation before:
- destructive file deletion;
- git reset/force-push;
- database migrations against user data;
- merging PRs, and opening a PR, except that in a spec-driven unit the implementer opens the unit's PR once the spec author's review is clean, because the owner's approval of the decision list covers it ([spec workflow](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/SPEC_WORKFLOW.md));
- structural repository changes not already authorized by the active implementation plan.

Dependabot pull requests are never merged: reapply the same version bump on a project branch, and Dependabot then closes its own pull request. Commits on `main` are authored by project contributors only.

### Escalation in a spec-driven unit

It applies to every unit handed off through a spec ([spec workflow](https://github.com/PeterPontbriand/investment-analysis-engine/blob/f2c38aefd8483ebf1d660270da6504f7e8f36967/docs/project/SPEC_WORKFLOW.md)). The implementer handles each situation as the table says; the roles are defined in the spec workflow.

| Situation | What the implementer does |
| :--- | :--- |
| A step's checks pass and only allowed files changed | Commits and goes on to the next step |
| A check fails because of an implementation mistake (a failing test, a lint, type or formatting error) | Fixes it within the allowed files and re-runs only what failed (§7). After three attempts at the same failure, stops and escalates to the spec author |
| The spec is ambiguous, misses a decision, or contradicts the code, its plan or another current document | Stops that step and escalates to the spec author, who corrects the spec before work continues. Never settles it in code |
| The work needs a file outside the spec's allowed files | Stops and escalates to the spec author (§4, implementation preservation), who may add the file to the spec |
| The work would change an architectural invariant, a financial formula or convention, provenance, or a persisted shape or the local HTTP API beyond what the spec names | Stops and escalates to the spec author, who takes it to the project owner |
| The work needs a new dependency, a `pyproject.toml` or `uv.lock` change, a migration against user data, or a step this section or §3 reserves for the project owner | Stops and escalates to the spec author, who takes it to the project owner |
| The work needs a GitHub action other than pushing the unit's branch, opening its pull request after a clean review, starting or cancelling a CI run on that branch, or filing an issue the flake rule calls for | Stops and escalates to the spec author, who takes it to the project owner |
| A run shows evidence for issue #116 | Stops and keeps the evidence (§10) |

An escalation names the table row, the step, and what was found. The spec author settles what the approved decisions already cover and records it in the spec, including spec corrections and added allowed files; a change to a decision, a stored format, a dependency, the API contract or a step that cannot be undone goes to the project owner.

### Commit and pull request titles

`main` is squash-merged, so a pull request's title is the first line of its commit. Titles follow Conventional Commits, as
`main` used them through #170: `type(scope): description (unit)`.

- `type` is one of `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `ci`, `build` or `perf`.
- `scope` is a short lowercase tag for the package or work stream, such as `swc`, `lay`, `ph` or `step-3.5`.
- `unit` is the plan's identifier, such as `3.5.1c`, when there is one.
- The description is lowercase, imperative or descriptive, with no trailing period.

Example: `feat(step-3.5): annual period fields and the depreciation evidence (3.5.1c)`. Commits on a branch may use any
wording, since they are squashed.

## Screen conventions

These rules apply to every screen of every application with a graphical interface. The base is Microsoft's published guidance for Windows apps, such as its pages on [dialogs](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/dialogs-and-flyouts/dialogs) and [navigation](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/navigationview), and its design system [Fluent 2](https://fluent2.microsoft.design/components/web/react/core/button/usage). Follow it where no rule below says otherwise. The rules below are the choices of the project owner, or points on which the guidance leaves a choice.

- **Navigation.** The main menu of an application that has one is a panel at the left side of the window. The panel holds the application name above the menu and marks the current screen. Each screen's name is its main heading, and a menu item is a noun.
- **Title.** The name above the menu has two lines: "Investment Analysis Suite" on one line, and below it the application, such as "Desktop", sized to the same width. Each line is its own message.
- **Menu order.** The screens of daily work stand at the top. Getting started, Help, Settings and About stand at the bottom of the panel, in that order, where an application has them. A switch for the whole application, such as Show popups, stands below a line under them.
- **About screen.** A larger application icon stands to the left of the title. A message such as a pre-release notice belongs on this screen, not in the menu.
- **Panels.** A panel's title stands inside the panel, at its top. Every About screen shows the Engine's version, API versions and SEC identity in a panel of its own.
- **Opening another application.** Every application has an **Open Suite Manager** button on its Settings screen. The Suite Manager has an **Open** button for each application that it lists, except the Engine.
- **Appearance.** Settings offers the system setting, Light and Dark. Each application keeps its own choice.
- **Sorting.** A sortable column's header is a button. A click sorts by that column, and a repeated click on the same header reverses the direction. The header shows the direction with an arrow and sets `aria-sort`. A form never holds a field for the sort column or the sort direction.
- **List options.** A switch that changes what a list shows, such as inactive accounts, is an icon button in the row of the screen's title. It does not take a row of its own. The button is highlighted and sets `aria-pressed` while the option is on.
- **Header forms.** A form that a person opens when needed, such as a filter, opens from a small icon button in the row of the screen's title. It slides down over the screen's content and slides back up when it closes. The content under it does not move. A form that a person opens when needed does not push the content down. A form that is a screen's main content stays on the screen. The button is a tooltip button with an accessible name, and it sets `aria-expanded`. The same button and Escape close the form. One header form is open at a time. A list of choices that apply at once also closes on a press outside it. A form with an action and Cancel does not, so that a stray press loses no typed values. Where the system asks for reduced motion, the form shows and hides without the slide.
- **Filters.** A filter is a header form with a check box for each choice. A cleared box removes that choice. The screen shows no separate button that removes a chosen filter. The filter button is highlighted while a choice is chosen.
- **Grouping.** A list that can be grouped has a button with the tooltip "Group by". It opens a header form with one radio button for each grouping. It is not a switch between two groupings, and its tooltip does not name the current one.
- **Form fields.** Fields that belong together share a row, in the order in which a person thinks of them. A field is as wide as what it holds, not as wide as its neighbours. No two fields of a form have the same name. A name says enough to need no text under the field: "Total paid, with fee" replaces a line that explains the amount. An explanation that is still needed shows from a help icon beside the name. A term that the Engine glossary defines keeps the word and the meaning of that entry. An optional field says so. A value that the user cannot change is text, not a dimmed field.
- **Form buttons.** A form ends with one row of buttons at its right side: the action first, then Cancel. The action's label is one verb that names it, such as Add, Save or Delete, not OK, and does not repeat the title of the form. Cancel leaves the form without saving: it empties and closes an add form, and it ends an edit. Other actions on the same item, such as Delete in an edit form, sit apart at the left side of the row.
- **Actions that are not possible now.** An action that depends on the state of an item stays visible when it is not possible. Its button is disabled and looks disabled, and a help icon beside it says why and what makes the action possible. The same text shows while the pointer is on the button.
- **Confirmation of a delete.** A delete that cannot be undone asks in a dialog over the page. The title is the question and names the item. The text says that the action cannot be undone. The red button repeats the action and its object, such as Delete account, not Confirm or Yes, and Cancel follows it. Cancel has the focus when the dialog opens.
- **Form actions.** An action on a form that needs no OK or Cancel button, such as clearing filters, is an icon button in the row of the form's title, beside the title. It does not take a row at the bottom of the form. The icon button has a tooltip and an accessible name. Actions that act on the form as a whole, such as Save, Cancel and Delete, stay in the usual row at the bottom of the form.
- **Other languages.** Every screen is ready for translation. A message is a whole sentence or a whole label: never build one from parts, and never put punctuation around a message in a template. A value inside a message stands on its own, as in "Edit transaction: {kind}, {date}", so its grammar never depends on the words beside it. Join a list with `Intl.ListFormat`. Styles use logical properties (`inline-start`, not `left`), and a label can grow to twice its English length without breaking a screen.
