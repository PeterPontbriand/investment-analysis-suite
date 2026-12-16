// `pnpm catalogue:build --engine <version> --sequence <n> --out <catalogue.json>`: makes a catalogue that lists the
// engine release <version>. Each file of the release's SHA256SUMS is listed with that checksum, and SHA256SUMS
// itself with its own. Every file is downloaded once and checked before it is listed.
import { createHash } from 'node:crypto';
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import {
  catalogueText,
  FormatStop,
  isSafeFileName,
  parseCatalogue,
  type Catalogue,
  type CatalogueFile,
} from './format.ts';

export const ENGINE_RELEASES =
  'https://github.com/PeterPontbriand/investment-analysis-engine/releases/download';

export type Options = {
  engine: string;
  sequence: number;
  out: string;
  published: string;
};

export function parseOptions(args: string[], now: Date): Options {
  const values = new Map<string, string>();
  for (let index = 0; index < args.length; index += 2) {
    const name = args[index];
    const value = args[index + 1];
    if (
      name === undefined ||
      value === undefined ||
      !['--engine', '--sequence', '--out', '--published'].includes(name)
    )
      throw new FormatStop(
        'Usage: pnpm catalogue:build --engine <version> --sequence <n> --out <catalogue.json> [--published <time>]',
      );
    values.set(name, value);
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

export async function buildCatalogue(
  options: Options,
  download: (url: string) => Promise<Uint8Array>,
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
      ],
    }),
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
      `Wrote ${options.out}: engine ${options.engine}, sequence ${options.sequence}. Sign it next.\n`,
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
