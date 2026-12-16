// Ed25519 keys for the catalogue, kept as base64 text: the 32-byte private seed and the 32-byte public key.
import {
  createPrivateKey,
  createPublicKey,
  generateKeyPairSync,
  sign,
  verify,
  type KeyObject,
} from 'node:crypto';

// The fixed DER prefixes that wrap a raw 32-byte Ed25519 key (RFC 8410).
const PRIVATE_PREFIX = Buffer.from('302e020100300506032b657004220420', 'hex');
const PUBLIC_PREFIX = Buffer.from('302a300506032b6570032100', 'hex');

export class KeyStop extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'KeyStop';
  }
}

function raw32(text: string, what: string): Buffer {
  const bytes = Buffer.from(text.trim(), 'base64');
  if (bytes.length !== 32)
    throw new KeyStop(`The ${what} is not 32 bytes of base64.`);
  return bytes;
}

export function privateKeyFrom(seedBase64: string): KeyObject {
  return createPrivateKey({
    key: Buffer.concat([PRIVATE_PREFIX, raw32(seedBase64, 'private key')]),
    format: 'der',
    type: 'pkcs8',
  });
}

export function publicKeyFrom(publicBase64: string): KeyObject {
  return createPublicKey({
    key: Buffer.concat([PUBLIC_PREFIX, raw32(publicBase64, 'public key')]),
    format: 'der',
    type: 'spki',
  });
}

export function publicBase64Of(privateKey: KeyObject): string {
  const der = createPublicKey(privateKey).export({
    format: 'der',
    type: 'spki',
  });
  return der.subarray(PUBLIC_PREFIX.length).toString('base64');
}

export function newKeyPair(): { privateBase64: string; publicBase64: string } {
  const { privateKey } = generateKeyPairSync('ed25519');
  const der = privateKey.export({ format: 'der', type: 'pkcs8' });
  return {
    privateBase64: der.subarray(PRIVATE_PREFIX.length).toString('base64'),
    publicBase64: publicBase64Of(privateKey),
  };
}

// The signature file's text: the base64 signature of the exact bytes, and a line end.
export function signatureText(
  bytes: Uint8Array,
  privateKey: KeyObject,
): string {
  return `${sign(null, bytes, privateKey).toString('base64')}\n`;
}

export function signatureMatches(
  bytes: Uint8Array,
  text: string,
  publicKey: KeyObject,
): boolean {
  return verify(null, bytes, publicKey, Buffer.from(text.trim(), 'base64'));
}
