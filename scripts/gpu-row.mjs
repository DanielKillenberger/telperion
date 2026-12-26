import { execFile, spawn } from 'node:child_process';
import { appendFile, readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';

/* One scorecard row inside `telperion-heavy --share` (fn-259 R4):
 *
 *   telperion-heavy 8 --share --gpu 3 -- node scripts/gpu-row.mjs <rows.jsonl> -- <probe command...>
 *
 * Sets `TELPERION_QUIET=1` on the probe so timed probes (such as `frames`)
 * pause sibling scopes via `telperion-heavy quiet` only around their timed
 * views, leaving the card shared during tree growth and shader/mesh builds.
 * Appends one JSON line: the probe's own JSON under `probe` (null when it
 * printed none), its exit code, the GPU state at the start and the end, and
 * `valid` (false if the probe failed, emitted no JSON, lacked `quiet: true`
 * confirmation on any timed view, or had a cut-short/disturbed/contended view).
 * Memory-only rows (`one_build: true, views: null`) require no quiet window.
 */
const run = promisify(execFile);

/** @typedef {{ pid: number, mib: number, command: string }} App */

/** Every process on the card with its memory and command line. @returns {Promise<App[]>} */
async function apps() {
  const { stdout } = await run('nvidia-smi', [
    '--query-compute-apps=pid,used_memory',
    '--format=csv,noheader,nounits',
  ]);
  const rows = stdout.trim().split('\n').filter(Boolean);
  return Promise.all(
    rows.map(async row => {
      const [pid, mib] = row.split(',').map(s => Number(s.trim()));
      return { pid, mib, command: await commandOf(pid) };
    }),
  );
}

async function commandOf(/** @type {number} */ pid) {
  const raw = await readFile(`/proc/${pid}/cmdline`, 'latin1').catch(() => '');
  return raw.replaceAll('\0', ' ').trim().slice(0, 160) || '(exited before read)';
}

/** The card's memory and use, and every process on it. */
async function gpuState() {
  const { stdout } = await run('nvidia-smi', [
    '--query-gpu=memory.free,memory.used,memory.total,utilization.gpu',
    '--format=csv,noheader,nounits',
  ]);
  const [free, used, total, util] = stdout.trim().split(',').map(s => Number(s.trim()));
  return { free_mib: free, used_mib: used, total_mib: total, utilization: util, apps: await apps() };
}

/** Runs the probe with `TELPERION_QUIET=1` and resolves with its output, exit code and ending GPU state. */
async function probe(/** @type {string[]} */ command) {
  const child = spawn(command[0], command.slice(1), {
    stdio: ['ignore', 'pipe', 'inherit'],
    env: { ...process.env, TELPERION_QUIET: '1' },
  });
  let out = '';
  child.stdout.on('data', d => (out += d));
  const exit = await new Promise(resolve => child.once('close', code => resolve(code ?? 1)));
  const end = await gpuState();
  return { out, exit, end };
}

/**
 * Whether a parsed probe JSON has valid views: timed probes must positively
 * confirm `quiet: true` on every view with no `quiet_error` and a valid timing
 * verdict; memory-only `one_build: true, views: null` rows still pass.
 */
export function viewsValid(/** @type {any} */ measured) {
  if (!measured || typeof measured !== 'object') return false;
  if (measured.one_build === true && measured.views === null) return true;
  if (!Array.isArray(measured.views) || measured.views.length === 0) return false;
  return measured.views.every(
    v => v?.quiet === true && !v?.quiet_error && (!v?.timing || v.timing.verdict === 'valid'),
  );
}

function parse(/** @type {string} */ out) {
  const last = out.trim().split('\n').at(-1);
  try {
    return last ? JSON.parse(last) : null;
  } catch {
    return null;
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [rows, dashes, ...command] = process.argv.slice(2);
  if (!rows || dashes !== '--' || !command.length) {
    console.error('usage: node scripts/gpu-row.mjs <rows.jsonl> -- <probe command...>');
    process.exit(2);
  }
  const start = await gpuState();
  const result = await probe(command);
  const measured = parse(result.out);
  const valid = result.exit === 0 && measured !== null && viewsValid(measured);
  const row = {
    command: command.join(' '),
    exit: result.exit,
    mode: 'quiet',
    valid,
    foreign: [],
    gpu_start: start,
    gpu_end: result.end,
    probe: measured,
  };
  await appendFile(rows, `${JSON.stringify(row)}\n`);
  console.error(`gpu-row: valid ${row.valid}, exit ${row.exit}, mode ${row.mode}`);
  process.exitCode = result.exit;
}
