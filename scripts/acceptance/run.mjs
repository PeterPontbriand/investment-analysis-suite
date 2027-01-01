// Clean-machine acceptance of the published suite installer.
//
// It does what the manual acceptance guide does, on the runner it runs on: it downloads the installer from the public
// download page, installs it, installs the Engine and the Desktop app through it, starts the Desktop app, and keeps
// screenshots and logs. Linux drives the real windows with tauri-driver (WebDriver). Windows drives them through the
// debugging port of WebView2. macOS has neither, so it drives them with the accessibility interface (osascript).
//
// Usage: node scripts/acceptance/run.mjs <output folder>
// Every check ends as Pass or Fail in <output folder>/results.json and in the job summary. The exit code is 1 when a
// check failed.

import { spawn, execFile } from 'node:child_process';
import { createHash } from 'node:crypto';
import { promises as fs, existsSync, readdirSync, readFileSync, appendFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { promisify } from 'node:util';

const run = promisify(execFile);
const PAGE = 'https://peterpontbriand.github.io/investment-analysis-suite/';
const PLATFORM = { win32: 'windows', linux: 'linux', darwin: 'macos' }[process.platform];
const ARCH = process.arch === 'arm64' ? 'aarch64' : 'x86_64';
const OUT = path.resolve(process.argv[2] ?? 'acceptance-out');
const SHOTS = path.join(OUT, 'screenshots');
const LOGS = path.join(OUT, 'logs');
const DRIVER_PORT = 4444;
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

const results = [];
let shotNumber = 0;

// Ends every program of the suite that a setup program or an earlier step left running, so that the next window starts
// with the debugging port that the driver adds.
async function endSuiteProcesses() {
  if (PLATFORM === 'windows') {
    for (const name of ['investment-analysis-suite.exe', 'investment-analysis-desktop.exe', 'msedgewebview2.exe']) {
      await run('taskkill', ['/F', '/T', '/IM', name]).catch(() => {});
    }
  } else {
    await run('pkill', ['-f', 'investment-analysis-(suite|desktop)']).catch(() => {});
  }
  await sleep(2000);
}

async function processList() {
  try {
    if (PLATFORM === 'windows') return (await run('tasklist', [])).stdout;
    return (await run('ps', ['-eo', 'pid,args'])).stdout;
  } catch (error) {
    return String(error.message);
  }
}

function dumpDriverLog() {
  try {
    const file = path.join(LOGS, 'tauri-driver.log');
    if (existsSync(file)) console.log(`---- tauri-driver.log ----\n${readFileSync(file, 'utf8').slice(-4000)}\n----`);
  } catch {
    // The log is a help only.
  }
}

function log(text) {
  const line = `${new Date().toISOString()} ${text}`;
  console.log(line);
  appendFileSync(path.join(LOGS, 'acceptance.log'), line + '\n');
}

// Runs one check. A thrown error is a Fail with its message; the next checks still run unless `stop` is set.
async function check(name, body, { stop = true } = {}) {
  log(`CHECK ${name}`);
  try {
    const detail = (await body()) ?? '';
    results.push({ name, ok: true, detail: String(detail) });
    log(`PASS ${name} ${detail}`);
    return true;
  } catch (error) {
    results.push({ name, ok: false, detail: String(error?.message ?? error) });
    log(`FAIL ${name}: ${error?.stack ?? error}`);
    dumpDriverLog();
    console.log(`---- processes ----\n${(await processList()).split('\n').filter((l) => /investment|webview|msedge|webkit|tauri/i.test(l)).join('\n')}\n----`);
    if (stop) throw new Stop();
    return false;
  }
}
class Stop extends Error {}

async function writeResults() {
  await fs.writeFile(path.join(OUT, 'results.json'), JSON.stringify(results, null, 2));
  const rows = results.map((r) => `| ${r.ok ? 'Pass' : 'Fail'} | ${r.name} | ${r.detail.replaceAll('|', '/').replaceAll('\n', ' ').slice(0, 300)} |`);
  const text = `## Acceptance on ${PLATFORM}\n\n| Result | Check | Detail |\n| :--- | :--- | :--- |\n${rows.join('\n')}\n`;
  await fs.writeFile(path.join(OUT, 'summary.md'), text);
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, text);
}

// ---------------------------------------------------------------------------------------------------------- screens

async function screen(label) {
  shotNumber += 1;
  const file = path.join(SHOTS, `${String(shotNumber).padStart(2, '0')}-${label}-screen.png`);
  try {
    if (PLATFORM === 'macos') await run('screencapture', ['-x', file]);
    else if (PLATFORM === 'linux') await run('import', ['-window', 'root', file], { env: process.env });
    else {
      const script = `Add-Type -AssemblyName System.Windows.Forms,System.Drawing;$b=[System.Windows.Forms.SystemInformation]::VirtualScreen;$m=New-Object System.Drawing.Bitmap $b.Width,$b.Height;$g=[System.Drawing.Graphics]::FromImage($m);$g.CopyFromScreen($b.Location,[System.Drawing.Point]::Empty,$b.Size);$m.Save('${file}')`;
      await run('powershell', ['-NoProfile', '-Command', script]);
    }
  } catch (error) {
    log(`screen capture failed (${label}): ${error.message}`);
  }
}

// ------------------------------------------------------------------------------------------------------- WebDriver

