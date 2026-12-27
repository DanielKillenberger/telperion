import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { pathToFileURL } from 'node:url';

/* The receipt key of a test suite: a hash over the git objects of everything
 * the suite reads, the toolchain file among them, and the cargo profile it
 * runs under. A green run saves an Actions cache entry under the key and the
 * next run whose inputs hash to it skips the suite. The key reads the commit,
 * never the working tree, so it is the same wherever the commit is checked out.
 *
 *   node scripts/ci-key.mjs rust-core
 *   node scripts/ci-key.mjs three-newest 0.188.1   the newest three.js is an input too
 *   node scripts/ci-key.mjs --paths bindings       the paths the key covers
 */
const root = new URL('../', import.meta.url);

const SHARED = [
  'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', '.config/nextest.toml',
  '.github/workflows/tests.yml', '.github/actions/suite/action.yml',
  '.github/actions/nextest/action.yml', '.github/actions/wasm-bindgen/action.yml',
  'scripts/ci-key.mjs',
];
const CORE = 'crates/telperion-core';
const MATERIALS = 'crates/telperion-materials';
const RENDER = 'crates/telperion-render';
const WASM = 'crates/telperion-wasm';
const EXPORT = 'crates/telperion-export';
const STUDIO_EXPORT = 'crates/telperion-studio-export';
const FFI = 'crates/telperion-ffi';
// cooked_materials.rs holds the plugin's cooked materials to its shaders.
const COOKED = ['plugins/unreal/Telperion/Content/Materials', 'plugins/unreal/Telperion/Shaders/Private'];
// ffi_smoke.cpp holds the area a flower's coarser levels keep.
const FLOWER_AREA = 'plugins/unreal/Telperion/Source/TelperionRuntime/Private/TelperionSilhouette.h';
// What the core crate's tests read beyond the crate: the migration fixtures
// and the species profiles and benchmark protocol under the evidence tree.
const CORE_TESTS = [
  'tests/migration',
  '.flow/evidence/fn9/profiles.json', '.flow/evidence/fn34/profiles.json',
  '.flow/evidence/fn19/protocol.json', '.flow/evidence/fn19/references.json',
  // parameter_reference.rs holds both renderings of the catalogue.
  'docs/parameters.md', 'src/browser/parameters.generated.ts',
  // generation_limit_guard.rs holds both crates' sources to the inventory.
  'docs/generation-limits-inventory.json', 'crates/telperion-wasm/src',
  // params/saved/tests.rs opens trees earlier releases saved.
  'tests/fixtures/library-50684d316464c391.json', 'tests/fixtures/saved-0.6.2.json',
];
// telperion-materials compares the Three.js shaders with their WGSL.
const THREE = ['light', 'stalk', 'bark-glsl', 'bark-wgsl', 'marks-glsl', 'marks-wgsl']
  .map(name => `packages/three/${name}.generated.ts`);
// environment/tests/scenarios.rs grows the Studio's four scenes.
const SCENES = 'apps/studio/scenarios.json';
// `npm run test:three`: the core's binding built and held to its ceiling, and
// the trees drawn from the source.
const DRAWN = [
  CORE, MATERIALS, WASM, 'src', 'packages', 'package.json', 'package-lock.json', 'tsconfig.json', '.github/actions/browser/action.yml',
  'scripts/test-three.mjs', 'scripts/build-wasm.mjs', 'scripts/place.mjs', 'scripts/artifact-budgets.json',
  // Cargo and npm read the manifest of every member of their workspaces.
  ...[RENDER, EXPORT, STUDIO_EXPORT, FFI, 'crates/telperion-tune'].map(crate => `${crate}/Cargo.toml`),
  ...['field-probe', 'gift', 'grove', 'landscape', 'studio'].map(app => `apps/${app}/package.json`),
  ...['motion', 'light', 'versions', 'steps'].flatMap(name => [`tests/browser/three-${name}.mjs`, `tests/browser/three-${name}.page.mjs`]),
];

