import { spawn } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

/** Longest single quiet window `telperion-heavy quiet` accepts (R1 probe limit). */
export const MAX_QUIET_SECONDS = 20;

const QUEUE_PROGRAM = 'telperion-heavy';

export class QuietError extends Error {
  /** @param {'cut_short' | 'disturbed' | 'failed'} kind @param {string} message @param {number | null} [code] */
  constructor(kind, message, code = null) {
    super(message);
    this.name = 'QuietError';
    this.kind = kind;
    this.code = code;
  }
}

/** @param {string | undefined} value @returns {'off' | 'required' | 'auto'} */
export function parseMode(value) {
  if (value === '0') return 'off';
  if (value === '1') return 'required';
  return 'auto';
}

/** @param {string} cgroup @returns {string | null} */
export function heavyScopePid(cgroup) {
  for (const line of cgroup.split('\n')) {
    const unit = line.trim().split('/').at(-1) ?? '';
    const match = /^telperion-heavy-(\d+)\.scope$/.exec(unit);
    if (match) return match[1];
  }
  return null;
}

/** @param {string | undefined} state @param {string | undefined} runtime */
export function ticketDirFrom(state, runtime) {
  if (state) return join(state, 'jobs');
  return join(runtime || '/tmp', 'telperion-heavy');
}

/** @param {string} text */
export function ticketIsRunningShared(text) {
  try {
    const t = JSON.parse(text);
    return t?.state === 'running' && t?.card === true && t?.share === true;
  } catch {
    return false;
  }
}

/** Whether this process runs inside a running `telperion-heavy` card scope. */
export async function inSharedQueueScope(env = process.env) {
  if (process.platform !== 'linux' || !env.TELPERION_CARD) return false;
  let cgroup;
  try {
    cgroup = await readFile('/proc/self/cgroup', 'utf8');
  } catch {
    return false;
  }
  const pid = heavyScopePid(cgroup);
  if (!pid) return false;
  const dir = ticketDirFrom(env.TELPERION_HEAVY_STATE, env.XDG_RUNTIME_DIR);
  try {
    return ticketIsRunningShared(await readFile(join(dir, `${pid}.json`), 'utf8'));
  } catch {
    return false;
  }
}

function classifyExit(code, detail) {
  const msg = (fallback) => detail || fallback;
  if (code === 0) return null;
  if (code === 124) return new QuietError('cut_short', `quiet window cut short: ${msg('time limit reached')}`, 124);
  if (code === 75) return new QuietError('disturbed', `quiet window disturbed: ${msg('outside GPU disturbance')}`, 75);
  const tag = code === null ? '' : ` (exit ${code})`;
  return new QuietError('failed', `quiet window failed${tag}: ${msg('unexpected exit')}`, code);
}

/**
 * Acquires a `telperion-heavy quiet --seconds N` window when required (`TELPERION_QUIET=1`)
 * or when auto-detected inside a running `telperion-heavy` card scope.
 * Returns `{ active, release }`; always call `release()` after timing so exit `124`/`75`
 * is checked and siblings thaw immediately.
 */
export async function acquireQuiet(seconds = MAX_QUIET_SECONDS, opts = {}) {
  const program = opts.program ?? QUEUE_PROGRAM;
  const mode = opts.mode ?? parseMode(process.env.TELPERION_QUIET);
  if (mode === 'off') return { active: false, async release() {} };
  if (mode === 'auto' && !(await inSharedQueueScope())) {
    return { active: false, async release() {} };
  }
  if (!Number.isInteger(seconds) || seconds < 1 || seconds > MAX_QUIET_SECONDS) {
    throw new QuietError('failed', `quiet window failed: seconds ${seconds} must be an integer between 1 and ${MAX_QUIET_SECONDS}`);
  }

  const child = spawn(program, ['quiet', '--seconds', String(seconds)], {
    stdio: ['pipe', 'pipe', 'pipe'],
  });
  child.stdin.on('error', () => {});
  let stderr = '';
  child.stderr.setEncoding('utf8');
  child.stderr.on('data', (chunk) => { stderr += chunk; });

  let closed = false;
  let exitCode = null;
  let spawnErr = null;
  const done = new Promise((resolve) => {
    child.once('error', (err) => {
      spawnErr = err;
      closed = true;
      resolve();
    });
    child.once('close', (code) => {
      exitCode = code;
      closed = true;
      resolve();
    });
  });

  const readyLine = await new Promise((resolve) => {
    let buf = '';
    const finish = (line) => {
      child.stdout.off('data', onData);
      child.stdout.off('end', onEnd);
      child.off('error', onErr);
      resolve(line);
    };
    const onData = (chunk) => {
      buf += chunk;
      const nl = buf.indexOf('\n');
      if (nl !== -1) finish(buf.slice(0, nl).trim());
    };
    const onEnd = () => finish(buf.trim());
    const onErr = () => finish(null);
    child.stdout.setEncoding('utf8');
    child.stdout.on('data', onData);
    child.stdout.once('end', onEnd);
    child.once('error', onErr);
  });

  // Drain any further stdout so the child can never block on pipe backpressure.
  child.stdout.resume();

  if (readyLine !== 'quiet') {
    child.stdin.end();
    await done;
    if (spawnErr) {
      throw new QuietError('failed', `quiet window failed: could not start ${program} quiet: ${spawnErr.message}`);
    }
    const detail = stderr.trim() || (readyLine ? `unexpected readiness line ${JSON.stringify(readyLine)}` : 'exited before printing quiet');
    throw classifyExit(exitCode, detail) ?? new QuietError('failed', `quiet window failed (exit ${exitCode}): ${detail}`, exitCode);
  }

  let released = false;
  return {
    active: true,
    async release() {
      if (released) return;
      released = true;
      if (!closed) child.stdin.end();
      await done;
      if (spawnErr) {
        throw new QuietError('failed', `quiet window failed: ${spawnErr.message}`);
      }
      const err = classifyExit(exitCode, stderr.trim());
      if (err) throw err;
    },
  };
}

/** Runs `fn` inside a quiet window and verifies the window held cleanly afterward. */
export async function withQuiet(seconds, fn, opts = {}) {
  const quiet = await acquireQuiet(seconds, opts);
  let value;
  try {
    value = await fn(quiet);
  } catch (err) {
    await quiet.release().catch(() => {});
    throw err;
  }
  await quiet.release();
  return value;
}
