import { describe, expect, it } from 'vitest';
import {
  buildCatalogue,
  parseChecksums,
  parseOptions,
  sha256,
} from '../../tools/catalogue/build.ts';
import { FormatStop, parseCatalogue } from '../../tools/catalogue/format.ts';
import {
  newKeyPair,
  privateKeyFrom,
  publicBase64Of,
  publicKeyFrom,
  signatureMatches,
  signatureText,
} from '../../tools/catalogue/keys.ts';

const text = (value: string) => new TextEncoder().encode(value);

describe('the catalogue tools', () => {
  it('sign the exact bytes, and a changed byte fails the check', () => {
    const pair = newKeyPair();
    const key = privateKeyFrom(pair.privateBase64);
    expect(publicBase64Of(key)).toBe(pair.publicBase64);
    const bytes = text('{"format": 1}\n');
    const signature = signatureText(bytes, key);

    expect(
      signatureMatches(bytes, signature, publicKeyFrom(pair.publicBase64)),
    ).toBe(true);
    expect(
      signatureMatches(
        text('{"format": 2}\n'),
        signature,
        publicKeyFrom(pair.publicBase64),
      ),
    ).toBe(false);
  });

  it('list every file of the release with its checksum, and the checksum file', async () => {
    const files: Record<string, string> = {
      'install_engine.py': 'script',
      'requirements.txt': 'reqs',
    };
    const sums = Object.entries(files)
      .map(([name, body]) => `${sha256(text(body))}  ${name}`)
      .join('\n');
    const download = async (url: string) => {
      const name = url.split('/').at(-1)!;
      return text(name === 'SHA256SUMS' ? sums : files[name]!);
    };

    const catalogue = await buildCatalogue(
      {
        engine: '0.2.0a14',
        sequence: 4,
        out: 'x',
        published: '2026-12-15T00:00:00Z',
      },
      download,
    );

    const engine = catalogue.programs[0]!;
    expect(engine.version).toBe('0.2.0a14');
    expect(engine.files.map((file) => file.name)).toEqual([
      'install_engine.py',
      'requirements.txt',
      'SHA256SUMS',
    ]);
    expect(engine.files[2]!.sha256).toBe(sha256(text(sums)));
    expect(engine.files[0]!.url).toBe(
      'https://github.com/PeterPontbriand/investment-analysis-engine/releases/download/v0.2.0a14/install_engine.py',
    );
  });

  it('refuse a file that differs from the checksum file', async () => {
    const sums = `${sha256(text('script'))}  install_engine.py`;
    const download = async (url: string) =>
      text(url.endsWith('SHA256SUMS') ? sums : 'changed');

    await expect(
      buildCatalogue(
        { engine: '0.2.0a14', sequence: 1, out: 'x', published: 'p' },
        download,
      ),
    ).rejects.toThrow(FormatStop);
  });

  it('read options and checksum lines', () => {
    expect(
      parseOptions(
        ['--engine', '1.0.0', '--sequence', '2', '--out', 'c.json'],
        new Date(0),
      ),
    ).toEqual({
      engine: '1.0.0',
      sequence: 2,
      out: 'c.json',
      published: '1970-01-01T00:00:00Z',
    });
    expect(() => parseOptions(['--engine', '1.0.0'], new Date(0))).toThrow(
      FormatStop,
    );
    expect(parseChecksums(`${'A'.repeat(64)} *a.whl\n`).get('a.whl')).toBe(
      'a'.repeat(64),
    );
    expect(() => parseChecksums('nonsense')).toThrow(FormatStop);
  });

  it('refuse an unsafe or wrong catalogue', () => {
    const good = {
      format: 1,
      sequence: 1,
      published: 'p',
      programs: [
        {
          id: 'engine',
          name: 'E',
          version: '0.2.0a14',
          files: [{ name: 'a', url: 'https://x/a', sha256: 'a'.repeat(64) }],
        },
      ],
    };
    expect(parseCatalogue(JSON.stringify(good)).sequence).toBe(1);
    for (const change of [
      { format: 2 },
      { programs: [{ ...good.programs[0]!, version: 'newest' }] },
      {
        programs: [
          {
            ...good.programs[0]!,
            files: [{ name: '../a', url: 'https://x', sha256: 'a'.repeat(64) }],
          },
        ],
      },
      {
        programs: [
          {
            ...good.programs[0]!,
            files: [{ name: 'a', url: 'http://x', sha256: 'a'.repeat(64) }],
          },
        ],
      },
    ])
      expect(() =>
        parseCatalogue(JSON.stringify({ ...good, ...change })),
      ).toThrow(FormatStop);
  });
});
