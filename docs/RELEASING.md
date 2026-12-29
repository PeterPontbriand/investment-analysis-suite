# Releasing the suite installer and its catalogue

## At a glance

- **What this is:** the procedure for publishing a new catalogue and a new suite installer version. The decisions behind it are SR1 to SR14 in the [suite installer plan, Appendix C](plans/SUI_SUITE_INSTALLER_PLAN.md#appendix-c-sui3-decisions).
- **What it is not:** the procedure for an Engine or a Desktop app release. Each app releases in its own repository first. This procedure then lists the release in the catalogue.
- **Rules it follows:** the catalogue changes only through a pull request. Only the Catalogue workflow on `main` signs it. Only the project owner merges and pushes tags.

## Where things are

| What | Where |
| :--- | :--- |
| The catalogue, unsigned | [`catalogue/catalogue.json`](../catalogue/catalogue.json) |
| The download page | [`site/`](../site/index.html) |
| The public key that release builds trust | `installer/catalogue-release-key.txt` |
| The private key | the secret `CATALOGUE_SIGNING_KEY` of the GitHub environment `catalogue` (deployments from `main` only), and the project owner's password manager entry "Investment Analysis Suite catalogue signing key" |
| The published catalogue and its signature | `https://peterpontbriand.github.io/investment-analysis-suite/catalogue.json` and `catalogue.json.sig` |
| The download page, published | `https://peterpontbriand.github.io/investment-analysis-suite/` |
| The workflows | [`catalogue.yaml`](../.github/workflows/catalogue.yaml) (check, sign, publish) and [`release.yaml`](../.github/workflows/release.yaml) (suite installer release) |

## Change the catalogue

Do this after an Engine release, after a Desktop app release, and after a suite installer release. The catalogue lists only one version of each app, so `pnpm catalogue:build` always lists every app again.

1. On a new branch, from `installer/`, run `pnpm catalogue:build` with:
   - `--engine`: the Engine version, without `v`. The tool reads the Engine release's `SHA256SUMS` and downloads every file once.
   - `--sequence`: one more than the `sequence` in `catalogue/catalogue.json` on `main`.
   - `--out ../catalogue/catalogue.json`.
   - one `--app "<id>|<version>|<minimum engine>|<platform>||<https address>"` for each package of the Desktop app (`desktop`) and the suite installer (`suite`): one for each platform. The empty fifth field tells the tool to download the published file to take its checksum. The suite installer's minimum Engine is empty; the Desktop app's is the Engine version that it pins.
2. Run `pnpm catalogue:check ../catalogue/catalogue.json`. It downloads every listed file again and compares the checksums.
3. Commit only `catalogue/catalogue.json`, push the branch and open a pull request. The Catalogue workflow checks the format, the sequence and every file. When the catalogue changed, it also installs, updates and removes the real Engine on Ubuntu and Windows with a test-signed copy. macOS runs the installer checks in its own advisory workflow after the push to `main` that merges the change. No merge or release waits for it.
4. After the merge, the Catalogue workflow signs the catalogue, checks the signature with the public key in the code, publishes the catalogue, its signature and the download page in one GitHub Pages deploy, and then downloads the published catalogue and checks it again. GitHub Pages can serve the old catalogue for up to 10 minutes.

The Engine's release files include `docs-site-<version>.zip` from `0.2.0a17` on. `pnpm catalogue:build` lists it like every other file. After the merge, the Catalogue workflow publishes the pages under `/docs/` on the same Pages site, and a pull request that changes the catalogue also checks them (`scripts/docs_site.py`). A catalogue that lists an Engine release before `0.2.0a17` publishes no `/docs/` pages, so the download page's Documentation link and the installer's "Read the documentation" button lead nowhere until a catalogue lists a newer release.

Behind the cloud proxy, `pnpm catalogue:build` and `pnpm catalogue:check` need `NODE_USE_ENV_PROXY=1` and `NODE_EXTRA_CA_CERTS` set to the proxy's certificate bundle.

The suite installer packages for each platform are:

| Platform | File in the release |
| :--- | :--- |
| `windows-x86_64` | `Investment-Analysis-Suite-Installer-windows-x86_64-setup.exe` |
| `macos-aarch64` | `Investment-Analysis-Suite-Installer-macos-aarch64.app.tar.gz` |
| `linux-x86_64` | `Investment-Analysis-Suite-Installer-linux-x86_64.AppImage` |

Each address is `https://github.com/PeterPontbriand/investment-analysis-suite/releases/download/v<version>/<file>`. The `.dmg` files are for people who download the installer; the catalogue lists the `.app.tar.gz` files, which the installer uses to update itself.

## Release a new suite installer version

1. On a new branch, set the same version in `installer/src-tauri/tauri.conf.json`, `installer/src-tauri/Cargo.toml` (and `Cargo.lock`) and `installer/package.json`. Write the release text in `docs/releases/<version>.md`. Open a pull request.
2. Optional rehearsal: run the Release workflow by hand on the branch (Actions > Release > Run workflow). It builds every file as a workflow artifact and publishes nothing.
3. After the merge, the project owner tags `main` and pushes the tag: `git tag v<version>` and `git push origin v<version>`.
4. The Release workflow checks that the tag, the three version files, the release text and the public key file agree. It builds release builds for Windows and Linux, makes a draft release, attaches every file and `SHA256SUMS`, and then publishes the release as the latest release. It is never marked as a pre-release, because the download page points to the latest release. The macOS build (Apple silicon only; the project has no Intel Mac build) is a separate job, because GitHub sometimes gives no macOS runner for a long time. The release does not wait for it. When it passes, the `add-mac` job adds the macOS files and extends `SHA256SUMS`. When it fails or is cancelled, choose **Re-run failed jobs** on the run: only the macOS job and `add-mac` run again. If the workflow file changed since the tag, a re-run still uses the tag's own copy. Then run the Release workflow by hand (Actions > Release > Run workflow) with `attach_mac_to_tag` set to the tag. It builds only the macOS files and adds them to that release.
5. Change the catalogue (above) so that it lists the new version. Installed suite installers then offer the update.

The Windows installer is unsigned. SignPath Foundation declined the application on 2026-12-29 and the budget is USD 0, so no route is open (SR10). The project applies again when it shows the signals that SignPath Foundation asked for: community use, independent articles or discussions, and a sustained record of releases. No date is set. A signing route can require a code signing policy on the README and the download page. macOS builds carry only an ad-hoc signature (SR8).

## If the private key is lost or leaks

- **Lost from GitHub only:** take the key from the password manager entry and store it again with `gh secret set CATALOGUE_SIGNING_KEY --env catalogue --repo PeterPontbriand/investment-analysis-suite`.
- **Lost everywhere, or leaked:** every installed suite installer trusts only this key, so none of them can accept a catalogue signed with a new key. Make a new key with `installer/tools/catalogue/New-ReleaseKey.ps1` (after deleting the old secret and key file), release a new suite installer version, and tell every person to download the suite installer again from the download page. A leaked key can sign a catalogue, but a person's suite installer reads only the catalogue on this repository's GitHub Pages site over HTTPS.
