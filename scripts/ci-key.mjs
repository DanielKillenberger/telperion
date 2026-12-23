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
const UE_MATERIAL_USH = 'plugins/unreal/Telperion/Shaders/Private/TelperionMaterialMath.ush';
// stalk_parity.rs holds the plugin's stalks to the renderer's.
const STALK_PARITY = [
  'plugins/unreal/Telperion/Shaders/Private/TelperionStalk.ush',
  `${RENDER}/src/shaders/stalk.wgsl`, `${RENDER}/src/shaders/unit.wgsl`,
];
// ffi_smoke.cpp holds the reach of a flower's stalk and the area its coarser levels keep.
const FLOWER_BOUNDS = ['TelperionStalkReach.h', 'TelperionSilhouette.h']
  .map(name => `plugins/unreal/Telperion/Source/TelperionRuntime/Private/${name}`);
// What the core crate's tests read beyond the crate: the migration fixtures
// and the species profiles and benchmark protocol under the evidence tree.
const CORE_TESTS = [
  'tests/migration',
  '.flow/evidence/fn9/profiles.json', '.flow/evidence/fn34/profiles.json',
  '.flow/evidence/fn19/protocol.json',
  // parameter_reference.rs holds both renderings of the catalogue.
  'docs/parameters.md', 'src/browser/parameters.generated.ts',
];

export const SUITES = {
  'rust-core': { profile: 'ci', inputs: [CORE, ...CORE_TESTS] },
  'rust-render': { profile: 'ci', inputs: [CORE, MATERIALS, RENDER] },
  // The small crates beside the binding: materials, glTF exporter, Studio wrapper, and native FFI test with it.
  'rust-wasm': { profile: 'ci', inputs: [CORE, MATERIALS, WASM, EXPORT, STUDIO_EXPORT, FFI, UE_MATERIAL_USH, ...FLOWER_BOUNDS, ...STALK_PARITY] },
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
      'scripts/build-wasm.mjs', 'scripts/build-render.mjs', 'scripts/build-studio-export.mjs',
      'scripts/test-studio-export.mjs',
      'scripts/gift-agent.test.mjs', 'scripts/gift-turn-handler.mjs', 'scripts/gift-platform-setup.mjs',
      'scripts/gift-card.mjs', 'scripts/gift-mint.mjs', 'scripts/test-gift-card.mjs',
      'scripts/artifact-budgets.mjs', 'scripts/artifact-budgets.json', 'scripts/artifact-budgets.test.mjs',
      'scripts/check-pins.mjs', 'scripts/check-pins.test.mjs',
      'scripts/ci-key.test.mjs', 'scripts/wgpu-family.test.mjs',
      'scripts/gate.py', 'scripts/gate.test.mjs',
      'scripts/studio-bridge.mjs', 'scripts/studio-bridge.d.mts', 'scripts/studio-bridge.test.mjs',
      'package.json', 'package-lock.json',
      'tsconfig.json', 'tsconfig.build.json', 'tsconfig.three.json', 'vite.config.ts', 'vite.site.config.ts', 'vite.workspace.ts', 'vitest.config.ts',
    ],
  },
};

/** A suite's key, each input path read as its git object by `object`. */
export function key(suite, object) {
  const spec = SUITES[suite];
  const lines = [...SHARED, ...spec.inputs].sort().map(path => `${path} ${object(path)}`);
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
  const suite = process.argv[2];
  if (SUITES[suite] === undefined) {
    console.error(`usage: node scripts/ci-key.mjs <${Object.keys(SUITES).join('|')}>`);
    process.exit(2);
  }
  console.log(key(suite, head));
}
