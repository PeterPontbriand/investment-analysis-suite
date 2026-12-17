// `pnpm catalogue:build --engine <version> --sequence <n> --out <catalogue.json>`: makes a catalogue that lists the
// engine release <version>. Each file of the release's SHA256SUMS is listed with that checksum, and SHA256SUMS
// itself with its own. Every file is downloaded once and checked before it is listed.
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { basename, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  catalogueText,
  FormatStop,
  isSafeFileName,
  parseCatalogue,
  type Catalogue,
  type CatalogueFile,
  type Program,
} from './format.ts';

export const ENGINE_RELEASES =
  'https://github.com/PeterPontbriand/investment-analysis-engine/releases/download';

// An app that the catalogue lists besides the engine: `desktop` or `suite`, one package for one platform. A package
// that is a local file is listed by its `https` address when one is given, else by a `file://` address (a check
// catalogue for a PC check). A package with no local file but an `https` address is downloaded to take its checksum
// (a release catalogue that lists published release files).
export type AppEntry = {
  id: string;
  version: string;
  minimumEngine: string;
  platform: string;
  path: string;
  url: string;
};

export type Options = {
  engine: string;
  sequence: number;
  out: string;
  published: string;
  apps: AppEntry[];
};

const APP_NAMES: Record<string, string> = {
  desktop: 'Investment Analysis Desktop',
  suite: 'Investment Analysis Suite',
};

export function parseApp(text: string): AppEntry {
  const parts = text.split('|');
  const [id, version, minimumEngine, platform, path, url] = parts;
  if (
    parts.length < 5 ||
    parts.length > 6 ||
    id === undefined ||
    version === undefined ||
    minimumEngine === undefined ||
    platform === undefined ||
    path === undefined ||
    !(id in APP_NAMES) ||
    (path === '' && !(url ?? '').startsWith('https://'))
  )
    throw new FormatStop(
      '--app is "<desktop|suite>|<version>|<minimum engine, may be empty>|<platform>|<file path, may be empty>[|<https address>]". An empty file path needs an https address.',
    );
  return { id, version, minimumEngine, platform, path, url: url ?? '' };
}

export function fileUrl(path: string): string {
  const absolute = resolve(path).replaceAll('\\', '/');
  return `file://${absolute.startsWith('/') ? '' : '/'}${absolute}`;
}

export function parseOptions(args: string[], now: Date): Options {
  const values = new Map<string, string>();
  const apps: AppEntry[] = [];
  for (let index = 0; index < args.length; index += 2) {
    const name = args[index];
    const value = args[index + 1];
    if (
      name === undefined ||
      value === undefined ||
      !['--engine', '--sequence', '--out', '--published', '--app'].includes(
        name,
      )
    )
      throw new FormatStop(
        'Usage: pnpm catalogue:build --engine <version> --sequence <n> --out <catalogue.json> [--published <time>] [--app "<id>|<version>|<minimum engine>|<platform>|<file>[|<address>]"]...',
      );
    if (name === '--app') apps.push(parseApp(value));
    else values.set(name, value);
  }
  const engine = values.get('--engine');
  const sequence = Number(values.get('--sequence'));
  const out = values.get('--out');
  if (
    engine === undefined ||
    out === undefined ||
    !Number.isSafeInteger(sequence)
  )
    throw new FormatStop(
      '--engine, --sequence (a whole number) and --out are needed.',
    );
  return {
    engine,
    sequence,
    out,
    published:
      values.get('--published') ?? now.toISOString().replace(/\.\d+Z$/, 'Z'),
    apps,
  };
}

export function sha256(bytes: Uint8Array): string {
  return createHash('sha256').update(bytes).digest('hex');
}

export function parseChecksums(text: string): Map<string, string> {
  const sums = new Map<string, string>();
  for (const line of text.split('\n')) {
    if (line.trim() === '') continue;
    const match = /^([0-9a-fA-F]{64})\s+\*?(.+)$/.exec(line.trim());
    if (match === null || match[1] === undefined || match[2] === undefined)
      throw new FormatStop(
        `SHA256SUMS holds a line that is not a checksum: ${line}`,
      );
    sums.set(match[2].trim(), match[1].toLowerCase());
  }
  return sums;
}

