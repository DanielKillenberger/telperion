import { spawnSync } from 'node:child_process';
import { chmodSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { CHECKS, buildArgs, checkArgs, cleanEnv, formatSummary, runChecks } from './check-pins.mjs';

describe('check-pins', () => {
  it('names all four parameter pin locations', () => {
    const targets = CHECKS.map(c => c.target).join('\n');
    expect(targets).toContain('docs/generation-limits-inventory.json');
    expect(targets).toContain('docs/parameters.md');
    expect(targets).toContain('src/browser/parameters.generated.ts');
    expect(targets).toContain('catalogue_identity');
    expect(targets).toContain('retire_bit_identity');
  });

  it('strips TELPERION_WRITE_REFERENCE so it never re-pins by itself', () => {
    const seen = [];
    const outcome = runChecks((args, env) => {
      seen.push({ args, writeRef: env.TELPERION_WRITE_REFERENCE });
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
    expect(calls).toEqual([buildArgs(), ...CHECKS.map(checkArgs)]);
    const summary = formatSummary(outcome);
    expect(summary).toContain('pins: 2 of 4 stale:');
    expect(summary).toContain('docs/generation-limits-inventory.json');
    expect(summary).toContain('crates/telperion-core/tests/retire_bit_identity.rs');
    expect(summary).toContain('renew:');
    expect(summary).not.toContain('docs/parameters.md');
    expect(summary).not.toContain('catalogue_identity');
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
      const script = fileURLToPath(new URL('./check-pins.mjs', import.meta.url));
      const run = spawnSync(process.execPath, [script], {
        encoding: 'utf8',
        maxBuffer: 16 * 1024 * 1024,
        env: { ...process.env, PATH: `${dir}:${process.env.PATH}` },
      });
      expect(run.status).toBe(1);
      expect(run.stderr).toContain('pins: 4 of 4 stale:');
      for (const check of CHECKS) {
        expect(run.stderr).toContain(`STALE  ${check.target}`);
        expect(run.stderr).toContain(`- ${check.target}`);
      }
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
