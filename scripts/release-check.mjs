import { spawnSync } from 'node:child_process';
import { pathToFileURL } from 'node:url';

/* What is too slow, or too rare a fault, for every pull request:
 *
 *   npm run release:check              all of it, once, before a release
 *   npm run release:check -- winter    the ones named
 *
 * GitHub's Tests run on the released commit does the rest (release.yml). It
 * needs a graphics card, npm and a clean checkout, and goes on after a failure,
 * so that one run names all there is to mend. Where other work shares the card,
 * `CARD_LOCK=<file>` names the file it is locked by (`flock`): each check that
 * draws on the card then builds first and waits for it, and the grown trees'
 * steps take it for one tree at a time. */
const PICTURES = 'apps/site-assets/finds';

/** @type {{ name: string, holds: string, run: string[], env?: Record<string, string>, built?: string[] }[]} `built` makes what `run` draws with, for a check that holds the card whole */
export const CHECKS = [
  { name: 'drawn', holds: 'every test that draws, none of them by an earlier receipt', run: ['python3', 'scripts/gate.py', '--full'],
    built: ['cargo', 'nextest', 'run', '--no-run', '--cargo-profile', 'ci', '--workspace', '--profile', 'gate'] },
  { name: 'newest', holds: "the Three.js tree on npm's newest three.js", run: ['npm', 'run', 'test:three', '--', '--newest'] },
  { name: 'winter', holds: 'the steps of a bare tree', run: ['npm', 'run', 'test:three', '--', 'three-steps'], env: { STEPS_TREES: 'winter' } },
  { name: 'webgl', holds: 'the steps of seven grown trees, WebGLRenderer', run: ['npm', 'run', 'test:three', '--', 'three-steps'], env: { STEPS_TREES: 'webgl' } },
  { name: 'webgpu', holds: 'the steps of seven grown trees, WebGPURenderer', run: ['npm', 'run', 'test:three', '--', 'three-steps'], env: { STEPS_TREES: 'webgpu' } },
  { name: 'bake', holds: "the sky's bake in its time, on a quiet card", run: ['cargo', 'test', '--profile', 'ci', '-p', 'telperion-render', '--lib', '--', '--ignored', 'the_bake_costs_under_150_microseconds'],
    built: ['cargo', 'test', '--profile', 'ci', '-p', 'telperion-render', '--lib', '--no-run'] },
  // Chrome's own compiler, from Dawn's newest release: it refuses WGSL that naga takes.
  { name: 'tint', holds: 'every shader through Tint', run: ['bash', '-ec', `
      release=$(gh release view -R google/dawn --json tagName --jq .tagName)
      into=.flow/tmp/dawn/$release
      mkdir -p "$into"
      [ -x "$into/bin/tint" ] || gh release download "$release" -R google/dawn -p '*ubuntu-latest-Release.tar.gz' -O - | tar -xz --strip-components=1 -C "$into"
      TINT="$PWD/$into/bin/tint" cargo test --profile ci -p telperion-render --lib -- --ignored every_shader_passes_tint`] },
  { name: 'starts', holds: "what the website's tree maker starts from was read by this engine", run: ['cargo', 'test', '--profile', 'ci', '-p', 'telperion-tune', '--test', 'shipped', '--', '--ignored'] },
  // Draws them again, and git says whether they were those of this engine.
  { name: 'pictures', holds: "the explorer's opening pictures show the trees as they grow now", run: ['npm', 'run', 'finds:build'],
    built: ['bash', '-ec', 'npm run wasm:build && npm run render:build'] },
];

/** @typedef {(command: string[], env?: Record<string, string>) => { status: number | null, stdout?: string }} Runner */
/** What a check gets of the caller's settings: none that names another checkout's
 * server, counts Wasm built before, or asks for some of the trees.
 * @param {NodeJS.ProcessEnv} env */
export function whole({ BROWSER_URL: _url, BROWSER_LOWEST: _lowest, WASM_BUILT: _built, STEPS_TREES: _trees, STEPS_SEEDS: _seeds, STEPS_ARGS: _args, ...own }) {
  return own;
}
/** @type {Runner} */
const run = ([command, ...args], env) => spawnSync(command, args, { env: { ...whole(process.env), ...env }, encoding: 'utf8', stdio: ['ignore', args[0] === 'status' ? 'pipe' : 'inherit', 'inherit'] });

/** What failed, by name, of the checks named, or of all.
 * @param {string[]} names @param {Runner} runner @param {(line: string) => void} say @param {string} [lock] */
export function check(names, runner = run, say = console.log, lock = process.env.CARD_LOCK) {
  const unknown = names.filter(name => !CHECKS.some(c => c.name === name));
  if (unknown.length) throw Error(`no such check: ${unknown.join(', ')}; there are ${CHECKS.map(c => c.name).join(', ')}`);
  const changed = (/** @type {string[]} */ ...paths) => {
    const { status, stdout } = runner(['git', 'status', '--porcelain', '--', ...paths]);
    if (status !== 0) throw Error('git status failed');
    return stdout?.trim() ?? '';
  };
  if (changed('.')) throw Error('commit or remove what changed first: a release is checked as it is committed');
  const failed = [], table = [];
  for (const { name, holds, run: command, env, built } of CHECKS.filter(c => !names.length || names.includes(c.name))) {
    say(`\nrelease: ${name}, ${holds}`);
    const start = Date.now();
    const shared = lock && built;
    // A build that fails says so again in the check itself.
    if (shared) runner(built, env);
    let why = runner(shared ? ['flock', lock, ...command] : command, env).status === 0 ? '' : 'failed';
    if (name === 'pictures' && !why && changed(PICTURES)) why = 'the pictures were older than the engine; they are drawn again, look at them and commit them';
    if (why) failed.push(name);
    table.push(`release: ${name} ${why || 'green'}, ${((Date.now() - start) / 60_000).toFixed(1)} min`);
  }
  say('\n' + table.join('\n'));
  return failed;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  try {
    process.exitCode = check(process.argv.slice(2)).length ? 1 : 0;
  } catch (error) {
    console.error(`release: ${/** @type {Error} */ (error).message}`);
    process.exitCode = 1;
  }
}
