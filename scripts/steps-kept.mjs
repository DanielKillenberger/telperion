import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

/* What lets the grown trees' steps (tests/browser/three-steps.mjs) be measured
 * in parts: which trees a run is asked for, the readings kept between runs, and
 * the graphics card held for one tree at a time. */

/** Of a species' `count` trees, those `asked` for: `0-3`, `0,5,7`, `none`, or all.
 * @param {string | undefined} asked @param {number} count @returns {number[]} */
export function seedsOf(asked, count) {
  const all = Array.from({ length: count }, (_, k) => k);
  if (!asked) return all;
  if (asked === 'none') return [];
  const named = asked.split(',').flatMap(part => {
    const [, from, to = from] = /^(\d+)(?:-(\d+))?$/.exec(part) ?? [];
    const found = all.filter(k => k >= Number(from) && k <= Number(to));
    if (!found.length || Number(to) >= count) throw Error(`STEPS_SEEDS=${asked}: name trees 0 to ${count - 1}, as in 0-3 or 0,5,7, or none`);
    return found;
  });
  return [...new Set(named)].sort((a, b) => a - b);
}

/** Whether a line on the browser's console says that a picture is not to be
 * trusted. Three.js and WebGPU only say so there, memory that ran out included.
 * @param {string} text */
export const complains = text => /THREE\.|shader|GLSL|out.of.memory|(context|device) (was )?lost|\[Invalid |INVALID_[A-Z]|GL ERROR|framebuffer/i.test(text);

/** Why a reading does not count: what the browser said meanwhile, or a value
 * that is no number, by its place. Empty for a sound one.
 * @param {unknown} reading @param {string[]} said @returns {string} */
export function unsound(reading, said) {
  if (said.length) return `the browser reported ${said[0]}`;
  /** @param {unknown} value @param {string} at @returns {string} */
  const look = (value, at) => {
    if (typeof value === 'number') return Number.isFinite(value) ? '' : `${at} is ${value}`;
    if (!value || typeof value !== 'object') return '';
    for (const [name, inner] of Object.entries(value)) {
      const found = look(inner, at ? `${at}.${name}` : name);
      if (found) return found;
    }
    return '';
  };
  return look(reading, '');
}

const git = (/** @type {string[]} */ ...args) => execFileSync('git', args, { encoding: 'utf8' }).trim();
/** The commit the checkout stands at, or nothing where a file differs from it. */
export const commitOf = (run = git) => run('status', '--porcelain', '--', '.', ':!.flow') ? '' : run('rev-parse', 'HEAD');

/** Readings kept in `folder` for one `commit`, each under all it was read with.
 * Without a commit nothing is kept, nor once `now` names another.
 * @param {string} commit @param {string} folder @param {() => string} now */
export function keeper(commit, folder = fileURLToPath(new URL('../.flow/tmp/steps/', import.meta.url)), now = commitOf) {
  const file = (/** @type {object} */ settings) => {
    const all = JSON.stringify({ commit, ...settings });
    return { all, path: `${folder}/${createHash('sha256').update(all).digest('hex').slice(0, 24)}.json` };
  };
  return {
    /** @param {object} settings */
    find(settings) {
      if (!commit) return undefined;
      try { return JSON.parse(readFileSync(file(settings).path, 'utf8')).reading; } catch { return undefined; }
    },
    /** @param {object} settings @param {unknown} reading @returns {boolean} whether it was kept */
    keep(settings, reading) {
      if (!commit || now() !== commit) return false;
      const { all, path } = file(settings);
      mkdirSync(folder, { recursive: true });
      writeFileSync(`${path}.${process.pid}`, JSON.stringify({ settings: JSON.parse(all), reading }, null, 1));
      renameSync(`${path}.${process.pid}`, path);
      return true;
    },
  };
}

/** Does `work` while this process alone holds the lock on `path`, which `flock`
 * takes and lets go of even if this process dies. Without a path it only does it.
 * @template T @param {string | undefined} path @param {() => Promise<T>} work @returns {Promise<T>} */
export async function alone(path, work) {
  if (!path) return work();
  const lock = spawn('flock', [path, 'sh', '-c', 'echo held; cat'], { stdio: ['pipe', 'pipe', 'inherit'] });
  const ended = new Promise(done => lock.once('close', done));
  await new Promise((held, not) => {
    lock.stdout.once('data', held);
    lock.once('error', not);
    lock.once('exit', code => not(Error(`flock ${path} ended with ${code}`)));
  });
  try { return await work(); } finally { lock.stdin.end(); await ended; }
}