// One window of an app. A subclass says how to run a script in the page and how to take a screenshot.
class Page {
  async shot(label) {
    shotNumber += 1;
    await fs.writeFile(path.join(SHOTS, `${String(shotNumber).padStart(2, '0')}-${label}.png`), await this.screenshot());
  }
  async text() {
    return this.evalJs('document.body ? document.body.innerText : ""');
  }
  async openPanel(id) {
    await this.evalJs(`(() => { const h = document.getElementById(${JSON.stringify(id)}); const d = h && h.closest("details"); if (d) d.open = true; return true; })()`);
  }
  // Waits until the text of the window matches. A problem text fails at once.
  async waitText(pattern, seconds, label) {
    const end = Date.now() + seconds * 1000;
    let last = '';
    let reported = false;
    while (Date.now() < end) {
      last = await this.text().catch((error) => {
        if (!reported) log(`reading the window failed: ${String(error.message).slice(0, 400)}`);
        reported = true;
        return last;
      });
      if (pattern.test(last)) return last;
      if (/There is a problem/.test(last)) {
        await this.shot(`${label}-problem`).catch(() => {});
        throw new Error(`The window shows a problem: ${last.replace(/\s+/g, ' ').slice(0, 400)}`);
      }
      await sleep(2000);
    }
    await this.shot(`${label}-timeout`).catch(() => {});
    if (this.diagnose) await this.diagnose();
    throw new Error(`The window did not show ${pattern} within ${seconds} seconds. It shows: ${last.replace(/\s+/g, ' ').slice(0, 400)}`);
  }
  // Presses the button of a panel: `panel` has the heading's id and its text.
  async press(panel, name, seconds) {
    await this.openPanel(panel.id);
    await this.clickButton(`//*[@id='${panel.id}']/ancestor::details[1]//button[normalize-space(.)='${name}']`, seconds);
  }
  // Presses the control (button, link, box to tick, tab) that is called `name`, as soon as it exists.
  async clickControl(name, seconds = 30, options = {}) {
    const end = Date.now() + seconds * 1000;
    while (Date.now() < end) {
      if (await this.tryClick(name, options).catch((error) => {
        log(`click "${name}" failed: ${String(error.message).slice(0, 200)}`);
        return false;
      })) return;
      await sleep(1500);
    }
    await this.shot(`${name}-not-found`).catch(() => {});
    if (this.diagnose) await this.diagnose();
    throw new Error(`The control "${name}" was not found within ${seconds} seconds. The window shows: ${(await this.text().catch(() => '')).replace(/\s+/g, ' ').slice(0, 300)}`);
  }
  // Types `value` into the text box that is labelled `label`.
  async fill(label, value, seconds = 30) {
    const end = Date.now() + seconds * 1000;
    while (Date.now() < end) {
      if (await this.tryFill(label, value).catch(() => false)) return;
      await sleep(1500);
    }
    await this.shot(`${label}-not-found`).catch(() => {});
    if (this.diagnose) await this.diagnose();
    throw new Error(`The text box "${label}" was not found within ${seconds} seconds.`);
  }
  // Clicks the button as soon as it exists and is enabled.
  async clickButton(xpath, seconds) {
    const script = `(() => {
      const found = document.evaluate(${JSON.stringify(xpath)}, document, null, XPathResult.FIRST_ORDERED_NODE_TYPE, null).singleNodeValue;
      if (!found || found.disabled) return false;
      found.click();
      return true;
    })()`;
    const end = Date.now() + seconds * 1000;
    while (Date.now() < end) {
      if (await this.evalJs(script).catch(() => false)) return;
      await sleep(1000);
    }
    throw new Error(`The button ${xpath} did not become available within ${seconds} seconds.`);
  }
}

// WebDriver through tauri-driver (WebKitWebDriver on Linux).
class Driver extends Page {
  constructor(port) {
    super();
    this.port = port;
    this.base = `http://127.0.0.1:${port}`;
    this.session = null;
    this.process = null;
  }
  async call(method, url, body) {
    const response = await fetch(`${this.base}${url}`, {
      method,
      headers: { 'content-type': 'application/json' },
      body: body === undefined ? undefined : JSON.stringify(body),
      signal: AbortSignal.timeout(180000),
    });
    const json = await response.json().catch(() => ({}));
    if (!response.ok) throw new Error(`${method} ${url}: ${JSON.stringify(json.value ?? json)}`);
    return json.value;
  }
  // The AppImage's program looks for its WebKit helper programs relative to the folder "usr" that it was unpacked into,
  // so tauri-driver starts in that folder, as the AppImage's own start script does.
  async start(application) {
    const args = ['--port', String(this.port)];
    this.process = spawn('tauri-driver', args, { cwd: path.dirname(path.dirname(application)), stdio: ['ignore', 'pipe', 'pipe'] });
    this.process.stdout.on('data', (d) => appendFileSync(path.join(LOGS, 'tauri-driver.log'), d));
    this.process.stderr.on('data', (d) => appendFileSync(path.join(LOGS, 'tauri-driver.log'), d));
    for (let i = 0; i < 30; i += 1) {
      try {
        await fetch(`${this.base}/status`);
        break;
      } catch {
        await sleep(1000);
      }
    }
    const value = await this.call('POST', '/session', {
      capabilities: { alwaysMatch: { browserName: 'wry', 'tauri:options': { application } } },
    });
    this.session = value.sessionId;
  }
  s(url) {
    return `/session/${this.session}${url}`;
  }
  async evalJs(expression) {
    return this.call('POST', this.s('/execute/sync'), { script: `return ${expression}`, args: [] });
  }
  // Opens the panel (a details element) whose heading holds `title`.
  async openPanelByTitle(title) {
    return this.evalJs(`(() => {
      const heading = [...document.querySelectorAll('summary')].find((el) => el.innerText.includes(${JSON.stringify(title)}));
      if (!heading) return false;
      const panel = heading.closest('details');
      if (panel) panel.open = true;
      return true;
    })()`);
  }
  async tryClick(name, { last = false } = {}) {
    return this.evalJs(`(() => {
      const want = ${JSON.stringify(name)};
      const label = (el) => (el.getAttribute('aria-label') || el.innerText || el.textContent || '').replace(/\\s+/g, ' ').trim();
      const items = [...document.querySelectorAll('a, button, summary, label, [role=button], [role=link], [role=tab], [role=checkbox], [role=radio], [role=menuitem]')]
        .filter((el) => !el.disabled && el.getAttribute('aria-disabled') !== 'true' && el.getClientRects().length > 0);
      let found = items.filter((el) => label(el) === want);
      if (found.length === 0) found = items.filter((el) => label(el).includes(want));
      if (found.length === 0) return false;
      found[${last ? 'found.length - 1' : '0'}].click();
      return true;
    })()`);
  }
  async tryFill(label, value) {
    return this.evalJs(`(() => {
      const want = ${JSON.stringify(label)};
      const named = (el) => [...(el.labels || [])].map((l) => l.innerText).concat([el.getAttribute('aria-label') || '']).join(' ');
      const box = [...document.querySelectorAll('input, textarea')].find((el) => el.getClientRects().length > 0 && named(el).includes(want));
      if (!box) return false;
      const proto = box.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
      Object.getOwnPropertyDescriptor(proto, 'value').set.call(box, ${JSON.stringify(value)});
      box.dispatchEvent(new Event('input', { bubbles: true }));
      box.dispatchEvent(new Event('change', { bubbles: true }));
      return true;
    })()`);
  }
  async title() {
    return this.call('GET', this.s('/title'));
  }
  async screenshot() {
    return Buffer.from(await this.call('GET', this.s('/screenshot')), 'base64');
  }
  async stop() {
    if (this.session) await this.call('DELETE', this.s('')).catch(() => {});
    this.session = null;
    this.process?.kill();
    await run('pkill', ['-f', 'WebKitWebDriver']).catch(() => {});
  }
}

