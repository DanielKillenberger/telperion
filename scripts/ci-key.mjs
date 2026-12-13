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
const RENDER = 'crates/telperion-render';
const WASM = 'crates/telperion-wasm';
// What the core crate's tests read beyond the crate: the migration fixtures
// and the species profiles and benchmark protocol under the evidence tree.
const CORE_TESTS = [
  'tests/migration',
  '.flow/evidence/fn9/profiles.json', '.flow/evidence/fn34/profiles.json',
  '.flow/evidence/fn19/protocol.json',
  // The identity, sweep and growth-reference tests read the catalogue's pins.
  'catalogue',
  // parameter_reference.rs holds both renderings of the catalogue.
  'docs/parameters.md', 'src/browser/parameters.generated.ts',
];

export const SUITES = {
  'rust-core': { profile: 'ci', inputs: [CORE, ...CORE_TESTS] },
  'rust-render': { profile: 'ci', inputs: [CORE, RENDER] },
  'rust-wasm': { profile: 'ci', inputs: [CORE, WASM] },
  // The isolation test walks the generation crates and the browser source,
  // and the citation parser is tested on the fn-11 research section. The
  // tuning runner reads the parameter reference.
  'rust-jev': {
    profile: 'ci',
    inputs: [
      'crates/telperion-jev', CORE, RENDER, WASM, 'src', 'packages', 'apps',
      '.flow/specs/fn-11-growth-over-time.md', 'docs/parameters.md',
    ],
  },
  // The harness draws through the render crate, and its tests read the wasm
  // crate's manifest to hold that nothing under it depends on it.
  'rust-tune': {
    profile: 'ci',
    inputs: ['crates/telperion-tune', CORE, RENDER, `${WASM}/Cargo.toml`],
  },
  // npm test and npm run typecheck: the pretest builds the three wasm crates,
  // and the harness tests run the jev crate's species binary.
  node: {
    profile: 'release',
    inputs: [
      CORE, RENDER, WASM, 'crates/telperion-jev', 'src', 'packages', 'apps', 'tests',
      'catalogue', '.gitattributes',
      'scripts/build-wasm.mjs', 'scripts/build-render.mjs',
      'scripts/catalogue-check.mjs', 'scripts/catalogue-pages.mjs',
      'scripts/artifact-budgets.mjs', 'scripts/artifact-budgets.json', 'scripts/artifact-budgets.test.mjs',
      'scripts/ci-key.test.mjs', 'scripts/wgpu-family.test.mjs',
      'scripts/gate.py', 'scripts/gate.test.mjs',
      'scripts/studio-bridge.mjs', 'scripts/studio-bridge.d.mts', 'scripts/studio-bridge.test.mjs',
      'package.json', 'package-lock.json',
      'tsconfig.json', 'tsconfig.build.json', 'vite.config.ts', 'vite.site.config.ts', 'vite.workspace.ts', 'vitest.config.ts',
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