export const SUITES = {
  'rust-core': { profile: 'ci', inputs: [CORE, ...CORE_TESTS] },
  'rust-render': { profile: 'ci', inputs: [CORE, MATERIALS, RENDER, SCENES] },
  // The small crates beside the binding: materials, glTF exporter, Studio wrapper, and native FFI test with it.
  'rust-wasm': { profile: 'ci', inputs: [CORE, MATERIALS, WASM, EXPORT, STUDIO_EXPORT, FFI, ...COOKED, ...THREE, FLOWER_AREA] },
  // The harness draws through the render crate, and its tests read the wasm
  // crate's manifest to hold that nothing under it depends on it.
  'rust-tune': {
    profile: 'ci',
    inputs: ['crates/telperion-tune', CORE, MATERIALS, RENDER, `${WASM}/Cargo.toml`],
  },
  node: {
    profile: 'release',
    inputs: [
      CORE, MATERIALS, RENDER, WASM, EXPORT, STUDIO_EXPORT, 'src', 'packages', 'apps', 'tests',
      'functions', 'library', 'migrations', 'workers', 'scripts/library-check.mjs', 'scripts/library-seed.mjs',
      'scripts/mcp-seed-library.mjs', 'scripts/mcp-seed-library.test.mjs',
      'scripts/tree-check/cases.json', 'scripts/tree-check/rubric.md',
      'scripts/build-wasm.mjs', 'scripts/build-declarations.mjs', 'scripts/build-render.mjs', 'scripts/build-studio-export.mjs',
      'scripts/test-studio-export.mjs',
      'scripts/gift-agent.test.mjs', 'scripts/gift-turn-handler.mjs', 'scripts/gift-platform-setup.mjs',
      'scripts/gift-card.mjs', 'scripts/gift-mint.mjs', 'scripts/test-gift-card.mjs',
      'scripts/artifact-budgets.mjs', 'scripts/artifact-budgets.json', 'scripts/artifact-budgets.test.mjs',
      'scripts/check-pins.mjs', 'scripts/check-pins.test.mjs',
      'scripts/ci-key.test.mjs', 'scripts/wgpu-family.test.mjs',
      '.github/workflows/release.yml', 'scripts/release-page.mjs', 'scripts/release-page.test.mjs', 'scripts/release-workflow.test.mjs',
      'scripts/gate.py', 'scripts/gate.test.mjs', 'scripts/place.mjs', 'scripts/place.test.mjs',
      'scripts/studio-bridge.mjs', 'scripts/studio-bridge.d.mts', 'scripts/studio-bridge.test.mjs',
      'package.json', 'package-lock.json',
      'tsconfig.json', 'tsconfig.build.json', 'tsconfig.three.json', 'vite.config.ts', 'vite.site.config.ts', 'vite.workspace.ts', 'vitest.config.ts',
    ],
  },
  // CI's browser jobs, which keep only these paths of the checkout, so a file
  // missing here fails the job that reads it (.github/actions/browser).
  bindings: {
    profile: 'release',
    inputs: [
      ...DRAWN, RENDER, EXPORT, STUDIO_EXPORT, 'apps', 'library', 'workers/mcp/src',
      'vite.config.ts', 'vite.site.config.ts', 'vite.workspace.ts', 'scripts/studio-bridge.mjs',
      'scripts/build-render.mjs', 'scripts/build-studio-export.mjs', 'scripts/test-bindings.mjs', 'scripts/test-studio-export.mjs',
      'tests/browser/bindings.mjs', 'tests/browser/mock-stage.mjs', 'tests/browser/studio-address.mjs',
    ],
  },
  // It draws with the newest three.js on npm, whose version the caller gives.
  'three-newest': { profile: 'release', inputs: DRAWN, npm: 'three' },
};

/** Every path a suite's key covers. */
export const paths = suite => [...SHARED, ...SUITES[suite].inputs].sort();

/** A suite's key, each input path read as its git object by `object`, with
 * the `version` of the npm package it fetches, where it fetches one. */
export function key(suite, object, version) {
  const spec = SUITES[suite];
  const lines = paths(suite).map(path => `${path} ${object(path)}`);
  lines.push(`profile ${spec.profile}`);
  if (spec.npm) {
    if (!/^\d+\.\d+\.\d+(-[\w.]+)?$/.test(version)) throw Error(`${suite} needs the version of ${spec.npm} it runs on, not ${version}`);
    lines.push(`npm ${spec.npm} ${version}`);
  }
  const hash = createHash('sha256').update(lines.join('\n')).digest('hex');
  return `receipt-${suite}-${spec.profile}-${hash}`;
}

function head(path) {
  try {
    return execFileSync('git', ['rev-parse', '--verify', '-q', `HEAD:${path}`], { cwd: root, encoding: 'utf8' }).trim();
  } catch {
    console.error(`${path} is not in HEAD; a suite input that vanished is a key script to fix, never a skip`);
    process.exit(1);
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const listed = process.argv[2] === '--paths';
  const [suite, version] = process.argv.slice(listed ? 3 : 2);
  if (SUITES[suite] === undefined) {
    console.error(`usage: node scripts/ci-key.mjs [--paths] <${Object.keys(SUITES).join('|')}> [version]`);
    process.exit(2);
  }
  console.log(listed ? paths(suite).join('\n') : key(suite, head, version));
}
