// `pnpm catalogue:keygen <private key file>`: makes a new catalogue key pair. It writes the private key into the
// file, which must not exist yet, and prints the public key. Keep the private key secret.
import { existsSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { newKeyPair } from './keys.ts';

function main(args: string[]): number {
  const target = args[0];
  if (args.length !== 1 || target === undefined || target === '') {
    process.stderr.write('Usage: pnpm catalogue:keygen <private key file>\n');
    return 1;
  }
  if (existsSync(target)) {
    process.stderr.write(`${target} exists already. Nothing was written.\n`);
    return 1;
  }
  const pair = newKeyPair();
  writeFileSync(target, `${pair.privateBase64}\n`, { mode: 0o600 });
  process.stdout.write(
    `Wrote the private key to ${target}.\nPublic key: ${pair.publicBase64}\n`,
  );
  return 0;
}

if (process.argv[1] === fileURLToPath(import.meta.url))
  process.exitCode = main(process.argv.slice(2));