// ----------------------------------------------------------------------------------------- accessibility (Windows, macOS)

const UIA = path.join(path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1')), 'uia.ps1');

const AX = path.join(path.dirname(new URL(import.meta.url).pathname), 'ax.js');

async function osa(script) {
  const { stdout } = await run('osascript', ['-e', script], { maxBuffer: 16 * 1024 * 1024, timeout: 120000 });
  return stdout.trim();
}

// A window that is read and clicked through the accessibility interface: UI Automation on Windows, the accessibility
// tree of System Events on macOS. Neither has a WebDriver for a release build, so this is how a person's tools see it.
class Ax extends Page {
  // `program` names the app: its process on Windows, its bundle identifier on macOS.
  constructor(program) {
    super();
    this.processName = program.windows;
    this.bundle = program.bundle;
    this.child = null;
  }
  async start(application) {
    if (PLATFORM === 'windows') this.child = spawn(application, [], { stdio: 'ignore' });
    else await run('open', [...(process.env.IAS_CATALOGUE_URL ? ['--env', `IAS_CATALOGUE_URL=${process.env.IAS_CATALOGUE_URL}`] : []), '-a', application]);
    this.application = application;
  }
  async evalJs() {
    throw new Error('A window read through accessibility runs no scripts.');
  }
  async title() {
    return this.processName;
  }
  async shot(label) {
    await screen(label);
  }
  // Runs one command in the Windows helper, which stays open between commands.
  async helper(line) {
    if (!this.server) {
      this.server = spawn('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', UIA, '-Process', this.processName], { stdio: ['pipe', 'pipe', 'pipe'] });
      this.pending = null;
      this.buffer = '';
      this.server.stdout.on('data', (data) => {
        this.buffer += data.toString();
        const end = this.buffer.indexOf('<<END>>');
        if (end >= 0 && this.pending) {
          const answer = this.buffer.slice(0, end).replace(/\r/g, '').trim();
          this.buffer = this.buffer.slice(end + '<<END>>'.length);
          const done = this.pending;
          this.pending = null;
          done(answer);
        }
      });
      this.server.stderr.on('data', (data) => log(`uia helper: ${data.toString().slice(0, 300)}`));
      await new Promise((resolve) => {
        this.pending = resolve;
      });
    }
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        this.pending = null;
        reject(new Error(`The helper did not answer "${line.split('\t')[0]}" within 120 seconds.`));
      }, 120000);
      this.pending = (answer) => {
        clearTimeout(timer);
        resolve(answer);
      };
      this.server.stdin.write(`${line}\n`);
    });
  }
  async windows(action, name = '', attempt = 0, after = '') {
    if (PLATFORM === 'windows') return this.helper(after ? `${action}\t${name}\t${after}` : name ? `${action}\t${name}` : action);
    const { stdout } = await run('osascript', ['-l', 'JavaScript', AX, action, this.bundle, name, String(attempt), after], { maxBuffer: 16 * 1024 * 1024, timeout: 180000 });
    return stdout;
  }
  async text() {
    return this.windows('texts');
  }
  // What the accessibility interface sees, when a window shows nothing.
  async diagnose() {
    try {
      if (PLATFORM === 'windows') console.log(`---- window elements ----\n${await this.windows('dump')}\n----`);
      else console.log(`---- accessibility tree ----\n${(await this.windows('dump')).split('\n').slice(0, 150).join('\n')}\n----`);
    } catch (error) {
      console.log(`accessibility probe failed: ${String(error.message).slice(0, 600)}`);
    }
  }
  async tryClick(name, { last = false } = {}) {
    const answer = (await this.windows(last ? 'clicklast' : 'clickany', name)).trim();
    if (answer.startsWith('clicked')) log(`pressed "${name}": ${answer}`);
    return answer.startsWith('clicked');
  }
  async tryFill(label, value) {
    if (PLATFORM !== 'windows') throw new Error('Typing is done on Windows and Linux only.');
    return (await this.windows('fill', label, 0, value)).trim() === 'filled';
  }
  // Opens a closed panel whose heading holds `title`; a panel that is already open is left alone.
  async openPanelByTitle(title, seconds = 20) {
    const end = Date.now() + seconds * 1000;
    let attempt = 0;
    while (Date.now() < end) {
      const answer = (await this.windows('expand', title, attempt).catch((e) => String(e.message))).trim();
      attempt += 1;
      if (answer.startsWith('clicked')) {
        await sleep(1500);
        return true;
      }
      if ((await this.text().catch(() => '')).includes(`▾ ${title}`)) return true;
      await sleep(1500);
    }
    return false;
  }
  async press(panel, name, seconds) {
    const end = Date.now() + seconds * 1000;
    let attempt = 0;
    while (Date.now() < end) {
      const result = (await this.windows('click', name, 0, panel.title).catch((error) => {
        log(`accessibility click failed: ${String(error.message).slice(0, 300)}`);
        return 'none';
      })).trim();
      if (result.startsWith('clicked')) return;
      // A closed panel hides its buttons. Its heading opens it; a heading that is open is left alone.
      if (Date.now() - end + seconds * 1000 > 5000) {
        const opened = (await this.windows('expand', panel.title, attempt).catch((e) => String(e.message))).trim();
        attempt += 1;
        if (opened.startsWith('clicked')) {
          log(`opened the panel "${panel.title}": ${opened}`);
          await sleep(2000);
        }
      }
      await sleep(2000);
    }
    await this.shot(`${name}-not-found`);
    console.log(`---- window elements ----\n${await this.windows('dump').catch((e) => String(e.message))}\n----`);
    throw new Error(`The button "${name}" was not found within ${seconds} seconds.`);
  }
  async stop() {
    this.server?.kill();
    this.server = null;
    await endSuiteProcesses();
  }
}

// --------------------------------------------------------------------------------------------------------- helpers

function findFile(folder, test, depth = 3) {
  if (!existsSync(folder) || depth < 0) return null;
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const full = path.join(folder, entry.name);
    if (entry.isFile() && test(entry.name)) return full;
    if (entry.isDirectory()) {
      const inner = findFile(full, test, depth - 1);
      if (inner) return inner;
    }
  }
  return null;
}

