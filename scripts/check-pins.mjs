import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

/* Every place a new or changed parameter row, or a change to how trees grow,
 * moves, checked in one run without stopping at the first fault:
 *
 *   telperion-heavy 4 --threads 2 -- node scripts/check-pins.mjs [--write]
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
 *   write?: 'digests' | 'reference',
 * }} PinCheck
 * @typedef {{ status: number | null, stdout: string, stderr: string, error?: Error }} ExecResult
 * @typedef {(command: string[], env: NodeJS.ProcessEnv) => ExecResult} Runner
 */

/** A command that runs one of the core crate's test targets. */
const core = (/** @type {string[]} */ ...target) => ['cargo', 'test', '--profile', 'ci', '-p', 'telperion-core', ...target];

/**
 * A file of digests, which its tests name when they move (`tests/pins/mod.rs`).
 * @returns {PinCheck}
 */
const digests = (/** @type {string} */ id, /** @type {string} */ file, /** @type {string[]} */ ...target) => ({
  id,
  target: `crates/telperion-core/${file}`,
  run: core(...target),
  renew: 'node scripts/check-pins.mjs --write (a digest of zero by hand), then say beside the pins what moved them',
  write: 'digests',
});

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
    write: 'reference',
  },
  digests('catalogue-identity', 'tests/catalogue_identity.rs', '--test', 'catalogue_identity'),
  digests('retire-bit-identity', 'tests/retire_bit_identity.rs', '--test', 'retire_bit_identity'),
  digests('crown-pins', 'src/pipeline/grow/crown_tests.rs', '--lib', '--',
    'no_relaxation_grows_the_tree_it_grew_before', 'decurrent_rows_match_catalogue_and_are_neutral_at_zero'),
  digests('shoot-law-pins', 'src/pipeline/grow/umbellate_tests.rs', '--lib', 'structs_unchanged_and_shipped_crown_arrest_pinned'),
  digests('drawn-pins', 'src/pipeline/surface/fluting_dormancy_tests.rs', '--lib', 'all_ten_non_fluted_presets_match_their_dormant_baselines'),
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
    write: 'reference',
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

/**
 * `source` with each digest a failed run reports (`tests/pins/mod.rs`) in place
 * of the one it had, in the number style it was written in. One that does not
 * stand exactly once is left as it is.
 */
export function withDigests(/** @type {string} */ source, /** @type {string} */ output) {
  for (const [, was, now] of output.matchAll(/^pin (0x[0-9a-f]+) is now (0x[0-9a-f]+)/gm)) {
    const same = [...source.matchAll(/\b(?:0x[0-9a-f_]+|\d[\d_]*)\b/g)].filter(([n]) => BigInt(n.replaceAll('_', '')) === BigInt(was));
    if (same.length !== 1) continue;
    const [{ 0: old, index }] = same;
    const hex = old.startsWith('0x');
    let text = hex ? now.slice(2) : BigInt(now).toString();
    if (old.includes('_')) text = text.replace(hex ? /\B(?=(.{4})+$)/g : /\B(?=(.{3})+$)/g, '_');
    source = source.slice(0, index) + (hex ? '0x' : '') + text + source.slice(index + old.length);
  }
  return source;
}

/** Write what `outcome` found moved, where no person has to judge it. */
function writePins(/** @type {ReturnType<typeof runChecks>} */ outcome, /** @type {Runner} */ exec) {
  for (const { check, ok, output } of outcome.results) {
    if (ok || !check.write) continue;
    if (check.write === 'reference') exec(check.run, { ...process.env, TELPERION_WRITE_REFERENCE: '1' });
    else writeFileSync(root + check.target, withDigests(readFileSync(root + check.target, 'utf8'), output));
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