// Lists each app's packages as one program: the same id and version for every platform, one file for each platform.
export function appPrograms(
  apps: AppEntry[],
  bytesOf: (app: AppEntry) => Uint8Array,
): Program[] {
  const programs = new Map<string, Program>();
  for (const app of apps) {
    const name = basename(
      app.path === ''
        ? new URL(app.url).pathname
        : app.path.replaceAll('\\', '/'),
    );
    if (!isSafeFileName(name))
      throw new FormatStop(
        `${app.path || app.url} has the unsafe file name "${name}".`,
      );
    const program = programs.get(app.id) ?? {
      id: app.id,
      name: APP_NAMES[app.id]!,
      version: app.version,
      minimum_engine: app.minimumEngine,
      files: [],
    };
    if (program.version !== app.version)
      throw new FormatStop(`${app.id} is listed with two versions.`);
    program.files.push({
      name,
      url: app.url === '' ? fileUrl(app.path) : app.url,
      sha256: sha256(bytesOf(app)),
      platforms: [app.platform],
    });
    programs.set(app.id, program);
  }
  return [...programs.values()];
}

export async function buildCatalogue(
  options: Options,
  download: (url: string) => Promise<Uint8Array>,
  readFile: (path: string) => Uint8Array = readFileSync,
): Promise<Catalogue> {
  const base = `${ENGINE_RELEASES}/v${options.engine}`;
  const sumsBytes = await download(`${base}/SHA256SUMS`);
  const sums = parseChecksums(new TextDecoder().decode(sumsBytes));
  if (!sums.has('install_engine.py'))
    throw new FormatStop(
      `The engine release ${options.engine} has no install_engine.py.`,
    );
  const files: CatalogueFile[] = [];
  for (const [name, expected] of [...sums.entries()].sort(([a], [b]) =>
    a.localeCompare(b),
  )) {
    if (!isSafeFileName(name))
      throw new FormatStop(`SHA256SUMS names the unsafe file "${name}".`);
    const url = `${base}/${name}`;
    const actual = sha256(await download(url));
    if (actual !== expected)
      throw new FormatStop(
        `${name} has SHA-256 ${actual}, not ${expected} as SHA256SUMS says.`,
      );
    files.push({ name, url, sha256: expected });
  }
  files.push({
    name: 'SHA256SUMS',
    url: `${base}/SHA256SUMS`,
    sha256: sha256(sumsBytes),
  });
  const downloaded = new Map<string, Uint8Array>();
  for (const app of options.apps)
    if (app.path === '') downloaded.set(app.url, await download(app.url));
  const local = options.apps.some((app) => app.url === '');
  return parseCatalogue(
    catalogueText({
      format: 1,
      sequence: options.sequence,
      published: options.published,
      programs: [
        {
          id: 'engine',
          name: 'Investment Analysis Engine',
          version: options.engine,
          files,
        },
        ...appPrograms(options.apps, (app) =>
          app.path === '' ? downloaded.get(app.url)! : readFile(app.path),
        ),
      ],
    }),
    local,
  );
}

async function downloadWithFetch(url: string): Promise<Uint8Array> {
  const response = await fetch(url);
  if (!response.ok)
    throw new FormatStop(`Downloading ${url} failed: HTTP ${response.status}.`);
  return new Uint8Array(await response.arrayBuffer());
}

async function main(args: string[]): Promise<number> {
  try {
    const options = parseOptions(args, new Date());
    const catalogue = await buildCatalogue(options, downloadWithFetch);
    writeFileSync(options.out, catalogueText(catalogue));
    process.stdout.write(
      `Wrote ${options.out}: engine ${options.engine}, ${options.apps.length} app package(s), sequence ${options.sequence}. Sign it next.\n`,
    );
    return 0;
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    process.stderr.write(`${error.message}\n`);
    return 1;
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url))
  process.exitCode = await main(process.argv.slice(2));
