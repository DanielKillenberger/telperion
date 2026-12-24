import { execFileSync } from 'node:child_process';
import { relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { SUITES, key } from './ci-key.mjs';

/* A suite's key must move when any crate it builds changes (fn-294 R3).
 * The workspace's own dependency graph, read from `cargo metadata`, says
 * which crates a crate builds; every suite that lists a crate lists each
 * crate that crate depends on, dev and build dependencies among them. */
const root = fileURLToPath(new URL('../', import.meta.url));
const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--no-deps', '--format-version', '1'], { cwd: root, encoding: 'utf8' }));
const dir = manifest => relative(root, manifest).replace(/\/Cargo\.toml$/, '');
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

  it('move when only the core crate changes, for every suite that builds it', () => {
    const core = 'crates/telperion-core';
    const dependent = Object.keys(SUITES).filter(s => SUITES[s].inputs.some(p => p === core || (crates[p] && builds(crates[p]).has(crates[core]))));
    expect(dependent.sort()).toEqual(['node', 'rust-core', 'rust-render', 'rust-tune', 'rust-wasm']);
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
    ['node', ['src/browser/parameters.generated.ts']],
  ])('move for %s when a file outside its crates that it reads changes', (suite, files) => {
    for (const file of files) expect(key(suite, changed(file)), file).not.toBe(key(suite, () => 'a'));
  });
});
