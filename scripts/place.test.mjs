import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { loadConfigFromFile } from 'vite';
import { expect, it } from 'vitest';
import { place } from './place.mjs';

/* Two tests build the site, and its config puts the binding in place while
 * others read it. In place, a reader found 898,810 of 1,335,669 bytes. */
const READER = `
  const { readFileSync } = require('node:fs');
  const seen = new Set();
  let ends = false;
  process.stdin.on('data', () => { ends = true; });
  (function read() {
    for (let i = 0; i < 20; i++) seen.add(readFileSync(process.argv[1]).length);
    if (ends) { console.log(JSON.stringify([...seen])); process.exit(); }
    setImmediate(read);
  })();
  console.log('reads');
`;

/** The lengths a reader in another process sees while `work` runs. */
async function lengths(file, work) {
  const reader = spawn(process.execPath, ['-e', READER, file], { stdio: ['pipe', 'pipe', 'inherit'] });
  try {
    await once(reader.stdout, 'data');
    await work();
    const said = once(reader.stdout, 'data');
    reader.stdin.write('end');
    return JSON.parse(String((await said)[0]));
  } finally {
    reader.kill();
  }
}

it('never shows a reader a short file', async () => {
  const folder = mkdtempSync(join(tmpdir(), 'telperion-place-'));
  try {
    const file = join(folder, 'module.wasm'), was = Buffer.alloc(8 << 20, 1), is = Buffer.alloc(9 << 20, 2);
    writeFileSync(file, was);
    const seen = await lengths(file, () => { for (let i = 0; i < 100; i++) place(file, i % 2 ? is : was); });
    expect(seen.filter(length => length !== was.length && length !== is.length)).toEqual([]);
    expect(readFileSync(file).equals(is), 'the last one stands').toBe(true);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

it('never shows a reader a short binding while the site builds', async () => {
  const file = 'src/browser/telperion.wasm';
  const built = resolve(process.env.CARGO_TARGET_DIR ?? 'target', 'wasm32-unknown-unknown/release/telperion_wasm.wasm');
  const whole = [statSync(file).size, statSync(built).size];
  const seen = await lengths(file, async () => {
    for (let i = 0; i < 30; i++) await loadConfigFromFile({ command: 'build', mode: 'production' }, 'vite.site.config.ts');
  });
  expect(seen.filter(length => !whole.includes(length))).toEqual([]);
  expect(readFileSync(file).equals(readFileSync(built)), 'the build put it there').toBe(true);
});
