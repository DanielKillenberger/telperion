import { execFileSync } from 'node:child_process';
import { mkdtemp, readdir, readFile, rm } from 'node:fs/promises';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { place } from './place.mjs';

/* The tree maker's module and its glue, generated into apps/studio/maker/wasm/
 * (gitignored). A page loads it only once an AI asks for a tree. */
const root = new URL('../', import.meta.url);
const OUT = 'apps/studio/maker/wasm';
const TARGET = resolve(fileURLToPath(root), process.env.CARGO_TARGET_DIR ?? 'target');
if (!process.env.WASM_BUILT) execFileSync('cargo',
  ['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'telperion-maker-wasm'],
  { cwd: root, stdio: 'inherit', timeout: 900_000 });
const made = await mkdtemp(`${TARGET}/bindgen-`);
execFileSync('wasm-bindgen', ['--target', 'web', '--omit-default-module-path', '--out-dir', made,
  `${TARGET}/wasm32-unknown-unknown/release/telperion_maker_wasm.wasm`],
  { cwd: root, stdio: 'inherit', timeout: 300_000 });
for (const name of await readdir(made)) place(new URL(`${OUT}/${name}`, root), await readFile(`${made}/${name}`));
await rm(made, { recursive: true });
console.log(`Built the tree maker's module and its glue into ${OUT}/.`);
