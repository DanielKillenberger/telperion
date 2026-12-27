import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

/* Every place a new or changed parameter row moves, checked in one run without stopping at the first fault:
 *
 *   node scripts/check-pins.mjs [--write]
 *
 * Without `--write` it changes no pin. With it, what moved is written and
 * checked again; a pin that takes a person's judgment stays as it is, named.
 *
 * Reuses `telperion-core`'s own tests under `--profile ci`, and the Wasm build,
 * which refuses a stale `presets.generated.ts` and writes only ignored files.
 */
const root = fileURLToPath(new URL('../', import.meta.url));

/**
 * @typedef {{
 *   id: string,
 *   target: string,
 *   run: string[],
 *   renew: string,
 *   write?: true,
 * }} PinCheck
 * @typedef {{ status: number | null, stdout: string, stderr: string, error?: Error }} ExecResult
 * @typedef {(command: string[], env: NodeJS.ProcessEnv) => ExecResult} Runner
 */

/** A command that runs one of the core crate's test targets. */
const core = (/** @type {string[]} */ ...target) => ['cargo', 'test', '--profile', 'ci', '-p', 'telperion-core', ...target];

/** @type {PinCheck[]} */
export const CHECKS = [
  {
    id: 'generation-limits',
    target: 'docs/generation-limits-inventory.json',
    run: core('--test', 'generation_limit_guard'),
    renew:
      'classify reviewed sites in docs/generation-limits-inventory.json ' +
      '(list sites: cargo test --profile ci -p telperion-core --test generation_limit_guard list_candidates -- --ignored --nocapture)',
  },
  {
    id: 'parameter-reference',
    target: 'docs/parameters.md and src/browser/parameters.generated.ts',
    run: core('--test', 'parameter_reference'),
    renew: 'TELPERION_WRITE_REFERENCE=1 cargo test --profile ci -p telperion-core --test parameter_reference',
    write: true,
  },
  {
    id: 'catalogue-tests',
    target: 'crates/telperion-core/src/catalogue/tests.rs',
    run: core('--lib', 'catalogue::tests'),
    renew: 'update the count or the row the failing test names in crates/telperion-core/src/catalogue/tests.rs',
  },
  {
    id: 'preset-table',
    target: 'src/browser/presets.generated.ts',
    run: ['node', 'scripts/build-wasm.mjs'],
    renew: 'TELPERION_WRITE_REFERENCE=1 node scripts/build-wasm.mjs',
    write: true,
  },
];

/** The command that compiles every core test the checks run, together. */
export function buildCommand() {
  return core('--no-run', '--lib', ...CHECKS.flatMap(c => c.run.includes('--test') ? c.run.slice(-2) : []));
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
  const compiled = exec(buildCommand(), env);
  if (compiled.error || compiled.status !== 0) {
    return {
      ok: false,
      buildError: compiled.error?.message || [compiled.stdout, compiled.stderr].filter(Boolean).join('\n').trim(),
      results: [],
    };
  }
  const results = CHECKS.map(check => {
    const res = exec(check.run, env);
    const ok = !res.error && res.status === 0;
    const output = res.error?.message || [res.stdout, res.stderr].filter(Boolean).join('\n').trim();
    const result = { check, ok, output };
    onResult?.(result);
    return result;
  });
  return { ok: results.every(r => r.ok), buildError: null, results };
}

/** Write what `outcome` found moved, where no person has to judge it. */
function writePins(/** @type {ReturnType<typeof runChecks>} */ outcome, /** @type {Runner} */ exec) {
  for (const { check, ok } of outcome.results) {
    if (ok || !check.write) continue;
    exec(check.run, { ...process.env, TELPERION_WRITE_REFERENCE: '1' });
    console.log(`wrote  ${check.target}`);
  }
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

function defaultExec(/** @type {string[]} */ [program, ...args], /** @type {NodeJS.ProcessEnv} */ env) {
  const res = spawnSync(program, args, { cwd: root, env, encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 });
  return { status: res.status, stdout: res.stdout ?? '', stderr: res.stderr ?? '', error: res.error };
}

/** Check every pin and print each as it comes. */
function report() {
  return runChecks(defaultExec, process.env, ({ check, ok, output }) => {
    if (ok) {
      console.log(`ok     ${check.target}`);
    } else {
      console.error(`STALE  ${check.target}`);
      if (output) console.error(output);
    }
  });
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const asked = process.argv.slice(2);
  if (asked.some(a => a !== '--write')) {
    console.error('usage: node scripts/check-pins.mjs [--write]');
    process.exit(1);
  }
  let outcome = report();
  if (asked.length && outcome.results.some(r => !r.ok && r.check.write)) {
    writePins(outcome, defaultExec);
    outcome = report();
  }
  const summary = formatSummary(outcome);
  if (outcome.ok) {
    console.log(summary);
  } else {
    console.error('\n' + summary);
    process.exitCode = 1;
  }
}
