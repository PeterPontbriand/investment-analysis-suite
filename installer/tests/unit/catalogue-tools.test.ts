import { describe, expect, it } from 'vitest';
import {
  appPrograms,
  buildCatalogue,
  fileUrl,
  parseApp,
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
        apps: [],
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
        {
          engine: '0.2.0a14',
          sequence: 1,
          out: 'x',
          published: 'p',
          apps: [],
        },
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
      apps: [],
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

  it('list app packages by platform, with a file address for a local file', () => {
    const apps = [
      parseApp('desktop|0.1.0|0.2.0a14|windows-x86_64|/tmp/setup.exe'),
      parseApp(
        'desktop|0.1.0|0.2.0a14|macos-aarch64|/tmp/app.tar.gz|https://example.test/app.tar.gz',
      ),
    ];
    const programs = appPrograms(apps, (path) => text(path));

    expect(programs).toHaveLength(1);
    const desktop = programs[0]!;
    expect(desktop.minimum_engine).toBe('0.2.0a14');
    expect(desktop.files.map((file) => [file.name, file.platforms])).toEqual([
      ['setup.exe', ['windows-x86_64']],
      ['app.tar.gz', ['macos-aarch64']],
    ]);
    expect(desktop.files[0]!.url).toMatch(
      /^file:\/\/(\/[A-Za-z]:)?\/tmp\/setup\.exe$/,
    );
    expect(desktop.files[1]!.url).toBe('https://example.test/app.tar.gz');
    expect(desktop.files[0]!.sha256).toBe(sha256(text('/tmp/setup.exe')));
    expect(fileUrl('/a/b')).toMatch(/^file:\/\/(\/[A-Za-z]:)?\/a\/b$/);
  });

  it('refuse an app that is neither the desktop nor the suite installer, and two versions', () => {
    expect(() => parseApp('other|1|||/x')).toThrow(FormatStop);
    expect(() => parseApp('desktop|1')).toThrow(FormatStop);
    expect(() =>
      appPrograms(
        [
          parseApp('desktop|0.1.0||linux-x86_64|/x/a'),
          parseApp('desktop|0.2.0||macos-aarch64|/x/b'),
        ],
        () => text('x'),
      ),
    ).toThrow(FormatStop);
  });

  it('accept a file address only in a check catalogue', () => {
    const catalogue = JSON.stringify({
      format: 1,
      sequence: 1,
      published: 'p',
      programs: [
        {
          id: 'desktop',
          name: 'D',
          version: '0.1.0',
          files: [{ name: 'a', url: 'file:///x/a', sha256: 'a'.repeat(64) }],
        },
      ],
    });

    expect(() => parseCatalogue(catalogue)).toThrow(FormatStop);
    expect(parseCatalogue(catalogue, true).programs).toHaveLength(1);
  });
});
