// `pnpm uv:fetch [--target <triple>]`: puts the pinned `uv` where Tauri's
// externalBin `binaries/uv` expects it. The archive is never trusted before its
// SHA-256 matches src-tauri/uv-pin.json.
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  copyFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export type UvArchive = { file: string; sha256: string };
export type UvPin = {
  version: string;
  base_url: string;
  archives: Record<string, UvArchive>;
};

export class FetchStop extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'FetchStop';
  }
}

export type Dependencies = {
  pin: UvPin;
  // The folder that receives uv-<triple>[.exe].
  binaries: string;
  download(url: string): Promise<Uint8Array>;
  // Unpacks the archive into the folder.
  extract(archive: string, folder: string): void;
  print(line: string): void;
};

export function parsePin(text: string): UvPin {
  const value: unknown = JSON.parse(text);
  const pin = value as Partial<UvPin> | null;
  if (
    pin === null ||
    typeof pin !== 'object' ||
    typeof pin.version !== 'string' ||
    typeof pin.base_url !== 'string' ||
    typeof pin.archives !== 'object' ||
    pin.archives === null
  )
    throw new FetchStop('src-tauri/uv-pin.json is not a uv pin.');
  return pin as UvPin;
}

// The Rust target triple of the machine running the tool.
export function hostTriple(platform: string, arch: string): string {
  const cpu = arch === 'arm64' ? 'aarch64' : 'x86_64';
  if (platform === 'win32') return `${cpu}-pc-windows-msvc`;
  if (platform === 'darwin') return `${cpu}-apple-darwin`;
  return `${cpu}-unknown-linux-gnu`;
}

// The archive the pin names for a triple.
export function archiveFor(pin: UvPin, triple: string): UvArchive {
  const archive = pin.archives[triple];
  if (archive === undefined)
    throw new FetchStop(
      `The uv pin has no archive for ${triple}. Known targets: ${Object.keys(pin.archives).join(', ')}.`,
    );
  return archive;
}

export function sha256(bytes: Uint8Array): string {
  return createHash('sha256').update(bytes).digest('hex');
}

export function binaryName(triple: string): string {
  return `uv-${triple}${triple.includes('windows') ? '.exe' : ''}`;
}

function findFile(folder: string, name: string): string | null {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) {
      const found = findFile(path, name);
      if (found !== null) return found;
    } else if (entry.name === name) return path;
  }
  return null;
}

// Returns what it did: 'skipped' when the file was already there and recorded
// for the pinned archive, 'fetched' otherwise.
export async function fetchUv(
  deps: Dependencies,
  triple: string,
): Promise<'skipped' | 'fetched'> {
  const archive = archiveFor(deps.pin, triple);
  const target = join(deps.binaries, binaryName(triple));
  const record = `${target}.sha256`;
  if (
    existsSync(target) &&
    existsSync(record) &&
    readFileSync(record, 'utf8').trim() === archive.sha256
  ) {
    deps.print(`uv ${deps.pin.version} for ${triple} is already in place.`);
    return 'skipped';
  }
  const url = `${deps.pin.base_url.replace(/\/?$/, '/')}${archive.file}`;
  deps.print(`Downloading ${url}`);
  const bytes = await deps.download(url);
  const actual = sha256(bytes);
  if (actual !== archive.sha256)
    throw new FetchStop(
      `The downloaded ${archive.file} has SHA-256 ${actual}, not the pinned ${archive.sha256}. It was discarded.`,
    );
  const work = mkdtempSync(join(tmpdir(), 'ias-uv-'));
  try {
    const archivePath = join(work, archive.file);
    writeFileSync(archivePath, bytes);
    const unpacked = join(work, 'unpacked');
    mkdirSync(unpacked);
    deps.extract(archivePath, unpacked);
    const found = findFile(
      unpacked,
      triple.includes('windows') ? 'uv.exe' : 'uv',
    );
    if (found === null)
      throw new FetchStop(`${archive.file} holds no uv executable.`);
    mkdirSync(deps.binaries, { recursive: true });
    rmSync(target, { force: true });
    copyFileSync(found, target);
    writeFileSync(record, `${archive.sha256}\n`);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
  deps.print(`Wrote ${target}`);
  return 'fetched';
}

// `tar` unpacks both archive formats; on Windows the system's own is used,
// because a `tar` earlier on PATH (Git's) cannot read a zip file.
function extractWithTar(archive: string, folder: string): void {
  const tar =
    process.platform === 'win32'
      ? join(process.env.SystemRoot ?? 'C:\\Windows', 'System32', 'tar.exe')
      : 'tar';
  const result = spawnSync(tar, ['-xf', archive, '-C', folder], {
    stdio: 'pipe',
  });
  if (result.status !== 0)
    throw new FetchStop(
      `Could not unpack ${archive}: ${result.stderr?.toString() ?? result.error?.message ?? ''}`,
    );
}

async function downloadWithFetch(url: string): Promise<Uint8Array> {
  const response = await fetch(url);
  if (!response.ok)
    throw new FetchStop(`Downloading ${url} failed: HTTP ${response.status}.`);
  return new Uint8Array(await response.arrayBuffer());
}

export function parseTarget(args: string[]): string | null {
  if (args.length === 0) return null;
  if (args.length === 2 && args[0] === '--target' && args[1] !== '')
    return args[1]!;
  throw new FetchStop('Usage: pnpm uv:fetch [--target <triple>]');
}

async function main(): Promise<number> {
  const root = resolve(fileURLToPath(new URL('../..', import.meta.url)));
  try {
    const triple =
      parseTarget(process.argv.slice(2)) ??
      hostTriple(process.platform, process.arch);
    await fetchUv(
      {
        pin: parsePin(
          readFileSync(join(root, 'src-tauri', 'uv-pin.json'), 'utf8'),
        ),
        binaries: join(root, 'src-tauri', 'binaries'),
        download: downloadWithFetch,
        extract: extractWithTar,
        print: (line) => process.stdout.write(`${line}\n`),
      },
      triple,
    );
    return 0;
  } catch (error) {
    if (!(error instanceof FetchStop)) throw error;
    process.stderr.write(`${error.message}\n`);
    return 1;
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url))
  process.exitCode = await main();
