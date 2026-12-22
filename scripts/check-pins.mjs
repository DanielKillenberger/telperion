import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

/* Every place a new or changed parameter row moves, checked in one run without
 * stopping at the first fault and without re-pinning anything itself:
 *
 *   telperion-heavy 4 --threads 2 -- node scripts/check-pins.mjs
 *
 * Reuses the four existing `telperion-core` tests under `--profile ci`.
 */
const root = fileURLToPath(new URL('../', import.meta.url));

/**
 * @typedef {{
 *   id: string,
 *   target: string,
 *   test: string,
 *   renew: string,
 * }} PinCheck
 * @typedef {{ status: number | null, stdout: string, stderr: string, error?: Error }} ExecResult
 * @typedef {(args: string[], env: NodeJS.ProcessEnv) => ExecResult} Runner
 */

/** @type {PinCheck[]} */
export const CHECKS = [
  {
    id: 'generation-limits',
    target: 'docs/generation-limits-inventory.json',
    test: 'generation_limit_guard',
    renew:
      'classify reviewed sites in docs/generation-limits-inventory.json ' +
      '(list sites: cargo test --profile ci -p telperion-core --test generation_limit_guard list_candidates -- --ignored --nocapture)',
  },
  {
    id: 'parameter-reference',
    target: 'docs/parameters.md and src/browser/parameters.generated.ts',
    test: 'parameter_reference',
    renew: 'TELPERION_WRITE_REFERENCE=1 cargo test --profile ci -p telperion-core --test parameter_reference',
  },
  {
    id: 'catalogue-identity',
    target: 'crates/telperion-core/tests/catalogue_identity.rs',
    test: 'catalogue_identity',
    renew: 'update the reported digest(s) in crates/telperion-core/tests/catalogue_identity.rs with a comment naming the spec',
  },
  {
    id: 'retire-bit-identity',
    target: 'crates/telperion-core/tests/retire_bit_identity.rs',
    test: 'retire_bit_identity',
    renew: 'paste the reported baseline tuple(s) into BASELINES in crates/telperion-core/tests/retire_bit_identity.rs',
  },
];

/** Build arguments for compiling all four pin-check binaries together. */
export function buildArgs() {
  return [
    'test', '--profile', 'ci', '-p', 'telperion-core', '--no-run',
    ...CHECKS.flatMap(c => ['--test', c.test]),
  ];
}

/** Test arguments for running one pin check. */
export function checkArgs(/** @type {PinCheck} */ check) {
  return ['test', '--profile', 'ci', '-p', 'telperion-core', '--test', check.test, '--no-fail-fast'];
}

/** Child environment with `TELPERION_WRITE_REFERENCE` removed so nothing re-pins itself. */
export function cleanEnv(/** @type {NodeJS.ProcessEnv} */ base = process.env) {
  const env = { ...base };
  delete env.TELPERION_WRITE_REFERENCE;
  return env;
}

/**
 * Compile and run every check, continuing past failures.
 * @param {Runner} exec
 * @param {NodeJS.ProcessEnv} [baseEnv]
 * @param {(result: { check: PinCheck, ok: boolean, output: string }) => void} [onResult]
 */
export function runChecks(exec, baseEnv = process.env, onResult) {
  const env = cleanEnv(baseEnv);
  const compiled = exec(buildArgs(), env);
  if (compiled.error || compiled.status !== 0) {
    return {
      ok: false,
      buildError: compiled.error?.message || [compiled.stdout, compiled.stderr].filter(Boolean).join('\n').trim(),
      results: [],
    };
  }
  const results = CHECKS.map(check => {
    const res = exec(checkArgs(check), env);
    const ok = !res.error && res.status === 0;
    const output = res.error?.message || [res.stdout, res.stderr].filter(Boolean).join('\n').trim();
    const result = { check, ok, output };
    onResult?.(result);
    return result;
  });
  return { ok: results.every(r => r.ok), buildError: null, results };
}

/** One short summary block naming every stale check and how to renew it. */
export function formatSummary(/** @type {ReturnType<typeof runChecks>} */ outcome) {
  if (outcome.buildError !== null) {
    return `pins: build failed; no checks ran\n${outcome.buildError}`;
  }
  const stale = outcome.results.filter(r => !r.ok);
  if (stale.length === 0) {
    return `pins: all ${outcome.results.length} current`;
  }
  const lines = [`pins: ${stale.length} of ${outcome.results.length} stale:`];
  for (const { check } of stale) {
    lines.push(`- ${check.target}`);
    lines.push(`  renew: ${check.renew}`);
  }
  return lines.join('\n');
}

function defaultExec(/** @type {string[]} */ args, /** @type {NodeJS.ProcessEnv} */ env) {
  const res = spawnSync('cargo', args, { cwd: root, env, encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 });
  return { status: res.status, stdout: res.stdout ?? '', stderr: res.stderr ?? '', error: res.error };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const outcome = runChecks(defaultExec, process.env, ({ check, ok, output }) => {
    if (ok) {
      console.log(`ok     ${check.target}`);
    } else {
      console.error(`STALE  ${check.target}`);
      if (output) console.error(output);
    }
  });
  if (outcome.buildError !== null) {
    console.error(formatSummary(outcome));
    process.exitCode = 1;
  } else {
    const summary = formatSummary(outcome);
    if (outcome.ok) {
      console.log(summary);
    } else {
      console.error('\n' + summary);
      process.exitCode = 1;
    }
  }
}
