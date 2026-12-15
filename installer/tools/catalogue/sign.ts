// `pnpm catalogue:sign <catalogue.json> <private key file>`: writes <catalogue.json>.sig, the Ed25519 signature of
// the exact bytes of the catalogue, and checks it once more with the public key.
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import {
  KeyStop,
  privateKeyFrom,
  publicBase64Of,
  publicKeyFrom,
  signatureMatches,
  signatureText,
} from './keys.ts';
import { parseCatalogue } from './format.ts';

export function signCatalogue(catalogue: string, keyFile: string): string {
  const bytes = readFileSync(catalogue);
  parseCatalogue(bytes.toString('utf8'));
  const privateKey = privateKeyFrom(readFileSync(keyFile, 'utf8'));
  const text = signatureText(bytes, privateKey);
  const publicBase64 = publicBase64Of(privateKey);
  if (!signatureMatches(bytes, text, publicKeyFrom(publicBase64)))
    throw new KeyStop('The new signature does not check. Nothing was written.');
  writeFileSync(`${catalogue}.sig`, text);
  return publicBase64;
}

function main(args: string[]): number {
  const [catalogue, keyFile] = args;
  if (args.length !== 2 || catalogue === undefined || keyFile === undefined) {
    process.stderr.write(
      'Usage: pnpm catalogue:sign <catalogue.json> <private key file>\n',
    );
    return 1;
  }
  try {
    const publicBase64 = signCatalogue(catalogue, keyFile);
    process.stdout.write(
      `Wrote ${catalogue}.sig. It checks with the public key ${publicBase64}.\n`,
    );
    return 0;
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    process.stderr.write(`${error.message}\n`);
    return 1;
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url))
  process.exitCode = main(process.argv.slice(2));