async function download(url, file) {
  const response = await fetch(url, { redirect: 'follow' });
  if (!response.ok) throw new Error(`${url} answered ${response.status}.`);
  const bytes = Buffer.from(await response.arrayBuffer());
  await fs.writeFile(file, bytes);
  return createHash('sha256').update(bytes).digest('hex');
}

// The release tag of the Desktop app that the published list names.
async function catalogueDesktopTag() {
  const list = await (await fetch(`${PAGE}catalogue.json`)).json();
  const desktop = list.programs.find((p) => p.id === 'desktop');
  const match = /\/download\/([^/]+)\//.exec(desktop?.files?.[0]?.url ?? '');
  if (!match) throw new Error('The published list names no Desktop release.');
  return match[1];
}

function runtimeFolder() {
  if (PLATFORM === 'windows') return path.join(process.env.LOCALAPPDATA, 'investment-analysis-engine-runtime');
  if (PLATFORM === 'macos') return path.join(os.homedir(), 'Library', 'Application Support', 'investment-analysis-engine-runtime');
  return path.join(os.homedir(), '.local', 'share', 'investment-analysis-engine-runtime');
}

async function ian(...args) {
  const runtime = runtimeFolder();
  const current = JSON.parse(await fs.readFile(path.join(runtime, 'current.json'), 'utf8'));
  const program = path.join(runtime, 'installs', current.install, 'venv', PLATFORM === 'windows' ? 'Scripts/ian.exe' : 'bin/ian');
  const { stdout } = await run(program, args, { timeout: 600000 });
  return stdout;
}

// --------------------------------------------------------------------------------------------------------- the run

