import { execFile } from 'node:child_process';
import { mkdtemp, readdir, readFile, rm, stat } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { measure as growthPath } from './growth-path.mjs';

/* Every shipped Wasm module and package script against the two limits in
 * artifact-budgets.json (docs/principles.md), measured on the package CI
 * built (npm run build). Run after the build; it builds nothing itself.
 *
 *   node scripts/artifact-budgets.mjs
 *
 * The ceiling holds everywhere. The per-PR growth limit holds on a pull
 * request, whose job builds the PR merged onto its base branch. The base is
 * the newest master run of tests.yml that kept a `package` artifact, green or
 * not, at or before the commit the PR was merged onto. When that commit has
 * no package yet, the message says how many commits back the base is, because
 * their growth counts too. With no such run the job warns that growth was not
 * checked and holds the ceilings alone; any other lookup failure fails it.
 */
const root = new URL('../', import.meta.url);
const run = promisify(execFile);

/**
 * @typedef {{ path: string, ceilingBytes: number, reason: string }} Artifact
 * @typedef {{ recipe: string, growthPercent: number, artifacts: Artifact[] }} Budgets
 * @typedef {Record<string, number>} Sizes
 * @typedef {{ label: string, sizes: Sizes }} Base
 * @typedef {{ id: number, sha: string, url: string }} Run
 * @typedef {{
 *   runs(page: number): Promise<Run[]>,
 *   commitsBack(sha: string, onto: string): Promise<number | null>,
 *   packageSizes(runId: number, paths: string[]): Promise<Sizes | 'none' | 'expired'>,
 * }} BaseReader
 */

const percent = (/** @type {number} */ x) => `${(100 * x).toFixed(1)}%`;

/**
 * Every artifact missing, over its ceiling, or grown past the share over
 * `base` without a declaration, as one line each.
 * @param {Budgets} budgets
 * @param {Sizes} sizes
 * @param {{ base?: Base | null, declared?: Set<string> }} [pr]
 */
export function check(budgets, sizes, { base = null, declared = new Set() } = {}) {
  const fails = [];
  for (const { path, ceilingBytes, reason } of budgets.artifacts) {
    const size = sizes[path];
    if (size === undefined) {
      fails.push(`${path}: not built by the recipe (${budgets.recipe})`);
      continue;
    }
    if (size > ceilingBytes) {
      fails.push(`${path}: ${size} bytes, over its ceiling ${ceilingBytes} (${reason}); crossing a ceiling is an owner decision`);
    }
    const from = base?.sizes[path];
    if (from === undefined || declared.has(path)) continue;
    // Integer bytes on both sides: exactly the share passes, one byte more fails.
    if (100 * (size - from) > budgets.growthPercent * from) {
      fails.push(`${path}: ${size} bytes, +${percent(size / from - 1)} over ${from} on the base ${base?.label}, above the ${budgets.growthPercent}% growth share per PR; name ${basename(path)} in the PR's Decisions section, or shrink the artifact`);
    }
  }
  return fails;
}

const basename = (/** @type {string} */ path) => path.slice(path.lastIndexOf('/') + 1);

/**
 * The artifacts a PR body's `## Decisions` section names by file name.
 * @param {Budgets} budgets
 * @param {string} body
 */
export function declaredGrowth(budgets, body) {
  const section = /^##[ \t]+Decisions[ \t]*$([\s\S]*?)(?=^##\s|(?![\s\S]))/m.exec((body ?? '').replace(/\r\n/g, '\n'))?.[1] ?? '';
  const names = (/** @type {string} */ path) =>
    new RegExp(`(^|[^\\w.-])${basename(path).replace(/\./g, '\\.')}(?![\\w-])`).test(section);
  return new Set(budgets.artifacts.map(a => a.path).filter(names));
}

/**
 * The newest master run at `onto` or an ancestor of it that holds a package,
 * measured; null when there is none. Runs come newest first, a page at a
 * time. A run cancelled or failed before its upload has none and is passed
 * over. Artifacts expire by age, so the first expired one ends the search:
 * every older run's has expired too.
 * @param {BaseReader} reader
 * @param {string} onto the master commit the pull request was merged onto
 * @param {string[]} paths
 * @returns {Promise<Base | null>}
 */
export async function findBase(reader, onto, paths) {
  for (let page = 1; ; page++) {
    const runs = await reader.runs(page);
    if (runs.length === 0) return null;
    for (const { id, sha, url } of runs) {
      const back = await reader.commitsBack(sha, onto);
      if (back === null) continue;
      const sizes = await reader.packageSizes(id, paths);
      if (sizes === 'none') continue;
      if (sizes === 'expired') return null;
      const older = back ? `, ${back} commit${back === 1 ? '' : 's'} before ${onto.slice(0, 8)}, which this PR is merged onto; growth in between counts here too` : '';
      return { label: `${sha.slice(0, 8)} (${url}${older})`, sizes };
    }
  }
}

/**
 * The live reader: tests.yml's master runs through the GitHub API.
 * @param {string} repo
 * @returns {BaseReader}
 */
