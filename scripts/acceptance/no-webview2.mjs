// The suite installer's setup on a Windows machine that has no WebView2 Runtime (release acceptance item 13).
//
// It removes the runtime from the runner, runs the setup program of the suite installer as a user does, and checks that
// setup puts the runtime back and that the installed program opens its window. A runner whose runtime cannot be removed
// fails the first check, with the reason, so a person knows to check item 13 by hand.
//
// Usage: node scripts/acceptance/no-webview2.mjs <output folder>
// The environment holds ACCEPT_INSTALLER_FILE for a candidate build. Without it the published installer is used.

import { spawn, execFile } from 'node:child_process';
import { promises as fs, existsSync, readdirSync, appendFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { promisify } from 'node:util';

const run = promisify(execFile);
const PAGE = 'https://peterpontbriand.github.io/investment-analysis-suite/';
const OUT = path.resolve(process.argv[2] ?? 'acceptance-out');
const SHOTS = path.join(OUT, 'screenshots');
const LOGS = path.join(OUT, 'logs');
const ROOT = path.join(process.env['ProgramFiles(x86)'] ?? 'C:\\Program Files (x86)', 'Microsoft', 'EdgeWebView');
const CLIENT = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';
const KEYS = [
  `HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\${CLIENT}`,
  `HKLM\\SOFTWARE\\Microsoft\\EdgeUpdate\\Clients\\${CLIENT}`,
  `HKCU\\SOFTWARE\\Microsoft\\EdgeUpdate\\Clients\\${CLIENT}`,
];
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const results = [];

function log(text) {
  const line = `${new Date().toISOString()} ${text}`;
  console.log(line);
  appendFileSync(path.join(LOGS, 'acceptance.log'), line + '\n');
}

async function check(name, body) {
  log(`CHECK ${name}`);
  try {
    const detail = (await body()) ?? '';
    results.push({ name, ok: true, detail: String(detail) });
    log(`PASS ${name} ${detail}`);
    return true;
  } catch (error) {
    results.push({ name, ok: false, detail: String(error?.message ?? error) });
    log(`FAIL ${name}: ${error?.stack ?? error}`);
    return false;
  }
}

async function screen(label) {
  const file = path.join(SHOTS, `${label}.png`);
  const script = `Add-Type -AssemblyName System.Windows.Forms,System.Drawing;$b=[System.Windows.Forms.SystemInformation]::VirtualScreen;$m=New-Object System.Drawing.Bitmap $b.Width,$b.Height;$g=[System.Drawing.Graphics]::FromImage($m);$g.CopyFromScreen($b.Location,[System.Drawing.Point]::Empty,$b.Size);$m.Save('${file}')`;
  await run('powershell', ['-NoProfile', '-Command', script]).catch((error) => log(`screen capture failed: ${error.message}`));
}

function findFiles(folder, test, depth = 4, found = []) {
  if (!existsSync(folder) || depth < 0) return found;
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const full = path.join(folder, entry.name);
    if (entry.isFile() && test(entry.name)) found.push(full);
    else if (entry.isDirectory()) findFiles(full, test, depth - 1, found);
  }
  return found;
}

const runtimeFiles = () => [
  ...findFiles(ROOT, (n) => n === 'msedgewebview2.exe', 3),
  ...findFiles(path.join(process.env.LOCALAPPDATA ?? '', 'Microsoft', 'EdgeWebView'), (n) => n === 'msedgewebview2.exe', 3),
];

async function registered() {
  const found = [];
  for (const key of KEYS) {
    const answer = await run('reg', ['query', key, '/v', 'pv']).catch(() => null);
    const line = answer?.stdout.split('\n').find((l) => l.trim().startsWith('pv'));
    if (line) found.push(`${key}: ${line.trim().split(/\s+/).pop()}`);
  }
  return found;
}

async function download(url, file) {
  const response = await fetch(url, { redirect: 'follow' });
  if (!response.ok) throw new Error(`${url} answered ${response.status}.`);
  await fs.writeFile(file, Buffer.from(await response.arrayBuffer()));
}

async function writeResults() {
  await fs.writeFile(path.join(OUT, 'results.json'), JSON.stringify(results, null, 2));
  const rows = results.map((r) => `| ${r.ok ? 'Pass' : 'Fail'} | ${r.name} | ${r.detail.replaceAll('|', '/').replaceAll('\n', ' ').slice(0, 300)} |`);
  const text = `## Acceptance on Windows without WebView2\n\n| Result | Check | Detail |\n| :--- | :--- | :--- |\n${rows.join('\n')}\n`;
  await fs.writeFile(path.join(OUT, 'summary.md'), text);
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, text);
}

