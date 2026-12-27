import { execFileSync } from 'node:child_process';
import { mkdtemp, readdir, readFile, rm } from 'node:fs/promises';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { place } from './place.mjs';

/* Lazy Studio-only GLB exporter and collider fitter Wasm module + web glue.
 * Generated into apps/studio/export-wasm/ and apps/studio/telperion-studio-export.wasm
 * (both gitignored) so it stays completely outside dist/ and the published npm package. */
const root = new URL('../', import.meta.url);
const OUT = 'apps/studio/export-wasm';
const TARGET = resolve(fileURLToPath(root), process.env.CARGO_TARGET_DIR ?? 'target');

const lock = await readFile(new URL('Cargo.lock', root), 'utf8');
const wanted = /\[\[package\]\]\nname = "wasm-bindgen"\nversion = "([^"]+)"/.exec(lock)?.[1];
if (wanted === undefined) throw Error('Cargo.lock pins no wasm-bindgen version');
const install = `cargo install wasm-bindgen-cli --version ${wanted}`;

let found;
try {
  found = execFileSync('wasm-bindgen', ['--version'], { encoding: 'utf8' }).trim().split(/\s+/).at(-1);
} catch {
  console.error(`wasm-bindgen is not installed. The crate pins ${wanted}:\n  ${install}`);
  process.exit(1);
}
if (found !== wanted) {
  console.error(`wasm-bindgen ${found} is installed, the crate pins ${wanted}:\n  ${install}`);
  process.exit(1);
}

// A CI job builds the three modules in one cargo run first (tests.yml).
if (!process.env.WASM_BUILT) execFileSync(
  'cargo',
  ['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'telperion-studio-export'],
  { cwd: root, stdio: 'inherit', timeout: 900_000 },
);
const made = await mkdtemp(`${TARGET}/bindgen-`);
execFileSync(
  'wasm-bindgen',
  [
    '--target', 'web',
    '--omit-default-module-path',
    '--out-dir', made,
    `${TARGET}/wasm32-unknown-unknown/release/telperion_studio_export.wasm`,
  ],
  { cwd: root, stdio: 'inherit', timeout: 300_000 },
);
for (const name of await readdir(made)) {
  const bytes = await readFile(`${made}/${name}`);
  place(new URL(`${OUT}/${name}`, root),
    name.endsWith('.js') ? bytes.toString().replace(/^[ \t]*\/\*\*[\s\S]*?\*\/\r?\n/gm, '') : bytes);
}
const WASM = 'telperion-studio-export.wasm';
place(new URL(`apps/studio/${WASM}`, root), await readFile(`${made}/telperion_studio_export_bg.wasm`));
await rm(made, { recursive: true });
console.log(`Built the Studio exporter module and its glue into ${OUT}/, the module beside apps/studio/export-worker.ts as ${WASM}.`);