export function githubReader(repo) {
  const gh = async (/** @type {string[]} */ ...args) => (await run('gh', args, { maxBuffer: 1 << 26 })).stdout.trim();
  return {
    async runs(page) {
      const rows = await gh('api', `repos/${repo}/actions/workflows/tests.yml/runs?branch=master&event=push&per_page=100&page=${page}`,
        '--jq', '.workflow_runs[] | [.id, .head_sha, .html_url] | @tsv');
      return rows.split('\n').filter(Boolean).map(row => {
        const [id, sha, url] = row.split('\t');
        return { id: Number(id), sha, url };
      });
    },
    async commitsBack(sha, onto) {
      const [status, ahead] = (await gh('api', `repos/${repo}/compare/${sha}...${onto}`, '--jq', '[.status, .ahead_by] | @tsv')).split('\t');
      return status === 'ahead' || status === 'identical' ? Number(ahead) : null;
    },
    async packageSizes(runId, paths) {
      const state = await gh('api', `repos/${repo}/actions/runs/${runId}/artifacts`,
        '--jq', '[.artifacts[] | select(.name == "package") | .expired] | if length == 0 then "none" elif all then "expired" else "live" end');
      if (state === 'none' || state === 'expired') return state;
      const dir = await mkdtemp(join(tmpdir(), 'base-package-'));
      try {
        await gh('run', 'download', String(runId), '-R', repo, '-n', 'package', '-D', dir);
        const tarball = (await readdir(dir)).find(f => f.endsWith('.tgz'));
        if (!tarball) throw new Error(`run ${runId}'s package artifact holds no tarball`);
        await run('tar', ['-xzf', join(dir, tarball), '-C', dir, 'package/dist']);
        return await measure(paths, join(dir, 'package'));
      } finally {
        await rm(dir, { recursive: true, force: true });
      }
    },
  };
}

/**
 * The size of each path under `dir` that exists.
 * @param {string[]} paths
 * @param {string} dir
 */
async function measure(paths, dir) {
  /** @type {Sizes} */
  const sizes = {};
  for (const path of paths) {
    try {
      sizes[path] = (await stat(join(dir, path))).size;
    } catch {}
  }
  return sizes;
}

/** @returns {Promise<Budgets>} */
export async function budgets() {
  return JSON.parse(await readFile(new URL('scripts/artifact-budgets.json', root), 'utf8'));
}

/**
 * The PR's base and declarations, or the reason growth is not checked. A
 * failed lookup throws: only a base that does not exist skips the limit.
 * @param {Budgets} b
 */
export async function pullRequest(b) {
  const { GITHUB_EVENT_NAME, GITHUB_REPOSITORY: repo, PR_NUMBER, GITHUB_SHA: merged } = process.env;
  if (GITHUB_EVENT_NAME !== 'pull_request' || !repo || !PR_NUMBER || !merged) {
    return { skip: 'not a pull request run; the growth limit is checked on pull requests' };
  }
  // The merge GitHub made for this run; its first parent is the base branch.
  const onto = (await run('gh', ['api', `repos/${repo}/commits/${merged}`, '--jq', '.parents[0].sha'])).stdout.trim();
  const base = await findBase(githubReader(repo), onto, b.artifacts.map(a => a.path));
  if (!base) return { skip: `no master run at or before ${onto} still holds its package artifact` };
  const body = await run('gh', ['api', `repos/${repo}/pulls/${PR_NUMBER}`, '--jq', '.body // ""']);
  return { base, declared: declaredGrowth(b, body.stdout) };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const b = await budgets();
  const sizes = await measure(b.artifacts.map(a => a.path), fileURLToPath(root));
  const pr = await pullRequest(b).catch(e => {
    console.error(`FAIL the base lookup failed, so the growth limit could not be checked; re-run the job: ${e instanceof Error ? e.message : e}`);
    return process.exit(1);
  });
  if ('skip' in pr) {
    console.log(`::warning title=Size growth not checked::${pr.skip}; the ceilings alone were enforced`);
  } else {
    console.log(`base: ${pr.base.label}`);
  }
  for (const { path, ceilingBytes } of b.artifacts) {
    if (sizes[path] === undefined) continue;
    const from = 'base' in pr ? pr.base?.sizes[path] : undefined;
    const growth = from === undefined ? '' : `, ${sizes[path] >= from ? '+' : ''}${percent(sizes[path] / from - 1)} over base ${from}`;
    const named = 'declared' in pr && pr.declared?.has(path) ? ', growth named in Decisions' : '';
    console.log(`${path}: ${sizes[path]} bytes (ceiling ${ceilingBytes}${growth}${named})`);
  }
  // P11's total (fn-366), reported; it holds a ceiling once the owner sets one.
  const path = await growthPath(new URL('dist/', root));
  console.log(`growth path: ${path.brotli} Brotli bytes (${path.raw} raw): ${path.rows.map(r => r.file).join(', ')}`);
  const fails = check(b, sizes, 'skip' in pr ? {} : pr);
  for (const f of fails) console.error(`FAIL ${f}`);
  process.exit(fails.length ? 1 : 0);
}