async function main() {
  await fs.mkdir(SHOTS, { recursive: true });
  await fs.mkdir(LOGS, { recursive: true });

  const removed = await check('The WebView2 Runtime is removed from the runner', async () => {
    const before = runtimeFiles();
    log(`before: ${before.join('; ') || 'no runtime files'}; registry: ${(await registered()).join('; ') || 'none'}`);
    // The runtime's own uninstaller, as Windows settings use it.
    for (const program of findFiles(ROOT, (n) => n === 'setup.exe', 4)) {
      log(`uninstall with ${program}`);
      await run(program, ['--uninstall', '--msedgewebview', '--system-level', '--force-uninstall'], { timeout: 300000 }).catch((e) => log(`uninstaller answered: ${String(e.message).slice(0, 200)}`));
    }
    await run('taskkill', ['/F', '/T', '/IM', 'msedgewebview2.exe']).catch(() => {});
    // What the uninstaller leaves: its folder and its registry entries.
    await fs.rm(ROOT, { recursive: true, force: true }).catch((e) => log(`could not delete ${ROOT}: ${e.message}`));
    for (const key of KEYS) await run('reg', ['delete', key, '/f']).catch(() => {});
    const left = runtimeFiles();
    const keys = await registered();
    if (left.length || keys.length) throw new Error(`The runtime could not be removed from this runner. Files left: ${left.join('; ') || 'none'}. Registry left: ${keys.join('; ') || 'none'}. Check item 13 by hand.`);
    return `${before.length} runtime file(s) removed; no registry entry left`;
  });
  if (!removed) return;

  let installer = process.env.ACCEPT_INSTALLER_FILE;
  await check('The suite installer setup runs and finishes without a WebView2 Runtime', async () => {
    if (!installer) {
      const page = await (await fetch(PAGE)).text();
      const link = [...page.matchAll(/href="([^"]+)"/g)].map((m) => m[1]).find((href) => href.endsWith('windows-x86_64-setup.exe'));
      if (!link) throw new Error('The download page has no Windows installer link.');
      installer = path.join(await fs.mkdtemp(path.join(os.tmpdir(), 'suite-download-')), path.basename(link));
      await download(link, installer);
    }
    const started = Date.now();
    await run(installer, ['/S'], { timeout: 600000 });
    return `${path.basename(installer)} finished in ${Math.round((Date.now() - started) / 1000)} seconds`;
  });

  await check('Setup has put the WebView2 Runtime back', async () => {
    const files = runtimeFiles();
    const keys = await registered();
    if (!files.length) throw new Error(`Setup finished but no runtime file is on disk. Registry: ${keys.join('; ') || 'none'}.`);
    return `${files.length} runtime file(s); registry ${keys.join('; ') || 'none'}`;
  });

  await check('The installed program opens its window', async () => {
    const program = findFiles(process.env.LOCALAPPDATA, (n) => n === 'investment-analysis-suite.exe', 2)[0];
    if (!program) throw new Error('investment-analysis-suite.exe is not under LOCALAPPDATA.');
    const child = spawn(program, [], { stdio: 'ignore' });
    let ended = null;
    child.on('exit', (code) => (ended = code));
    let title = '';
    for (let i = 0; i < 40 && !title; i += 1) {
      await sleep(3000);
      if (ended !== null) throw new Error(`The program ended at once with code ${ended}.`);
      const answer = await run('powershell', ['-NoProfile', '-Command', "(Get-Process -Name investment-analysis-suite -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1).MainWindowTitle"]);
      title = answer.stdout.trim();
    }
    await sleep(5000);
    await screen('installer-window');
    child.kill();
    await run('taskkill', ['/F', '/T', '/IM', 'investment-analysis-suite.exe']).catch(() => {});
    if (!title) throw new Error('The program shows no window after 2 minutes.');
    return `window "${title}"`;
  });
}

try {
  await main();
} catch (error) {
  results.push({ name: 'Unexpected error', ok: false, detail: String(error?.stack ?? error) });
} finally {
  await writeResults();
}
process.exit(results.every((r) => r.ok) ? 0 : 1);
