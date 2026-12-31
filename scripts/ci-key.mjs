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
 *   node scripts/ci-key.mjs --paths bindings       the paths the key covers
 */
const root = new URL('../', import.meta.url);

const SHARED = [
  'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', '.config/nextest.toml',
  '.github/workflows/tests.yml',
  '.github/actions/nextest/action.yml', '.github/actions/wasm-bindgen/action.yml', '.github/actions/modules/action.yml',
  'scripts/ci-key.mjs',
  // The runner that holds a Rust test to its memory.
  'scripts/gate_test.py',
];
const CORE = 'crates/telperion-core';
const MATERIALS = 'crates/telperion-materials';
const RENDER = 'crates/telperion-render';
const WASM = 'crates/telperion-wasm';
const EXPORT = 'crates/telperion-export';
const STUDIO_EXPORT = 'crates/telperion-studio-export';
const MAKER = 'crates/telperion-maker';
const MAKER_WASM = 'crates/telperion-maker-wasm';
const FFI = 'crates/telperion-ffi';
// cooked_materials.rs holds the plugin's cooked materials to its shaders.
const COOKED = ['plugins/unreal/Telperion/Content/Materials', 'plugins/unreal/Telperion/Shaders/Private'];
// ffi_smoke.cpp holds the area a flower's coarser levels keep.
const FLOWER_AREA = 'plugins/unreal/Telperion/Source/TelperionRuntime/Private/TelperionSilhouette.h';
// Trees earlier releases saved, which the core's tests and the native library's open.
const SAVED = ['tests/fixtures/library-50684d316464c391.json', 'tests/fixtures/saved-0.6.2.json'];
// What the core crate's tests read beyond the crate: the migration fixtures
// and the species profiles and benchmark protocol under the evidence tree.
const CORE_TESTS = [
  'tests/migration/fixtures', 'tests/migration/foundation.rs',
  '.flow/evidence/fn9/profiles.json', '.flow/evidence/fn34/profiles.json',
  '.flow/evidence/fn19/protocol.json', '.flow/evidence/fn19/references.json',
  // parameter_reference.rs holds both renderings of the catalogue.
  'docs/parameters.md', 'src/browser/parameters.generated.ts',
  // generation_limit_guard.rs holds both crates' sources to the inventory.
  'docs/generation-limits-inventory.json', 'crates/telperion-wasm/src',
  ...SAVED,
];
// telperion-materials compares the Three.js shaders with their WGSL.
const THREE = ['light', 'stalk', 'cone', 'cut', 'cut-wgsl', 'bark-glsl', 'bark-wgsl', 'marks-glsl', 'marks-wgsl']
  .map(name => `packages/three/${name}.generated.ts`);
// environment/tests/scenarios.rs grows the Studio's four scenes.
const SCENES = 'apps/studio/scenarios.json';
// Both browser jobs: the core's binding built and held to its ceiling, and the
// packages' source.
const BROWSER = [
  CORE, MATERIALS, WASM, 'src', 'packages', 'package.json', 'package-lock.json', 'tsconfig.json', '.github/actions/browser/action.yml',
  'scripts/build-wasm.mjs', 'scripts/place.mjs', 'scripts/artifact-budgets.json',
  // Cargo and npm read the manifest of every member of their workspaces.
  ...[RENDER, EXPORT, STUDIO_EXPORT, FFI, MAKER, MAKER_WASM, 'crates/telperion-tune'].map(crate => `${crate}/Cargo.toml`),
  ...['field-probe', 'gift', 'landscape', 'studio'].map(app => `apps/${app}/package.json`),
];

