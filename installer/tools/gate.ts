// `pnpm gate`: every check that CI runs on the suite installer, in order. It stops at the first failure and keeps
// the whole output in gate-output.txt. The real install of the engine is not part of it: CI runs it, and
// `cargo test -- --ignored a_real` runs it by hand.
import { spawnSync } from 'node:child_process';
import { appendFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(fileURLToPath(new URL('..', import.meta.url)));
const shell = join(root, 'src-tauri');
const output = join(root, 'gate-output.txt');

type Step = { name: string; command: string; args: string[]; cwd: string };

const pnpm = process.platform === 'win32' ? 'pnpm.cmd' : 'pnpm';
const steps: Step[] = [
  { name: 'ESLint', command: pnpm, args: ['lint'], cwd: root },
  { name: 'Prettier', command: pnpm, args: ['format:check'], cwd: root },
  { name: 'vue-tsc', command: pnpm, args: ['typecheck'], cwd: root },
  { name: 'Vitest', command: pnpm, args: ['test'], cwd: root },
  { name: 'Build the screens', command: pnpm, args: ['build'], cwd: root },
  { name: 'cargo fmt', command: 'cargo', args: ['fmt', '--check'], cwd: shell },
  {
    name: 'cargo clippy',
    command: 'cargo',
    args: ['clippy', '--locked', '--all-targets', '--', '-D', 'warnings'],
    cwd: shell,
  },
  {
    name: 'cargo clippy (check build)',
    command: 'cargo',
    args: [
      'clippy',
      '--locked',
      '--all-targets',
      '--features',
      'test-catalogue',
      '--',
      '-D',
      'warnings',
    ],
    cwd: shell,
  },
  {
    name: 'cargo test',
    command: 'cargo',
    args: ['test', '--locked'],
    cwd: shell,
  },
];

function main(): number {
  writeFileSync(output, '');
  const results: string[] = [];
  for (const step of steps) {
    const started = Date.now();
    const run = spawnSync(step.command, step.args, {
      cwd: step.cwd,
      encoding: 'utf8',
      shell: process.platform === 'win32',
    });
    const text = `$ ${step.command} ${step.args.join(' ')}\n${run.stdout ?? ''}${run.stderr ?? ''}${run.error ? `${run.error.message}\n` : ''}`;
    process.stdout.write(text);
    appendFileSync(output, text);
    const seconds = ((Date.now() - started) / 1000).toFixed(1);
    const passed = run.status === 0;
    results.push(
      `${passed ? 'passed' : 'FAILED'}  ${seconds.padStart(6)} s  ${step.name}`,
    );
    if (!passed) break;
  }
  const summary = `\n${results.join('\n')}\n${output}\n`;
  process.stdout.write(summary);
  appendFileSync(output, summary);
  return results.every((line) => line.startsWith('passed')) &&
    results.length === steps.length
    ? 0
    : 1;
}

process.exitCode = main();