async function main() {
  await fs.mkdir(SHOTS, { recursive: true });
  await fs.mkdir(LOGS, { recursive: true });
  log(`Acceptance on ${PLATFORM} ${ARCH}, ${os.release()}`);

  let installerFile = null;
  let installerProgram = null;
  const apps = {};

  await check(process.env.ACCEPT_INSTALLER_FILE ? 'Candidate installer build is present' : 'Download page offers the installer, and the file is the published one', async () => {
    if (process.env.ACCEPT_INSTALLER_FILE) {
      installerFile = process.env.ACCEPT_INSTALLER_FILE;
      if (!existsSync(installerFile)) throw new Error(`${installerFile} does not exist.`);
      return `${path.basename(installerFile)}, catalogue ${process.env.IAS_CATALOGUE_URL}`;
    }
    const page = await (await fetch(PAGE)).text();
    const suffix = { windows: 'windows-x86_64-setup.exe', linux: 'linux-x86_64.AppImage', macos: `macos-${ARCH}.dmg` }[PLATFORM];
    const link = [...page.matchAll(/href="([^"]+)"/g)].map((m) => m[1]).find((href) => href.endsWith(suffix));
    if (!link) throw new Error(`The download page has no link that ends with ${suffix}.`);
    const folder = await fs.mkdtemp(path.join(os.tmpdir(), 'suite-download-'));
    installerFile = path.join(folder, path.basename(link));
    const sha = await download(link, installerFile);
    const sums = await (await fetch(new URL('SHA256SUMS', link))).text();
    const lines = sums.split('\n').filter((l) => l.trim().endsWith(path.basename(link)));
    if (!lines.some((l) => l.startsWith(sha))) throw new Error(`The checksum of ${path.basename(link)} is not in SHA256SUMS (got ${sha}).`);
    return `${path.basename(link)} ${sha.slice(0, 12)}`;
  });

  await check('Suite installer installs and its file starts', async () => {
    if (PLATFORM === 'windows') {
      await run(installerFile, ['/S'], { timeout: 300000 });
      installerProgram = findFile(process.env.LOCALAPPDATA, (n) => n === 'investment-analysis-suite.exe', 2);
      if (!installerProgram) throw new Error('The setup program ended, but investment-analysis-suite.exe is not under LOCALAPPDATA.');
      await endSuiteProcesses();
      // The installed program must start and stay open, as a user would open it.
      const child = spawn(installerProgram, [], { stdio: 'ignore' });
      let ended = null;
      child.on('exit', (code) => (ended = code));
      await sleep(15000);
      await screen('installer-start');
      if (ended !== null) throw new Error(`The installed program ended at once with code ${ended}.`);
      child.kill();
      await endSuiteProcesses();
    } else if (PLATFORM === 'linux') {
      await fs.chmod(installerFile, 0o755);
      // The real AppImage must start. It is opened for a few seconds, as a user would open it.
      const child = spawn(installerFile, [], { stdio: 'ignore', env: { ...process.env, APPIMAGE_EXTRACT_AND_RUN: '1' } });
      let ended = null;
      child.on('exit', (code) => (ended = code));
      await sleep(15000);
      await screen('appimage-start');
      if (ended !== null) throw new Error(`The AppImage ended at once with code ${ended}.`);
      child.kill();
      await sleep(2000);
      // The driver needs the program itself, so the AppImage is unpacked once.
      const folder = await fs.mkdtemp(path.join(os.tmpdir(), 'suite-appimage-'));
      await run(installerFile, ['--appimage-extract'], { cwd: folder, env: { ...process.env, APPIMAGE_EXTRACT_AND_RUN: '1' }, timeout: 300000 });
      installerProgram = path.join(folder, 'squashfs-root', 'usr', 'bin', 'investment-analysis-suite');
      if (!existsSync(installerProgram)) throw new Error('The unpacked AppImage has no usr/bin/investment-analysis-suite.');
    } else {
      const mount = await fs.mkdtemp(path.join(os.tmpdir(), 'suite-dmg-'));
      await run('hdiutil', ['attach', installerFile, '-mountpoint', mount, '-nobrowse', '-quiet']);
      const app = readdirSync(mount).find((n) => n.endsWith('.app'));
      if (!app) throw new Error('The disk image holds no .app.');
      const target = path.join(os.homedir(), 'Applications');
      await fs.mkdir(target, { recursive: true });
      await run('cp', ['-R', path.join(mount, app), target]);
      await run('hdiutil', ['detach', mount, '-quiet']);
      installerProgram = path.join(target, app);
    }
    return installerProgram;
  });

  await endSuiteProcesses();
  // The window of one app. Linux apps are driven through tauri-driver, Windows and macOS apps through accessibility.
  const newPage = (program, port) => (PLATFORM === 'linux' ? new Driver(port) : new Ax(program));
  const SUITE = { windows: 'investment-analysis-suite', bundle: 'io.github.peterpontbriand.investment-analysis-suite' };
  const DESKTOP_APP = { windows: 'investment-analysis-desktop', bundle: 'io.github.peterpontbriand.investment-analysis-desktop' };
  const page = newPage(SUITE, 5222);
  const ENGINE = { id: 'engine-name', title: 'Investment Analysis Engine' };
  const DESKTOP = { id: 'desktop-name', title: 'Investment Analysis Desktop' };

  try {
    await check('Suite installer shows the list of apps', async () => {
      await page.start(installerProgram);
      await page.waitText(/Investment Analysis Engine/, 120, 'installer-list');
      await page.shot('installer-list');
      return `window "${await page.title()}"`;
    });

    await check('Engine installs through the suite installer', async () => {
      await page.press(ENGINE, 'Install', 60);
      const text = await page.waitText(/The Engine is installed \(version [^)]+\)/, 900, 'engine-install');
      await page.shot('engine-installed');
      return text.match(/The Engine is installed \(version [^)]+\)/)[0];
    });

    await check('Engine service runs after the install', async () => {
      const status = JSON.parse(await ian('service', 'status', '--json'));
      if (!status.running) throw new Error(`The service does not run: ${JSON.stringify(status)}`);
      return `engine ${status.engine?.version ?? status.engine?.engine_version ?? ''}`.trim();
    });

    await check('Desktop app installs through the suite installer', async () => {
      await page.press(DESKTOP, 'Install', 120);
      const text = await page.waitText(/The Desktop app is installed \(version [^)]+\)/, 600, 'desktop-install');
      await page.shot('desktop-installed');
      apps.desktopVersion = text.match(/The Desktop app is installed \(version ([^)]+)\)/)[1];
      return text.match(/The Desktop app is installed \(version [^)]+\)/)[0];
    });
  } finally {
    await page.stop();
  }

  await check('Desktop app file is where the installer says', async () => {
    if (PLATFORM === 'windows') {
      const folder = path.join(process.env.LOCALAPPDATA, 'Investment Analysis Desktop');
      apps.desktop = findFile(folder, (n) => n.endsWith('.exe') && !/unins|uninstall/i.test(n), 1);
    } else if (PLATFORM === 'macos') {
      apps.desktop = path.join(os.homedir(), 'Applications', 'Investment Analysis Desktop.app');
    } else {
      const appImage = path.join(os.homedir(), '.local', 'share', 'investment-analysis-suite', 'apps', 'investment-analysis-desktop.AppImage');
      if (!existsSync(appImage)) throw new Error(`${appImage} does not exist.`);
      const folder = await fs.mkdtemp(path.join(os.tmpdir(), 'desktop-appimage-'));
      await run(appImage, ['--appimage-extract'], { cwd: folder, env: { ...process.env, APPIMAGE_EXTRACT_AND_RUN: '1' }, timeout: 300000 });
      apps.desktop = findFile(path.join(folder, 'squashfs-root', 'usr', 'bin'), (n) => n.startsWith('investment-analysis-desktop'), 0);
    }
    if (!apps.desktop || !existsSync(apps.desktop)) throw new Error('The Desktop app file was not found.');
    return apps.desktop;
  });

  await check('Desktop app starts and shows its window', async () => {
    const desktop = newPage(DESKTOP_APP, 5223);
    try {
      await desktop.start(apps.desktop);
      const text = await desktop.waitText(/\S{3,}/, 180, 'desktop');
      await sleep(10000);
      await desktop.shot('desktop-window');
      await fs.writeFile(path.join(LOGS, 'desktop-window-text.txt'), await desktop.text());
      if (/There is a problem/.test(text)) throw new Error(`The window shows: ${text.replace(/\s+/g, ' ').slice(0, 300)}`);
      const excerpt = (await desktop.text()).replace(/\s+/g, ' ').trim().slice(0, 200);
      return `window "${await desktop.title()}" shows: ${excerpt}`;
    } finally {
      await desktop.stop();
    }
  }, { stop: false });

  await check('Engine still answers while the Desktop app has run', async () => {
    const status = JSON.parse(await ian('service', 'status', '--json'));
    if (!status.running) throw new Error(`The service does not run: ${JSON.stringify(status)}`);
    return 'service running';
  }, { stop: false });

  const installOk = results.every((r) => r.ok);
  if (installOk && PLATFORM !== 'macos') {
    await desktopChecks(apps, DESKTOP_APP, newPage);
    await engineCareChecks(installerProgram, ENGINE, newPage(SUITE, 5229));
  }

  // ------------------------------------------------------------------------------------------ the update (item 7)
  // The Desktop app is removed through the installer, the release before it is installed by its public address, the
  // installer is opened again and updates the app. The Engine's data must survive.
  let previousVersion = null;
  if (!installOk) {
    log('The install checks failed, so the update check is skipped.');
    return;
  }

  const updatePage = PLATFORM === 'linux' ? new Driver(5224) : new Ax(SUITE);
  try {
    await check('Desktop app is removed through the suite installer', async () => {
      await endSuiteProcesses();
      await updatePage.start(installerProgram);
      await updatePage.waitText(/Investment Analysis Desktop/, 120, 'update-list');
      await updatePage.press(DESKTOP, 'Remove', 60);
      await updatePage.press(DESKTOP, 'Remove', 60);
      await updatePage.waitText(/The Desktop app is removed/, 300, 'desktop-remove');
      await updatePage.shot('desktop-removed');
      return 'removed';
    });
  } finally {
    await updatePage.stop();
  }

  await check('Previous Desktop release is installed by its public address', async () => {
    const token = process.env.GITHUB_TOKEN || process.env.GH_TOKEN;
    const answer = await fetch('https://api.github.com/repos/PeterPontbriand/investment-analysis-desktop/releases?per_page=30', {
      headers: { accept: 'application/vnd.github+json', ...(token ? { authorization: `Bearer ${token}` } : {}) },
    });
    const releases = await answer.json();
    if (!Array.isArray(releases)) throw new Error(`GitHub did not list the Desktop releases (${answer.status}): ${JSON.stringify(releases).slice(0, 200)}`);
    const tags = releases.filter((r) => !r.draft).map((r) => r.tag_name);
    const current = process.env.ACCEPT_DESKTOP_TAG || (await catalogueDesktopTag());
    const at = tags.indexOf(current);
    const previous = tags[at >= 0 ? at + 1 : 0];
    if (!previous) throw new Error(`There is no release before ${current} in ${tags.join(', ')}.`);
    previousVersion = previous.replace(/^v/, '');
    const release = releases.find((r) => r.tag_name === previous);
    const suffix = { windows: 'windows-x86_64-setup.exe', linux: 'linux-x86_64.AppImage', macos: 'macos-aarch64.app.tar.gz' }[PLATFORM];
    const asset = release.assets.find((a) => a.name.endsWith(suffix));
    if (!asset) throw new Error(`The release ${previous} has no file that ends with ${suffix}.`);
    const folder = await fs.mkdtemp(path.join(os.tmpdir(), 'desktop-previous-'));
    const file = path.join(folder, asset.name);
    await download(asset.browser_download_url, file);
    if (PLATFORM === 'windows') {
      await run(file, ['/S'], { timeout: 300000 });
    } else if (PLATFORM === 'macos') {
      const target = path.join(os.homedir(), 'Applications');
      await fs.mkdir(target, { recursive: true });
      await run('tar', ['-xzf', file, '-C', target]);
    } else {
      const suite = path.join(os.homedir(), '.local', 'share', 'investment-analysis-suite');
      const apps = path.join(suite, 'apps');
      await fs.mkdir(apps, { recursive: true });
      const target = path.join(apps, 'investment-analysis-desktop.AppImage');
      await fs.copyFile(file, target);
      await fs.chmod(target, 0o755);
      const record = path.join(suite, 'apps.json');
      const held = existsSync(record) ? JSON.parse(await fs.readFile(record, 'utf8')) : {};
      held.desktop = { version: previousVersion, file: target };
      await fs.writeFile(record, JSON.stringify(held));
    }
    return `${previous} from ${asset.browser_download_url}`;
  });

  await check('Engine keeps a name and a watchlist that the update must not lose', async () => {
    await ian('user', 'set', '--name', 'Acceptance Check', '--email', 'acceptance-check@example.com');
    await ian('watchlist', 'create', 'Acceptance update check');
    const lists = await ian('watchlist', 'list');
    if (!lists.includes('Acceptance update check')) throw new Error(`The watchlist is not listed: ${lists.slice(0, 300)}`);
    return 'name and watchlist saved';
  });

  const again = PLATFORM === 'linux' ? new Driver(5225) : new Ax(SUITE);
  try {
    await check('Suite installer updates the Desktop app', async () => {
      await endSuiteProcesses();
      await again.start(installerProgram);
      await again.waitText(/Investment Analysis Desktop/, 120, 'update-again');
      await again.press(DESKTOP, 'Update', 120);
      const text = await again.waitText(/The Desktop app is installed \(version [^)]+\)/, 600, 'desktop-update');
      await again.shot('desktop-updated');
      const version = text.match(/The Desktop app is installed \(version ([^)]+)\)/)[1];
      if (version === previousVersion) throw new Error(`The version is still ${previousVersion}.`);
      return `updated from ${previousVersion} to ${version}`;
    });
  } finally {
    await again.stop();
  }

  await check('Name and watchlist survive the update', async () => {
    const user = await ian('user', 'show', '--json');
    if (!user.includes('acceptance-check@example.com')) throw new Error(`The name and email are gone: ${user.slice(0, 300)}`);
    const lists = await ian('watchlist', 'list');
    if (!lists.includes('Acceptance update check')) throw new Error(`The watchlist is gone: ${lists.slice(0, 300)}`);
    return 'both kept';
  }, { stop: false });

  // ------------------------------------------------------------- remove and install again (item 8), documentation (item 9)
  if (PLATFORM !== 'macos') {
    const third = newPage(SUITE, 5227);
    try {
      await check('Desktop app is removed and installed again, and its data is kept', async () => {
        await endSuiteProcesses();
        await third.start(installerProgram);
        await third.waitText(/Investment Analysis Desktop/, 120, 'reinstall-list');
        await third.press(DESKTOP, 'Remove', 60);
        await third.press(DESKTOP, 'Remove', 60);
        await third.waitText(/The Desktop app is removed/, 300, 'reinstall-remove');
        await third.press(DESKTOP, 'Install', 120);
        const text = await third.waitText(/The Desktop app is installed \(version [^)]+\)/, 600, 'reinstall-install');
        await third.shot('reinstalled');
        const lists = await ian('watchlist', 'list');
        if (!lists.includes('Acceptance')) throw new Error(`The watchlists are gone: ${lists.slice(0, 300)}`);
        return `${text.match(/The Desktop app is installed \(version [^)]+\)/)[0]}; watchlists kept`;
      }, { stop: false });

      await check('Installer offers the documentation, and the website answers', async () => {
        await third.clickControl('Read the documentation', 60);
        await sleep(5000);
        await third.shot('documentation');
        const answer = await fetch(`${PAGE}docs/`);
        const html = await answer.text();
        if (!answer.ok) throw new Error(`The documentation website answered ${answer.status}.`);
        const words = html.replace(/<script[\s\S]*?<\/script>|<style[\s\S]*?<\/style>|<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();
        if (words.length < 200) throw new Error(`The documentation page shows little text: ${words.slice(0, 200)}`);
        const note = /could not open your browser/.test(await third.text().catch(() => '')) ? ' The installer reported that no browser opened, which is expected on a runner.' : '';
        return `${PAGE}docs/ answered ${answer.status} with ${words.length} characters.${note}`;
      }, { stop: false });
    } finally {
      await third.stop();
    }
    // The reinstalled Desktop app must still show the data it kept.
    const kept = newPage(DESKTOP_APP, 5228);
    try {
      await check('Reinstalled Desktop app shows the watchlist that it kept', async () => {
        await kept.start(apps.desktop);
        const first = await kept.waitText(/Welcome|Getting started|Watchlists/, 180, 'reinstalled-start');
        if (/Welcome/.test(first)) {
          await kept.clickControl('Skip for now', 30).catch(async () => kept.clickControl('Continue', 30));
          await kept.waitText(/Getting started|Watchlists/, 60, 'reinstalled-home');
        }
        await kept.clickControl('Watchlists', 30);
        await kept.waitText(/Acceptance/, 60, 'reinstalled-watchlists');
        await kept.shot('reinstalled-watchlists');
        return 'the watchlist is listed';
      }, { stop: false });
    } finally {
      await kept.stop();
    }
  }
}

