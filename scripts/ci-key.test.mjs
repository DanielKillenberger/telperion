import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join, posix, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { SUITES, key, paths } from './ci-key.mjs';

/* A suite's key must move when any crate it builds changes (fn-294 R3).
 * The workspace's own dependency graph, read from `cargo metadata`, says
 * which crates a crate builds; every suite that lists a crate lists each
 * crate that crate depends on, dev and build dependencies among them. */
const root = fileURLToPath(new URL('../', import.meta.url));
const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--no-deps', '--format-version', '1'], { cwd: root, encoding: 'utf8' }));
const dir = manifest => relative(root, manifest).replaceAll(sep, '/').replace(/\/Cargo\.toml$/, '');
const byName = Object.fromEntries(metadata.packages.map(p => [p.name, p]));
/** The workspace crates a crate builds, itself excluded, transitively. */
function builds(crate, seen = new Set()) {
  for (const d of byName[crate].dependencies) {
    if (d.path && byName[d.name] && !seen.has(d.name) && d.name !== crate) {
      seen.add(d.name);
      builds(d.name, seen);
    }
  }
  return seen;
}
const crates = Object.fromEntries(metadata.packages.map(p => [dir(p.manifest_path), p.name]));

describe('suite keys', () => {
  it('list every workspace crate a listed crate builds', () => {
    const missing = [];
    for (const [suite, { inputs }] of Object.entries(SUITES)) {
      for (const path of inputs.filter(p => crates[p])) {
        for (const dep of builds(crates[path])) {
          const depPath = dir(byName[dep].manifest_path);
          if (!inputs.includes(depPath)) missing.push(`${suite}: ${path} builds ${depPath}`);
        }
      }
    }
    expect(missing).toEqual([]);
  });

  it('leave no workspace crate that no job tests', () => {
    const tested = readFileSync(join(root, '.github/workflows/tests.yml'), 'utf8')
      .split('uses: ./.github/actions/nextest').slice(1).flatMap(step => step.split(/^ {6}- /m)[0].match(/telperion-[\w-]+/g));
    expect(Object.values(crates).filter(name => !tested.includes(name))).toEqual([]);
  });

  it('move when only the core crate changes, for every suite that builds it', () => {
    const core = 'crates/telperion-core';
    const dependent = Object.keys(SUITES).filter(s => SUITES[s].inputs.some(p => p === core || (crates[p] && builds(crates[p]).has(crates[core]))));
    expect(dependent.sort()).toEqual(['bindings', 'modules', 'node', 'package', 'rust-core', 'rust-render', 'rust-tune', 'rust-wasm', 'three']);
    for (const suite of dependent) {
      const before = key(suite, () => 'a');
      const after = key(suite, path => (path === core ? 'b' : 'a'));
      expect(after, suite).not.toBe(before);
    }
  });

  // A changed file changes its own git object and every tree above it.
  const changed = file => path => (file === path || file.startsWith(`${path}/`) ? 'b' : 'a');
  const reference = ['docs/parameters.md', 'src/browser/parameters.generated.ts'];
  // parameter_reference.rs reads both;
  // the node suite's tests import the generated module.
  it.each([
    ['rust-core', reference],
    // generation_limit_guard.rs.
    ['rust-core', ['docs/generation-limits-inventory.json', 'crates/telperion-wasm/src/lib.rs']],
    // The geometry benchmark's controls, a Python script a core test runs.
    ['rust-core', ['.flow/evidence/fn19/references.json']],
    ['rust-render', ['apps/studio/scenarios.json']],
    ['rust-wasm', ['packages/three/light.generated.ts', 'packages/three/marks-wgsl.generated.ts']],
    ['rust-wasm', ['docs/native-entry.md', 'tests/fixtures/library-50684d316464c391.json', 'tests/fixtures/saved-0.6.2.json']],
    ['package', ['docs/imports.md', 'docs/sight.md', 'apps/use/use.html', 'plugins/unreal/Telperion/Telperion.uplugin']],
    ['node', ['src/browser/parameters.generated.ts', 'crates/telperion-ffi/Cargo.toml', 'crates/telperion-tune/Cargo.toml']],
  ])('move for %s when a file outside its crates that it reads changes', (suite, files) => {
    for (const file of files) expect(key(suite, changed(file)), file).not.toBe(key(suite, () => 'a'));
  });

  // GitHub's run is what a pull request rests on, so no input may start none.
  it.each(['push', 'pull_request'])('hold no path a %s leaves out', event => {
    const workflow = readFileSync(join(root, '.github/workflows/tests.yml'), 'utf8');
    const listed = workflow.split(new RegExp(`^  ${event}:$`, 'm'))[1].split(/^  ?\w/m)[0];
    const named = [...listed.matchAll(/^ +- '([^!].*?)(?:\/\*\*)?'$/gm)].map(([, path]) => path);
    const left = Object.values(SUITES).flatMap(s => s.inputs).filter(path => /^(docs|\.flow)\/|\.md$/.test(path));
    expect(left).toContain('docs/parameters.md');
    expect(left.filter(path => !named.includes(path))).toEqual([]);
  });
});

