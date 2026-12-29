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

The Windows setup program and the other installers are not signed. SignPath Foundation declined the project's application for free signing on 2026-12-29, because the project does not yet have enough public visibility. The project has no budget for a paid certificate. Windows therefore shows "Windows protected your PC" when you first open the setup program. The [download page](https://peterpontbriand.github.io/investment-analysis-suite/) shows the two steps that open it. Download the installer only from that page, and compare its checksum with `SHA256SUMS` on the release when you want to check it.

The project will apply again when it shows the signals that SignPath Foundation asked for: community use, independent articles or discussions, and a sustained record of releases. No date is set. When a signing route exists, the project owner approves each signed release, and the same steps apply to the Desktop app. This section then becomes the code signing policy that the route requires.

## License

Apache License 2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE). The open/paid line for the applications is in the [direction record](docs/DIRECTION.md#licensing-and-the-openpaid-line-2026-12-09-project-owner).