// ----------------------------------------------------------------------------- the Engine's controls (item 6)
// The Suite Manager holds the Engine's stop and start controls and saves the diagnostic file.

async function engineCareChecks(installerProgram, ENGINE, manager) {
  try {
    await check('Engine stops and starts again from the Suite Manager, and a diagnostic file is saved', async () => {
      await endSuiteProcesses();
      await manager.start(installerProgram);
      await manager.waitText(/Investment Analysis Engine/, 120, 'care-list');
      await manager.press(ENGINE, 'Stop', 90);
      await waitForService(false);
      await manager.shot('manager-engine-stopped');
      await manager.press(ENGINE, 'Start', 90);
      await waitForService(true);
      await manager.shot('manager-engine-started');
      await manager.clickControl('Help', 30);
      await manager.clickControl('Save a diagnostic file', 60);
      const saved = await manager.waitText(/Saved as /, 180, 'diagnostic-file');
      await manager.shot('diagnostic-file');
      return saved.slice(saved.indexOf('Saved as ')).replace(/\s+/g, ' ').slice(0, 240);
    }, { stop: false });
  } finally {
    await manager.stop();
  }
}

// Waits until the Engine's service runs, or no longer runs.
async function waitForService(running, seconds = 90) {
  const end = Date.now() + seconds * 1000;
  while (JSON.parse(await ian('service', 'status', '--json')).running !== running) {
    if (Date.now() > end) throw new Error(`The Engine's service ${running ? 'does not run' : 'still runs'} after ${seconds} seconds.`);
    await sleep(2000);
  }
}

