// Prepares a candidate run of the Acceptance workflow: the installer is a check build from a Package run, and the
// list of apps is a test list that is made and signed here with the test key (installer/test-catalogue). The check
// build trusts only that key, so a candidate never reaches a real user.
//
// Environment: RUNNER_OS, RUNNER_TEMP, GITHUB_ENV, GH_TOKEN and
//   PACKAGE_RUN      the number of a Package run of this repository (its check builds are the installer under test)
//   DESKTOP_TAG      the tag of the Desktop release to install; empty for the one the published list names
//   DESKTOP_VERSION  its version, when the tag is not a version such as v1.0.0-rc.3; empty to take it from the tag
//   ENGINE_VERSION   the Engine release to install, such as 1.0.0rc3; empty for the one the published list names
// It writes ACCEPT_INSTALLER_FILE, ACCEPT_DESKTOP_TAG and IAS_CATALOGUE_URL to the file that GITHUB_ENV names.

import { execFile } from 'node:child_process';
import { appendFileSync, mkdirSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { promisify } from 'node:util';

const run = promisify(execFile);
const env = process.env;
const PAGE = 'https://peterpontbriand.github.io/investment-analysis-suite/';
const target = { Windows: 'x86_64-pc-windows-msvc', Linux: 'x86_64-unknown-linux-gnu', macOS: 'aarch64-apple-darwin' }[env.RUNNER_OS];
const platform = { Windows: 'windows-x86_64', Linux: 'linux-x86_64', macOS: 'macos-aarch64' }[env.RUNNER_OS];
const extension = { Windows: '.exe', Linux: '.AppImage', macOS: '.dmg' }[env.RUNNER_OS];
const asset = {
  Windows: 'Investment-Analysis-Desktop-windows-x86_64-setup.exe',
  Linux: 'Investment-Analysis-Desktop-linux-x86_64.AppImage',
  macOS: 'Investment-Analysis-Desktop-macos-aarch64.app.tar.gz',
}[env.RUNNER_OS];

function fail(text) {
  console.error(`::error::${text}`);
  process.exit(1);
}

const folder = path.join(env.RUNNER_TEMP, 'candidate');
mkdirSync(folder, { recursive: true });

try {
  await run('gh', ['run', 'download', env.PACKAGE_RUN, '--repo', env.GITHUB_REPOSITORY, '--name', `check-build-${target}`, '--dir', folder]);
} catch (error) {
  fail(`Package run ${env.PACKAGE_RUN} has no artifact check-build-${target}. A Package run builds Windows and Linux on each push that changes the installer, and macOS only when started by hand with "full". ${String(error.stderr ?? error.message).slice(0, 300)}`);
}
const installer = readdirSync(folder).find((name) => name.endsWith(extension));
if (!installer) fail(`The artifact holds no ${extension} file.`);

const published = await (await fetch(`${PAGE}catalogue.json`)).json();
const engineProgram = published.programs.find((p) => p.id === 'engine');
const desktopProgram = published.programs.find((p) => p.id === 'desktop');
const engine = env.ENGINE_VERSION || engineProgram.version;
const tag = env.DESKTOP_TAG || /\/download\/([^/]+)\//.exec(desktopProgram.files[0].url)?.[1];
if (!tag) fail('The published list names no Desktop release, so give DESKTOP_TAG.');
const version = env.DESKTOP_VERSION || tag.replace(/^v/, '');
if (!/^\d+\.\d+\.\d+/.test(version)) fail(`"${tag}" is not a version tag. Give the version of the Desktop app as well, such as 1.0.0-rc.3.`);
const url = `https://github.com/PeterPontbriand/investment-analysis-desktop/releases/download/${tag}/${asset}`;

const catalogue = path.join(folder, 'catalogue.json');
const tools = path.resolve('installer', 'tools', 'catalogue');
await run('node', [path.join(tools, 'build.ts'), '--engine', engine, '--sequence', '900000', '--out', catalogue, '--app', `desktop|${version}|${desktopProgram.minimum_engine ?? ''}|${platform}||${url}`], { maxBuffer: 64 * 1024 * 1024 });
await run('node', [path.join(tools, 'sign.ts'), catalogue, path.resolve('installer', 'test-catalogue', 'test-signing-key.txt')]);

console.log(`Candidate: installer ${installer} from Package run ${env.PACKAGE_RUN}, Engine ${engine}, Desktop ${version} (${tag}).`);
appendFileSync(env.GITHUB_ENV, `ACCEPT_INSTALLER_FILE=${path.join(folder, installer)}\nACCEPT_DESKTOP_TAG=${tag}\nIAS_CATALOGUE_URL=${catalogue}\n`);
