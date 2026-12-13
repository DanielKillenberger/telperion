import { execFileSync } from 'node:child_process';
import { copyFile, readFile, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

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

execFileSync(
  'cargo',
  ['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'telperion-studio-export'],
  { cwd: root, stdio: 'inherit', timeout: 900_000 },
);
execFileSync(
  'wasm-bindgen',
  [
    '--target', 'web',
    '--omit-default-module-path',
    '--out-dir', OUT,
    `${TARGET}/wasm32-unknown-unknown/release/telperion_studio_export.wasm`,
  ],
  { cwd: root, stdio: 'inherit', timeout: 300_000 },
);
const glueUrl = new URL(`${OUT}/telperion_studio_export.js`, root);
const glue = await readFile(glueUrl, 'utf8');
await writeFile(glueUrl, glue.replace(/^[ \t]*\/\*\*[\s\S]*?\*\/\r?\n/gm, ''));
const WASM = 'telperion-studio-export.wasm';
await copyFile(
  new URL(`${OUT}/telperion_studio_export_bg.wasm`, root),
  new URL(`apps/studio/${WASM}`, root),
);
console.log(`Built the Studio exporter module and its glue into ${OUT}/, the module beside apps/studio/export-worker.ts as ${WASM}.`);
