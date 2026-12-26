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
    while (Date.now() < end) {
      last = await this.text().catch(() => last);
      if (pattern.test(last)) return last;
      if (/There is a problem/.test(last)) {
        await this.shot(`${label}-problem`).catch(() => {});
        throw new Error(`The window shows a problem: ${last.replace(/\s+/g, ' ').slice(0, 400)}`);
      }
      await sleep(2000);
    }
    await this.shot(`${label}-timeout`).catch(() => {});
    throw new Error(`The window did not show ${pattern} within ${seconds} seconds. It shows: ${last.replace(/\s+/g, ' ').slice(0, 400)}`);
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

// The Chrome DevTools protocol of WebView2, which Windows apps expose when the environment variable below is set. This
// avoids an Edge driver that has to match the WebView2 version exactly.
class Cdp extends Page {
  constructor(port) {
    super();
    this.port = port;
    this.child = null;
    this.socket = null;
    this.next = 1;
    this.waiting = new Map();
  }
  async start(application) {
    this.child = spawn(application, [], {
      stdio: 'ignore',
      env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${this.port}` },
    });
    this.child.on('exit', (code) => log(`${path.basename(application)} ended with code ${code}`));
    let target = null;
    for (let i = 0; i < 90 && !target; i += 1) {
      try {
        const list = await (await fetch(`http://127.0.0.1:${this.port}/json`)).json();
        target = list.find((t) => t.type === 'page' && t.webSocketDebuggerUrl);
      } catch {
        // The port opens a moment after the window.
      }
      if (!target) await sleep(1000);
    }
    if (!target) {
      const lines = await run('powershell', ['-NoProfile', '-Command', "Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'webview2|investment' } | ForEach-Object { \"$($_.ProcessId) $($_.Name) $($_.CommandLine)\" }"]).then((r) => r.stdout, (e) => String(e.message));
      const ports = await run('netstat', ['-ano']).then((r) => r.stdout.split('\n').filter((l) => /LISTENING/.test(l) && /127\.0\.0\.1|\[::1\]/.test(l)).join('\n'), (e) => String(e.message));
      const found = findFile(process.env.LOCALAPPDATA, (n) => n === 'DevToolsActivePort', 4);
      console.log(`---- webview processes ----\n${lines.slice(0, 6000)}\n---- listening ----\n${ports}\n---- DevToolsActivePort: ${found}\n----`);
      throw new Error(`The window of ${path.basename(application)} did not open a debugging port within 90 seconds.`);
    }
    this.target = target;
    this.socket = new WebSocket(target.webSocketDebuggerUrl);
    await new Promise((resolve, reject) => {
      this.socket.addEventListener('open', resolve, { once: true });
      this.socket.addEventListener('error', () => reject(new Error('The debugging socket did not open.')), { once: true });
    });
    this.socket.addEventListener('message', (event) => {
      const message = JSON.parse(event.data);
      const entry = this.waiting.get(message.id);
      if (!entry) return;
      this.waiting.delete(message.id);
      if (message.error) entry.reject(new Error(JSON.stringify(message.error)));
      else entry.resolve(message.result);
    });
  }
  send(method, params = {}) {
    const id = this.next++;
    return new Promise((resolve, reject) => {
      this.waiting.set(id, { resolve, reject });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }
  async evalJs(expression) {
    const result = await this.send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
    if (result.exceptionDetails) throw new Error(JSON.stringify(result.exceptionDetails.exception ?? result.exceptionDetails).slice(0, 300));
    return result.result.value;
  }
  async title() {
    return this.target.title;
  }
  async screenshot() {
    return Buffer.from((await this.send('Page.captureScreenshot', { format: 'png' })).data, 'base64');
  }
  async stop() {
    try {
      this.socket?.close();
    } catch {
      // Closing is best effort.
    }
    await endSuiteProcesses();
  }
}

// ------------------------------------------------------------------------------------------------------------ macOS

// Reads every text in the front window of a macOS app, and clicks a button by its name. Both go through the
// accessibility tree, because the window is a web view without WebDriver.
async function osa(script) {
  const { stdout } = await run('osascript', ['-e', script], { maxBuffer: 16 * 1024 * 1024, timeout: 120000 });
  return stdout.trim();
}
const macProcess = 'investment-analysis-suite';
async function macTexts() {
  return osa(`tell application "System Events"
  tell process "${macProcess}"
    set found to ""
    repeat with e in (entire contents of window 1)
      try
        set found to found & (value of e as text) & linefeed
      end try
      try
        set found to found & (description of e as text) & linefeed
      end try
    end repeat
    return found
  end tell
end tell`);
}
async function macClick(name) {
  return osa(`tell application "System Events"
  tell process "${macProcess}"
    set frontmost to true
    repeat with e in (entire contents of window 1)
      try
        if (role of e is "AXButton") and (name of e is "${name}") then
          click e
          return "clicked"
        end if
      end try
    end repeat
    return "none"
  end tell
end tell`);
}
async function macWait(pattern, seconds, label) {
  const end = Date.now() + seconds * 1000;
  let last = '';
  while (Date.now() < end) {
    last = await macTexts().catch((error) => {
      log(`accessibility read failed: ${String(error.message).slice(0, 300)}`);
      return last;
    });
    if (pattern.test(last)) return last;
    if (/There is a problem/.test(last)) {
      await screen(`${label}-problem`);
      throw new Error(`The window shows a problem: ${last.replace(/\s+/g, ' ').slice(0, 400)}`);
    }
    await sleep(3000);
  }
  await screen(`${label}-timeout`);
  throw new Error(`The window did not show ${pattern} within ${seconds} seconds. It shows: ${last.replace(/\s+/g, ' ').slice(0, 400)}`);
}
async function macClickWhenThere(name, seconds) {
  const end = Date.now() + seconds * 1000;
  while (Date.now() < end) {
    if ((await macClick(name).catch(() => 'none')) === 'clicked') return;
    await sleep(2000);
  }
  throw new Error(`The button "${name}" was not found within ${seconds} seconds.`);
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

function runtimeFolder() {
  if (PLATFORM === 'windows') return path.join(process.env.LOCALAPPDATA, 'investment-analysis-engine-runtime');
  if (PLATFORM === 'macos') return path.join(os.homedir(), 'Library', 'Application Support', 'investment-analysis-engine-runtime');
  return path.join(os.homedir(), '.local', 'share', 'investment-analysis-engine-runtime');
}

async function ian(...args) {
  const runtime = runtimeFolder();
  const current = JSON.parse(await fs.readFile(path.join(runtime, 'current.json'), 'utf8'));
  const program = path.join(runtime, 'installs', current.install, 'venv', PLATFORM === 'windows' ? 'Scripts/ian.exe' : 'bin/ian');
  const { stdout } = await run(program, args, { timeout: 120000 });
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

  await check('Download page offers the installer, and the file is the published one', async () => {
    const page = await (await fetch(PAGE)).text();
    const suffix = { windows: 'windows-x86_64-setup.exe', linux: 'linux-x86_64.AppImage', macos: `macos-${ARCH}.dmg` }[PLATFORM];
    const link = [...page.matchAll(/href="([^"]+)"/g)].map((m) => m[1]).find((href) => href.endsWith(suffix));
    if (!link) throw new Error(`The download page has no link that ends with ${suffix}.`);
    const folder = await fs.mkdtemp(path.join(os.tmpdir(), 'suite-download-'));
    installerFile = path.join(folder, path.basename(link));
    const sha = await download(link, installerFile);
    const sums = await (await fetch(new URL('SHA256SUMS', link))).text();
    const line = sums.split('\n').find((l) => l.includes(path.basename(link)));
    if (!line || !line.startsWith(sha)) throw new Error(`The checksum of ${path.basename(link)} is not in SHA256SUMS (got ${sha}).`);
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
  let driver = null;
  let macApp = null;
  // The page of one app: the Windows apps are driven through WebView2's debugging port, the Linux apps through tauri-driver.
  const newPage = (port) => (PLATFORM === 'windows' ? new Cdp(port) : PLATFORM === 'linux' ? new Driver(port + 1000) : null);
  driver = newPage(9222);

  const waitFor = async (pattern, seconds, label) => (driver ? driver.waitText(pattern, seconds, label) : macWait(pattern, seconds, label));

  try {
    await check('Suite installer shows the list of apps', async () => {
      if (driver) await driver.start(installerProgram);
      else {
        macApp = spawn('open', ['-a', installerProgram]);
        await sleep(5000);
      }
      await waitFor(/Investment Analysis Engine/, 120, 'installer-list');
      if (driver) {
        await driver.shot('installer-list');
        return `window title "${await driver.title()}"`;
      }
      await screen('installer-list');
      return 'list shown';
    });
    await screen('installer-list');

    await check('Engine installs through the suite installer', async () => {
      if (driver) {
        await driver.openPanel('engine-name');
        await driver.clickButton("//*[@id='engine-name']/ancestor::details[1]//button[normalize-space(.)='Install']", 60);
      } else await macClickWhenThere('Install', 60);
      const text = await waitFor(/The Engine is installed \(version [^)]+\)/, 900, 'engine-install');
      if (driver) await driver.shot('engine-installed');
      await screen('engine-installed');
      return text.match(/The Engine is installed \(version [^)]+\)/)[0];
    });

    await check('Engine service runs after the install', async () => {
      const status = JSON.parse(await ian('service', 'status', '--json'));
      if (!status.running) throw new Error(`The service does not run: ${JSON.stringify(status)}`);
      return `engine ${status.engine?.version ?? status.engine?.engine_version ?? ''}`.trim();
    });

    await check('Desktop app installs through the suite installer', async () => {
      if (driver) {
        await driver.openPanel('desktop-name');
        await driver.clickButton("//*[@id='desktop-name']/ancestor::details[1]//button[normalize-space(.)='Install']", 120);
      } else await macClickWhenThere('Install', 120);
      const text = await waitFor(/The Desktop app is installed \(version [^)]+\)/, 600, 'desktop-install');
      if (driver) await driver.shot('desktop-installed');
      await screen('desktop-installed');
      return text.match(/The Desktop app is installed \(version [^)]+\)/)[0];
    });
  } finally {
    if (driver) await driver.stop();
    if (macApp) await run('pkill', ['-x', macProcess]).catch(() => {});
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
    if (driver) {
      const desktop = newPage(9223);
      try {
        await desktop.start(apps.desktop);
        const text = await desktop.waitText(/\S{3,}/, 180, 'desktop');
        await sleep(10000);
        await desktop.shot('desktop-window');
        await fs.writeFile(path.join(LOGS, 'desktop-window-text.txt'), await desktop.text());
        await screen('desktop-window');
        if (/There is a problem|could not|Could not/.test(text) && !/Engine/.test(text)) throw new Error(`The window shows: ${text.slice(0, 300)}`);
        return `window title "${await desktop.title()}"`;
      } finally {
        await desktop.stop();
      }
    }
    await run('open', ['-a', apps.desktop]);
    await sleep(25000);
    await screen('desktop-window');
    const { stdout } = await run('pgrep', ['-fl', 'investment-analysis-desktop']).catch(() => ({ stdout: '' }));
    if (!stdout.trim()) throw new Error('The Desktop app process is not running.');
    return 'process running';
  }, { stop: false });

  await check('Engine still answers while the Desktop app has run', async () => {
    const status = JSON.parse(await ian('service', 'status', '--json'));
    if (!status.running) throw new Error(`The service does not run: ${JSON.stringify(status)}`);
    return 'service running';
  }, { stop: false });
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