// What moves one of the two keys and leaves the other's receipt standing.
const OWN = {
  three: ['tests/browser/three-steps.mjs', 'tests/browser/three-steps.page.mjs', 'scripts/test-three.mjs'],
  bindings: ['crates/telperion-render/src/lib.rs', 'crates/telperion-studio-export/src/lib.rs', 'apps/studio/main.tsx', 'library/schema.ts', 'tests/browser/bindings.mjs', 'vite.site.config.ts'],
};

/* A key that misses one of the browser job's inputs lets a broken picture
 * through, and one too wide makes everybody wait. */
describe.each(['three', 'bindings'])('the key of the browser job %s', suite => {
  const read = path => readFileSync(join(root, path), 'utf8');
  const tracked = execFileSync('git', ['ls-files'], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 26 }).trim().split('\n');
  const files = new Set(tracked), folders = new Set(tracked.flatMap(path => [...path.matchAll(/\//g)].map(slash => path.slice(0, slash.index))));
  const aliases = JSON.parse(read('tsconfig.json')).compilerOptions.paths, scripts = JSON.parse(read('package.json')).scripts;
  const covered = path => paths(suite).some(input => path === input || path.startsWith(`${input}/`));
  const of = changed => key(suite, input => (changed === input || changed.startsWith(`${input}/`) ? 'b' : 'a'));

  /** The tracked file, folder or crate that a word in `from` names. */
  function named(word, from) {
    if (byName[word]) return dir(byName[word].manifest_path);
    const path = aliases[word]?.[0] ?? word;
    // From the file's own folder, else from the root.
    return [posix.join(from, '..', path), posix.join('.', path).replace(/^\//, '')].flatMap(at => ['', '.ts', '.tsx', '/index.ts'].map(end => at + end))
      .find(at => files.has(at) || (path.includes('/') && folders.has(at)));
  }

  /** What the job's commands name, and what every script among that names:
   * its imports, its URLs, the files it reads and the modules a page fetches.
   * An `import type` is gone before anything runs. */
  function reached() {
    const job = read('.github/workflows/tests.yml').split(new RegExp(`^  ${suite}:$`, 'm'))[1].split(/^  [\w-]+:$/m)[0];
    // A path put together at run time is not among them: for that the job itself takes every other file away.
    expect(job).toMatch(new RegExp(`uses: \\./\\.github/actions/browser\\n +with:\\n +suite: ${suite}\\n`));
    const found = new Map(), open = [];
    const meet = (words, from) => {
      for (const path of words.map(word => named(word, from))) if (path && !found.has(path)) { found.set(path, from); open.push(path); }
    };
    const run = commands => {
      for (const [, script] of commands.matchAll(/npm run ([\w:-]+)/g)) {
        meet(scripts[script].split(/\s+/), 'package.json');
        run(scripts[script]);
      }
    };
    run(job);
    // test-three.mjs puts these four names into the path it imports.
    if (suite === 'three') meet(['motion', 'light', 'versions', 'steps'].map(name => `tests/browser/three-${name}.mjs`), 'scripts/test-three.mjs');
    for (const path of open) if (/\.(ts|tsx|mjs|html)$/.test(path)) meet([...read(path).replace(/^import type [^;]*;/gm, '').matchAll(/["']([@\w./-]+)["']/g)].map(([, word]) => word), path);
    return found;
  }

  it('covers every file its commands reach', () => {
    const found = reached();
    const own = { three: ['packages/three/surface.webgpu.ts', 'tests/browser/three-steps.page.mjs'], bindings: ['apps/studio/export-worker.ts', 'tests/browser/studio-address.mjs'] };
    for (const path of ['src/browser/core.ts', 'crates/telperion-wasm', 'scripts/artifact-budgets.json', ...own[suite]])
      expect([...found.keys()]).toContain(path);
    expect([...found].filter(([path]) => !covered(path)).map(([path, from]) => `${from} reads ${path}`)).toEqual([]);
  });

  it.each([
    'crates/telperion-core/src/lib.rs', 'crates/telperion-core/presets/silver-birch.values', 'crates/telperion-materials/src/lib.rs',
    'crates/telperion-wasm/src/lib.rs', 'src/browser/core.ts', 'packages/three/three.ts',
    'package.json', 'package-lock.json', 'Cargo.lock', 'rust-toolchain.toml', 'crates/telperion-tune/Cargo.toml', 'apps/gift/package.json', 'scripts/build-wasm.mjs', 'scripts/artifact-budgets.json',
    '.github/workflows/tests.yml', '.github/actions/wasm-bindgen/action.yml', '.github/actions/browser/action.yml', '.github/actions/modules/action.yml',
    ...OWN[suite],
  ])('moves with %s', path => {
    expect(files).toContain(path);
    expect(of(path)).not.toBe(of(''));
  });

  it.each(['scripts/gpu-row.mjs', 'scripts/gate.py', 'docs/gpu-tests.md', 'README.md', '.flow/specs/open/README.md', 'crates/telperion-tune/src/main.rs', ...OWN[suite === 'three' ? 'bindings' : 'three']])(
    'stays with %s', path => expect(of(path)).toBe(of('')));
});