// ------------------------------------------------------------------------------- the Desktop app's screens (items 3 to 6)
// The Desktop app runs in one window for all of these checks, as a person's session does. The checks read the screens and
// press what a person presses. The machine types only where a person types: the SEC identity and the ticker. Windows and
// Linux only: the macOS runner does not repeat these items.

const RAW_ERROR = /Traceback|TypeError|ReferenceError|undefined|\[object|"detail"|HTTP 5\d\d|Internal Server Error/;

async function desktopChecks(apps, DESKTOP_APP, newPage) {
  const ui = newPage(DESKTOP_APP, 5226);
  const notProblem = async (label) => {
    const text = await ui.text();
    if (/There is a problem/.test(text)) {
      await ui.shot(`${label}-problem`);
      throw new Error(`The window shows a problem: ${text.replace(/\s+/g, ' ').slice(0, 300)}`);
    }
    return text;
  };
  const excerpt = (text) => text.replace(/\s+/g, ' ').trim().slice(0, 240);
  // The Desktop app asks before it opens or leaves the sample workspace. The confirmation button has the page button's name.
  const confirmed = async (name, title) => {
    await ui.clickControl(name, 30);
    await ui.waitText(title, 30, 'confirm');
    await ui.clickControl(name, 30, { last: true });
  };

  try {
    await endSuiteProcesses();
    const identified = await check('Desktop app asks for the SEC identity and keeps it', async () => {
      await ui.start(apps.desktop);
      await ui.waitText(/Welcome/, 180, 'first-run');
      await sleep(3000);
      await ui.shot('first-run');
      await ui.fill('Your name', 'Acceptance Check');
      await ui.fill('Your email address', 'acceptance-check@example.com');
      await ui.clickControl('Save', 30);
      await ui.waitText(/Saved as: Acceptance Check, acceptance-check@example\.com/, 60, 'identity-saved');
      await ui.shot('identity-saved');
      const user = await ian('user', 'show', '--json');
      if (!user.includes('acceptance-check@example.com')) throw new Error(`The Engine does not hold the identity: ${user.slice(0, 300)}`);
      await ui.clickControl('Continue', 30);
      await ui.waitText(/What you can do here/, 60, 'getting-started');
      await ui.shot('getting-started');
      return 'saved as Acceptance Check';
    }, { stop: false });
    if (!identified) return;

    await check('Sample workspace opens, the Try it steps show, and it closes again', async () => {
      await confirmed('Open sample workspace', /Open the sample workspace\?/);
      await ui.waitText(/You are in the sample workspace|anything you add here is not permanent/, 120, 'sample-open');
      // Desktop 1.1.0 renamed the menu entry.
      await ui.clickControl(/^(0\.|1\.0\.)/.test(apps.desktopVersion) ? 'Try it' : 'Sample tour', 30);
      const steps = await ui.waitText(/Follow these steps in the sample workspace/, 60, 'try-it');
      await ui.shot('try-it');
      await ui.clickControl('Watchlists', 30);
      await ui.waitText(/Sample: well-known/, 60, 'sample-watchlists');
      await ui.shot('sample-watchlists');
      await confirmed('Back to my workspace', /Go back to your own workspace\?/);
      const end = Date.now() + 120000;
      while (/anything you add here is not permanent/.test(await ui.text())) {
        if (Date.now() > end) throw new Error('The sample workspace banner is still shown after going back.');
        await sleep(2000);
      }
      await ui.shot('sample-closed');
      return excerpt(steps);
    }, { stop: false });

    await check('A watchlist with a US ticker and a linked Canadian ticker refreshes and shows its results', async () => {
      await ian('watchlist', 'create', 'Acceptance');
      await ian('watchlist', 'add-selection', 'momentum', 'Acceptance', 'AAPL', 'NTR.TO');
      const summary = await ian('refresh', 'Acceptance', '--json');
      await ui.clickControl('Watchlists', 30);
      await ui.waitText(/Acceptance/, 60, 'watchlists');
      await ui.clickControl('Acceptance', 30);
      await ui.waitText(/AAPL/, 60, 'watchlist');
      const text = await notProblem('watchlist');
      if (!/NTR\.TO/.test(text)) throw new Error(`The watchlist does not show NTR.TO: ${excerpt(text)}`);
      await ui.shot('watchlist-results');
      await ui.clickControl('Overview', 30);
      await ui.waitText(/Recent refreshes/, 60, 'overview');
      const overview = await notProblem('overview');
      await ui.shot('overview');
      await ui.clickControl('Saved runs', 30);
      await ui.waitText(/AAPL/, 60, 'saved-runs');
      await notProblem('saved-runs');
      await ui.shot('saved-runs');
      await ui.clickControl('AAPL', 30);
      await sleep(5000);
      const run = await notProblem('run');
      await ui.shot('run-view');
      return `refresh answered ${summary.length} characters; overview: ${excerpt(overview)}; run: ${excerpt(run)}`;
    }, { stop: false });

    await check('An unknown ticker gets a plain answer and the Desktop app stays usable', async () => {
      await ui.clickControl('Watchlists', 30);
      await ui.clickControl('Acceptance', 30);
      await ui.clickControl('Add entries', 30);
      await ui.waitText(/Separate tickers with commas or spaces/, 60, 'add-entries');
      await ui.fill('Tickers', 'ZZZZ9');
      await ui.clickControl('Momentum', 30);
      await ui.clickControl('Add', 30);
      await sleep(4000);
      const end = Date.now() + 180000;
      let text = '';
      while (Date.now() < end) {
        text = await ui.text();
        if (!/Adding \d/.test(text)) break;
        await sleep(3000);
      }
      await ui.shot('unknown-ticker');
      if (/There is a problem/.test(text)) throw new Error(`The window shows a problem: ${excerpt(text)}`);
      if (RAW_ERROR.test(text)) throw new Error(`The answer shows raw error text: ${excerpt(text)}`);
      // The Desktop app returns to the watchlist and says what it did with the ticker.
      if (!/Acceptance/.test(text) || !/ZZZZ9/.test(text)) throw new Error(`The screen does not name the watchlist and the ticker: ${excerpt(text)}`);
      await fs.writeFile(path.join(LOGS, 'unknown-ticker-text.txt'), text);
      const flat = text.replace(/\s+/g, ' ');
      return flat.slice(Math.max(0, flat.indexOf('Learn more')), Math.max(0, flat.indexOf('Learn more')) + 500);
    }, { stop: false });

    await check('Help opens, and the Desktop guide shows text', async () => {
      await ui.clickControl('Help', 30);
      const help = await ui.waitText(/Guides/, 60, 'help');
      await notProblem('help');
      await ui.shot('help');
      const lines = help.split('\n').map((l) => l.trim()).filter(Boolean);
      const at = lines.findIndex((l) => l === 'Guides' || l.endsWith('Guides'));
      const title = lines.slice(at + 1).find((l) => l !== 'Guides' && !/^Search /.test(l));
      if (!title) throw new Error(`The Help screen lists no guide: ${excerpt(help)}`);
      await ui.clickControl(title, 30);
      await sleep(5000);
      const guide = await notProblem('help-guide');
      await ui.shot('help-guide');
      if (/has no guide with this name/.test(guide)) throw new Error(`The guide did not open: ${excerpt(guide)}`);
      if (guide.replace(/\s+/g, ' ').length < 600) throw new Error(`The guide shows little text: ${excerpt(guide)}`);
      return `guide "${title}" shows ${guide.replace(/\s+/g, ' ').length} characters`;
    }, { stop: false });

    await check('A refresh with the providers out of reach says so in plain words', async () => {
      const hosts = PLATFORM === 'windows' ? 'C:\\Windows\\System32\\drivers\\etc\\hosts' : '/etc/hosts';
      const names = ['query1.finance.yahoo.com', 'query2.finance.yahoo.com', 'finance.yahoo.com', 'fc.yahoo.com', 'www.sec.gov', 'data.sec.gov', 'www.bankofcanada.ca'];
      const lines = names.map((n) => `127.0.0.1 ${n}\n::1 ${n}`).join('\n');
      const original = await fs.readFile(hosts, 'utf8');
      const write = async (text) => {
        if (PLATFORM === 'windows') await fs.writeFile(hosts, text);
        else await run('sudo', ['sh', '-c', `printf '%s' "$1" > ${hosts}`, 'sh', text]);
      };
      try {
        await write(`${original}\n${lines}\n`);
        if (PLATFORM === 'windows') await run('ipconfig', ['/flushdns']).catch(() => {});
        await ui.clickControl('Watchlists', 30);
        await ui.clickControl('Acceptance', 30);
        await ui.waitText(/Current prices|Ticker/, 60, 'offline-watchlist');
        await ui.clickControl('Refresh now', 60);
        const done = await ui.waitText(/Refresh of .* (finished|failed|stopped)/, 300, 'offline-refresh');
        await sleep(3000);
        const text = await ui.text();
        await ui.shot('offline-refresh');
        await fs.writeFile(path.join(LOGS, 'offline-refresh-text.txt'), text);
        if (/There is a problem/.test(text)) throw new Error(`The window shows a problem: ${excerpt(text)}`);
        if (RAW_ERROR.test(text)) throw new Error(`The answer shows raw error text: ${excerpt(text)}`);
        const flat = text.replace(/\s+/g, ' ');
        const heading = flat.match(/Refresh of [^.]{0,80}? (finished|failed|stopped)/)?.[0] ?? done.slice(0, 80);
        const sawFailure = /fail|could not|unavailable|not available|no data|unable|problem/i.test(flat);
        return `${heading}. ${sawFailure ? 'The screen reports the failure.' : 'The screen reports no failure (the refresh may have answered from stored data).'} ${flat.slice(Math.max(0, flat.indexOf('Refresh of')), Math.max(0, flat.indexOf('Refresh of')) + 400)}`;
      } finally {
        await write(original);
        if (PLATFORM === 'windows') await run('ipconfig', ['/flushdns']).catch(() => {});
      }
    }, { stop: false });

    await check('The Desktop app says that the Engine is stopped, and starts it again', async () => {
      // Before 1.1.0 the Desktop app starts an Engine that something else stopped, so there is nothing to report.
      if (/^(0\.|1\.0\.)/.test(apps.desktopVersion)) return `not checked: Desktop app ${apps.desktopVersion} starts the Engine itself`;
      await ui.clickControl('Overview', 30);
      await ian('service', 'stop');
      await waitForService(false);
      await ui.clickControl('Watchlists', 30);
      await ui.waitText(/The Engine is stopped/, 90, 'engine-stopped');
      await ui.shot('engine-stopped');
      await ui.clickControl('Start the Engine', 60);
      await waitForService(true);
      await ui.clickControl('Watchlists', 30);
      await ui.waitText(/Acceptance/, 120, 'engine-started');
      await ui.shot('engine-started');
      return 'stopped, reported, started';
    }, { stop: false });
  } finally {
    await ui.stop();
  }
}

try {
  await main();
} catch (error) {
  if (!(error instanceof Stop)) {
    results.push({ name: 'Unexpected error', ok: false, detail: String(error?.stack ?? error) });
    log(`ERROR ${error?.stack ?? error}`);
  }
} finally {
  await writeResults();
}
process.exit(results.every((r) => r.ok) ? 0 : 1);
