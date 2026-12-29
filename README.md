# Investment Analysis Suite

**To install the Engine and the Desktop app, get the suite installer from the [download page](https://peterpontbriand.github.io/investment-analysis-suite/).**

How the Investment Analysis applications divide the work, and the rules they are developed under. This repository holds the suite's documentation and, from the [suite installer plan](docs/plans/SUI_SUITE_INSTALLER_PLAN.md) on, the suite installer: the one program that a person downloads to install and update the Engine and the applications they choose.

The applications:

- [Investment Analysis Engine](https://github.com/PeterPontbriand/investment-analysis-engine): deterministic, point-in-time investment evidence, served through a versioned local HTTP API and a command line.
- [Investment Analysis Desktop](https://github.com/PeterPontbriand/investment-analysis-desktop): a desktop application for investors that shows the Engine's results and starts its actions.
- [Investment Analysis Assistant](docs/PRODUCT_BOUNDARIES.md#investment-analysis-assistant-iaa): a planned local assistant that answers plain-English questions from the Engine's evidence. Its code repository is private. The earlier planning documents and reference code stay in the public [investment-analysis-assistant](https://github.com/PeterPontbriand/investment-analysis-assistant) repository.
- [Investment Analysis Portfolio](docs/PRODUCT_BOUNDARIES.md#investment-analysis-portfolio): a planned application for holdings, valuation, performance tracking and rebalancing toward investor targets. Its repository is private.

Windows and Linux are supported. macOS on Apple silicon is a preview: an advisory automated check on a clean Mac tests it, and no person has tested each release on a Mac. The download page offers no build for Macs with an Intel processor.

Start with the [documentation index](docs/README.md). Releases follow [`RELEASING.md`](docs/RELEASING.md).

## Code signing policy

No installer is signed yet. The project plans to apply for free code signing from SignPath.io. The policy below states what will apply once the project has signed builds.

Free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org).

- **Authors, reviewers and approvers:** the project owner, [PeterPontbriand](https://github.com/PeterPontbriand). The project owner changes the source code, reviews each proposed change and approves each signing request. Each release needs a separate manual approval.
- **What is signed:** only the Windows setup program that the project's release workflow builds from this repository's source code. The signed files carry the product name "Investment Analysis Suite Installer" and one product version per build. macOS and Linux builds stay unsigned.
- **Accounts:** everyone with access to the signing service or to this repository uses multi-factor authentication.
- **Privacy:** the suite installer sends no information about you to other networked systems on its own. It downloads its list of available programs, and the programs themselves, from GitHub, and it talks to the Engine on the same computer.
- **Removal:** the Windows setup program includes an uninstaller.

## License

Apache License 2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE). The open/paid line for the applications is in the [direction record](docs/DIRECTION.md#licensing-and-the-openpaid-line-2026-12-09-project-owner).