export const SUITES = {
  'rust-core': { profile: 'ci', inputs: [CORE, ...CORE_TESTS] },
  'rust-render': { profile: 'ci', inputs: [CORE, MATERIALS, RENDER, SCENES] },
  // The small crates beside the binding: materials, glTF exporter, Studio wrapper, and native FFI test with it.
  // ffi/tests/header.rs compiles the C program of docs/native-entry.md, and
  // ffi/src/tests.rs reads the order of the bark's rows in packages/three/bark.ts.
  'rust-wasm': { profile: 'ci', inputs: [CORE, MATERIALS, WASM, EXPORT, STUDIO_EXPORT, FFI, ...SAVED, 'docs/native-entry.md', ...COOKED, ...THREE, 'packages/three/bark.ts', FLOWER_AREA] },
  // The harness draws through the render crate, and its tests read the wasm
  // crate's manifest to hold that nothing under it depends on it. shipped.rs
  // holds what the website's maker starts from to the engine.
  'rust-tune': {
    profile: 'ci',
    inputs: [MAKER, MAKER_WASM, 'crates/telperion-tune', CORE, MATERIALS, RENDER, `${WASM}/Cargo.toml`, 'apps/studio/maker/starts'],
  },
  node: {
    profile: 'release',
    inputs: [
      CORE, MATERIALS, RENDER, WASM, EXPORT, STUDIO_EXPORT, MAKER, MAKER_WASM, 'src', 'packages', 'apps', 'tests',
      'functions', 'library', 'migrations', 'workers', 'scripts', 'scripts/tree-check/rubric.md', 'apps/studio/maker/begin.md',
      // sight.test.ts runs the documents' example, dossiers.test.mjs reads the dossiers,
      // release-page.test.mjs the changelog, report.test.ts an issue form.
      'README.md', 'docs/readme', '.github/actions/package/action.yml', 'docs/sight.md', 'docs/demo/rehearsal-dossiers', 'CHANGELOG.md', '.github/workflows', '.github/ISSUE_TEMPLATE',
      // ci-key.test.mjs reads every crate's manifest.
      `${FFI}/Cargo.toml`, 'crates/telperion-tune/Cargo.toml',
      'package.json', 'package-lock.json',
      'tsconfig.json', 'tsconfig.build.json', 'tsconfig.three.json', 'vite.config.ts', 'vite.site.config.ts', 'vite.workspace.ts', 'vitest.config.ts',
    ],
  },
  // The Wasm modules the node and browser jobs load (.github/actions/modules).
  modules: { profile: 'release', inputs: [CORE, MATERIALS, WASM, RENDER, EXPORT, STUDIO_EXPORT, MAKER, MAKER_WASM] },
  // CI's browser jobs, which keep only these paths of the checkout, so a file
  // missing here fails the job that reads it (.github/actions/browser).
  three: {
    profile: 'release',
    inputs: [
      ...BROWSER, 'scripts/test-three.mjs', 'scripts/steps-kept.mjs',
      ...['motion', 'light', 'versions', 'steps'].flatMap(name => [`tests/browser/three-${name}.mjs`, `tests/browser/three-${name}.page.mjs`]),
    ],
  },
  bindings: {
    profile: 'release',
    inputs: [
      ...BROWSER, RENDER, EXPORT, STUDIO_EXPORT, MAKER, MAKER_WASM, 'apps', 'library', 'workers/mcp/src',
      'vite.config.ts', 'vite.site.config.ts', 'vite.workspace.ts', 'scripts/studio-bridge.mjs',
      'scripts/build-render.mjs', 'scripts/build-studio-export.mjs', 'scripts/build-maker.mjs', 'scripts/test-bindings.mjs', 'scripts/test-studio-export.mjs',
      'tests/browser/bindings.mjs', 'tests/browser/mock-stage.mjs', 'tests/browser/studio-address.mjs', 'tests/browser/without-webgpu.mjs',
    ],
  },
  // The package as it ships. It has no receipt: tests.yml asks whether a pull
  // request changes any of this, since its growth is held to its own base.
  package: {
    profile: 'release',
    inputs: [
      CORE, MATERIALS, WASM, 'src', 'packages', 'scripts', 'package.json', 'package-lock.json',
      'tsconfig.json', 'tsconfig.build.json', 'tsconfig.three.json', 'vite.config.ts', 'vite.workspace.ts',
      'README.md', 'CHANGELOG.md', 'LICENSE', '.github/actions/package/action.yml',
      // The README examples, gallery and linked pages, then the import
      // guide examples. test-tarball.mjs also holds the
      // site's table and the plugin's version to the package.
      'docs/readme', 'docs/studio.md', 'docs/unreal-plugin.md', 'docs/native-entry.md', 'CONTRIBUTING.md',
      'docs/generator.md', 'docs/development.md',
      'docs/imports.md', 'docs/sight.md', 'apps/use/use.html', 'plugins/unreal/Telperion/Telperion.uplugin',
    ],
  },
};

/** Every path a suite's key covers. */
export const paths = suite => [...SHARED, ...SUITES[suite].inputs].sort();

/** A suite's key, each input path read as its git object by `object`. */
export function key(suite, object) {
  const spec = SUITES[suite];
  const lines = paths(suite).map(path => `${path} ${object(path)}`);
  lines.push(`profile ${spec.profile}`);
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
  const suite = process.argv[listed ? 3 : 2];
  if (SUITES[suite] === undefined) {
    console.error(`usage: node scripts/ci-key.mjs [--paths] <${Object.keys(SUITES).join('|')}>`);
    process.exit(2);
  }
  console.log(listed ? paths(suite).join('\n') : key(suite, head));
}
