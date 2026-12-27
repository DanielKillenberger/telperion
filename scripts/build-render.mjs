import { execFileSync } from 'node:child_process';
import { mkdtemp, readdir, readFile, rm } from 'node:fs/promises';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { place } from './place.mjs';

/* The renderer, as the page loads it: a wasm module and the glue that calls
 * into it. The glue is generated here and gitignored, so nothing in the repo
 * is authored untyped JavaScript - `--target web` emits its own declarations
 * and the browser adapter is typed off them.
 *
 * The CLI and the crate must be the same wasm-bindgen. A mismatch produces
 * glue that calls functions the module does not export, and the failure lands
 * at run time in the browser as a name error with no cause attached. So it is
 * checked here, before the module is generated, and the fix is printed as the
 * command to run. */
const root = new URL('../', import.meta.url);
const OUT = 'packages/render/render';
// Cargo builds into CARGO_TARGET_DIR when set; the module is read from there.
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
if (!process.env.WASM_BUILT) execFileSync('cargo', ['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'telperion-render'],
  { cwd: root, stdio: 'inherit', timeout: 900_000 });
// No default module path in the glue: its `new URL('..._bg.wasm',
// import.meta.url)` is a string literal a bundler inlines as base64 text, and
// the entry names the module's path itself on every init.
const made = await mkdtemp(`${TARGET}/bindgen-`);
execFileSync('wasm-bindgen', ['--target', 'web', '--omit-default-module-path', '--out-dir', made,
  `${TARGET}/wasm32-unknown-unknown/release/telperion_render.wasm`],
  { cwd: root, stdio: 'inherit', timeout: 300_000 });
// Strip duplicate JSDoc blocks from the generated JS glue: telperion_render.d.ts
// already ships every type and doc comment. Line-leading `/** ... */` leaves
// line 1's `/* @ts-self-types=... */` intact.
for (const name of await readdir(made)) {
  const bytes = await readFile(`${made}/${name}`);
  place(new URL(`${OUT}/${name}`, root),
    name.endsWith('.js') ? bytes.toString().replace(/^[ \t]*\/\*\*[\s\S]*?\*\/\r?\n/gm, '') : bytes);
}
// The module itself sits beside packages/render/render.ts for the dev server and
// tests; it stays out of dist/ and the published npm package.
const WASM = 'telperion-render.wasm';
place(new URL(`packages/render/${WASM}`, root), await readFile(`${made}/telperion_render_bg.wasm`));
await rm(made, { recursive: true });
console.log(`Built the renderer module and its glue into ${OUT}/, the module beside packages/render/render.ts as ${WASM}.`);
