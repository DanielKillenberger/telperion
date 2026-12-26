import { spawnSync } from 'node:child_process';
import { chmodSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { CHECKS, buildCommand, cleanEnv, formatSummary, runChecks, withDigests } from './check-pins.mjs';

describe('check-pins', () => {
  it('names every place a parameter row is pinned', () => {
    const targets = CHECKS.map(c => c.target).join('\n');
    expect(targets).toContain('docs/generation-limits-inventory.json');
    expect(targets).toContain('docs/parameters.md');
    expect(targets).toContain('src/browser/parameters.generated.ts');
    expect(targets).toContain('catalogue_identity');
    expect(targets).toContain('retire_bit_identity');
    expect(targets).toContain('src/browser/presets.generated.ts');
    // And every place a grown tree is.
    for (const pinned of ['crown_tests.rs', 'umbellate_tests.rs', 'fluting_dormancy_tests.rs']) expect(targets).toContain(pinned);
    expect(CHECKS.map(c => c.run.join(' '))).toContain('cargo test --profile ci -p telperion-core --lib catalogue::tests');
    expect(buildCommand().join(' ')).toBe('cargo test --profile ci -p telperion-core --no-run --lib --test generation_limit_guard ' +
      '--test parameter_reference --test catalogue_identity --test retire_bit_identity');
  });

  it('writes each digest that moved in the style it had, and no other', () => {
    const source = `// 0x00000000000000ff was
(A, 0xf387_dd00_9fb8_f091), // 60
(B, 15_170_261_419_992_021_111), (C, 0x2fb1a45143e7a10e), (D, 0x0000000000000000), (E, 0x0000000000000000)`;
    const output = `moved:
pin 0xf387dd009fb8f091 is now 0x00000000000000ab: A at 80
pin ${'0x' + 15170261419992021111n.toString(16)} is now 0x00000000000f4240: B
pin 0x2fb1a45143e7a10e is now 0x1111111111111111: C
pin 0x0000000000000000 is now 0x2222222222222222: D`;
    expect(withDigests(source, output)).toBe(`// 0x00000000000000ff was
(A, 0x0000_0000_0000_00ab), // 60
(B, 1_000_000), (C, 0x1111111111111111), (D, 0x0000000000000000), (E, 0x0000000000000000)`);
    expect(withDigests(source, 'test result: ok')).toBe(source);
  });

  it('strips TELPERION_WRITE_REFERENCE so it never re-pins by itself', () => {
    const seen = [];
    const outcome = runChecks((command, env) => {
      seen.push({ command, writeRef: env.TELPERION_WRITE_REFERENCE });
      return { status: 0, stdout: '', stderr: '' };
    }, { PATH: '/usr/bin', TELPERION_WRITE_REFERENCE: '1' });

    expect(outcome.ok).toBe(true);
    expect(seen).toHaveLength(1 + CHECKS.length);
    expect(seen.every(s => s.writeRef === undefined)).toBe(true);
    expect(cleanEnv({ TELPERION_WRITE_REFERENCE: '1', KEEP: 'yes' })).toEqual({ KEEP: 'yes' });
  });

  it('runs every check even when earlier checks fail and lists every stale target with renewal', () => {
    const calls = [];
    const outcome = runChecks((args) => {
      calls.push(args);
      if (args.includes('--no-run')) return { status: 0, stdout: '', stderr: '' };
      if (args.includes('generation_limit_guard') || args.includes('retire_bit_identity')) {
        return { status: 101, stdout: 'failed details', stderr: '' };
      }
      return { status: 0, stdout: 'ok', stderr: '' };
    });

    expect(outcome.ok).toBe(false);
    expect(calls).toEqual([buildCommand(), ...CHECKS.map(c => c.run)]);
    const summary = formatSummary(outcome);
    expect(summary).toContain('pins: 2 of 9 stale:');
    expect(summary).toContain('docs/generation-limits-inventory.json');
    expect(summary).toContain('crates/telperion-core/tests/retire_bit_identity.rs');
    expect(summary).toContain('renew:');
    expect(summary).not.toContain('docs/parameters.md');
    expect(summary).not.toContain('catalogue_identity');
    expect(summary).not.toContain('presets.generated.ts');
  });

  it('stops cleanly when compilation fails without claiming pins are stale', () => {
    const calls = [];
    const outcome = runChecks((args) => {
      calls.push(args);
      return { status: 101, stdout: '', stderr: 'error[E0425]: cannot find value' };
    });

    expect(outcome.ok).toBe(false);
    expect(calls).toHaveLength(1);
    expect(formatSummary(outcome)).toContain('build failed; no checks ran');
  });

  it('drains large piped failure reports without losing the summary', () => {
    const dir = mkdtempSync(join(tmpdir(), 'telperion-pins-'));
    try {
      const fakeCargo = join(dir, 'cargo');
      writeFileSync(
        fakeCargo,
        '#!/bin/sh\n' +
          'for a in "$@"; do [ "$a" = "--no-run" ] && exit 0; done\n' +
          'node -e "process.stdout.write(\'x\'.repeat(120000) + \'\\n\')"\n' +
          'exit 101\n',
      );
      chmodSync(fakeCargo, 0o755);
      // The script's own `node` is this process's; the one it starts is a stand-in too.
      writeFileSync(join(dir, 'node'), `#!/bin/sh\ncase "$1" in *build-wasm.mjs) exit 1 ;; esac\nexec "${process.execPath}" "$@"\n`);
      chmodSync(join(dir, 'node'), 0o755);
      const script = fileURLToPath(new URL('./check-pins.mjs', import.meta.url));
      const run = spawnSync(process.execPath, [script], {
        encoding: 'utf8',
        maxBuffer: 16 * 1024 * 1024,
        env: { ...process.env, PATH: `${dir}:${process.env.PATH}` },
      });
      expect(run.status).toBe(1);
      expect(run.stderr).toContain('pins: 9 of 9 stale:');
      for (const check of CHECKS) {
        expect(run.stderr).toContain(`STALE  ${check.target}`);
        expect(run.stderr).toContain(`- ${check.target}`);
      }
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
