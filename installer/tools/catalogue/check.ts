// `pnpm catalogue:check <catalogue.json or https address> [--newer-than <older catalogue.json>] [--key <public key file>]`:
// checks a release catalogue before or after it is published. It reads the format (HTTPS addresses only), downloads
// every listed file and compares its SHA-256. With --newer-than, the sequence must be higher than the older
// catalogue's (a missing older file is the first catalogue). With --key, it also reads `<catalogue>.sig` and checks the
// signature of the exact bytes with that public key.
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { FormatStop, parseCatalogue, type Catalogue } from './format.ts';
import { publicKeyFrom, signatureMatches } from './keys.ts';
import { sha256 } from './build.ts';

export type CheckOptions = {
  source: string;
  newerThan?: string;
  key?: string;
};

export function parseCheckOptions(args: string[]): CheckOptions {
  const [source, ...rest] = args;
  const usage =
    'Usage: pnpm catalogue:check <catalogue.json or https address> [--newer-than <older catalogue.json>] [--key <public key file>]';
  if (source === undefined || source.startsWith('--'))
    throw new FormatStop(usage);
  const options: CheckOptions = { source };
  for (let index = 0; index < rest.length; index += 2) {
    const name = rest[index];
    const value = rest[index + 1];
    if (value === undefined) throw new FormatStop(usage);
    if (name === '--newer-than') options.newerThan = value;
    else if (name === '--key') options.key = value;
    else throw new FormatStop(usage);
  }
  return options;
}

// Every problem found, in order; an empty list means the catalogue passes.
export async function checkCatalogue(
  options: CheckOptions,
  read: (source: string) => Promise<Uint8Array>,
  readLocal: (path: string) => Uint8Array | undefined,
): Promise<{ catalogue: Catalogue; problems: string[] }> {
  const bytes = await read(options.source);
  const catalogue = parseCatalogue(new TextDecoder().decode(bytes));
  const problems: string[] = [];
  if (options.key !== undefined) {
    const keyText = readLocal(options.key);
    if (keyText === undefined)
      throw new FormatStop(
        `The public key file ${options.key} does not exist.`,
      );
    const signature = new TextDecoder().decode(
      await read(`${options.source}.sig`),
    );
    if (
      !signatureMatches(
        bytes,
        signature,
        publicKeyFrom(new TextDecoder().decode(keyText)),
      )
    )
      problems.push('The signature does not match the catalogue and the key.');
  }
  if (options.newerThan !== undefined) {
    const older = readLocal(options.newerThan);
    if (older !== undefined) {
      const olderSequence = parseCatalogue(
        new TextDecoder().decode(older),
      ).sequence;
      if (catalogue.sequence <= olderSequence)
        problems.push(
          `The sequence ${catalogue.sequence} is not higher than ${olderSequence} in ${options.newerThan}.`,
        );
    }
  }
  for (const program of catalogue.programs)
    for (const file of program.files) {
      let actual: string;
      try {
        actual = sha256(await read(file.url));
      } catch (error) {
        problems.push(
          `${program.id} ${file.name}: ${error instanceof Error ? error.message : String(error)}`,
        );
        continue;
      }
      if (actual !== file.sha256)
        problems.push(
          `${program.id} ${file.name} has SHA-256 ${actual}, not ${file.sha256}.`,
        );
    }
  return { catalogue, problems };
}

async function readSource(source: string): Promise<Uint8Array> {
  if (!source.startsWith('https://')) return readFileSync(source);
  const response = await fetch(source, { cache: 'no-store' });
  if (!response.ok)
    throw new FormatStop(
      `Downloading ${source} failed: HTTP ${response.status}.`,
    );
  return new Uint8Array(await response.arrayBuffer());
}

function readLocalFile(path: string): Uint8Array | undefined {
  return existsSync(path) ? readFileSync(path) : undefined;
}

async function main(args: string[]): Promise<number> {
  try {
    const options = parseCheckOptions(args);
    const { catalogue, problems } = await checkCatalogue(
      options,
      readSource,
      readLocalFile,
    );
    for (const problem of problems) process.stderr.write(`${problem}\n`);
    if (problems.length > 0) return 1;
    const files = catalogue.programs.reduce(
      (count, program) => count + program.files.length,
      0,
    );
    process.stdout.write(
      `${options.source}: sequence ${catalogue.sequence}, ${catalogue.programs.length} app(s), ${files} file(s), every checksum matches${options.key === undefined ? '' : ', the signature matches'}.\n`,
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
