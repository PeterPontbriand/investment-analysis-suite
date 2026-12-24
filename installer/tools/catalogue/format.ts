// The catalogue format, version 1. The Rust side (src-tauri/src/catalogue.rs) reads the same rules.
export const FORMAT = 1;

export const PLATFORMS = [
  'windows-x86_64',
  'windows-aarch64',
  'macos-x86_64',
  'macos-aarch64',
  'linux-x86_64',
  'linux-aarch64',
] as const;

export type CatalogueFile = {
  name: string;
  url: string;
  sha256: string;
  platforms?: string[];
};

export type Program = {
  id: string;
  name: string;
  version: string;
  minimum_engine?: string;
  files: CatalogueFile[];
};

export type Catalogue = {
  format: number;
  sequence: number;
  published: string;
  programs: Program[];
};

export class FormatStop extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'FormatStop';
  }
}

// The short spelling of a pre-release (`1.0.0rc1`) and the semantic-version spelling (`1.0.0-rc.1`) that Tauri requires.
const VERSION = /^\d+(\.\d+)*((a|b|rc)\d+|-(alpha|beta|rc)\.\d+)?$/;
const SHA256 = /^[0-9a-f]{64}$/;

export function isSafeFileName(name: string): boolean {
  return (
    name !== '' &&
    !name.startsWith('.') &&
    !/[/\\:]/.test(name) &&
    // eslint-disable-next-line no-control-regex
    !/[\u0000-\u001f\u007f]/.test(name)
  );
}

// Reads a catalogue and stops at the first field that breaks the format.
// `allowFileUrls` is for check catalogues that list local files; a release catalogue never does.
export function parseCatalogue(text: string, allowFileUrls = false): Catalogue {
  const value = JSON.parse(text) as Catalogue;
  if (value.format !== FORMAT)
    throw new FormatStop(
      `The catalogue has format ${value.format}, not ${FORMAT}.`,
    );
  if (!Number.isSafeInteger(value.sequence) || value.sequence < 0)
    throw new FormatStop('The sequence is not a whole number.');
  if (typeof value.published !== 'string')
    throw new FormatStop('The catalogue has no publication time.');
  const ids = new Set<string>();
  for (const program of value.programs) {
    if (program.id === '' || ids.has(program.id))
      throw new FormatStop(
        `The program identifier "${program.id}" is empty or repeated.`,
      );
    ids.add(program.id);
    if (!VERSION.test(program.version))
      throw new FormatStop(
        `${program.id} has the version "${program.version}".`,
      );
    if (program.minimum_engine && !VERSION.test(program.minimum_engine))
      throw new FormatStop(
        `${program.id} has the minimum engine "${program.minimum_engine}".`,
      );
    const names = new Set<string>();
    for (const file of program.files) {
      if (!isSafeFileName(file.name) || names.has(file.name))
        throw new FormatStop(`${program.id} has the file name "${file.name}".`);
      names.add(file.name);
      if (
        !file.url.startsWith('https://') &&
        !(allowFileUrls && file.url.startsWith('file://'))
      )
        throw new FormatStop(`${file.url} is not an HTTPS address.`);
      if (!SHA256.test(file.sha256))
        throw new FormatStop(`${file.name} has no lowercase SHA-256.`);
      for (const platform of file.platforms ?? [])
        if (!(PLATFORMS as readonly string[]).includes(platform))
          throw new FormatStop(
            `${file.name} names the unknown platform "${platform}".`,
          );
    }
  }
  return value;
}

// The text that is signed: two-space JSON and a line end.
export function catalogueText(catalogue: Catalogue): string {
  return `${JSON.stringify(catalogue, null, 2)}\n`;
}
