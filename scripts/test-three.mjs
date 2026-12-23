import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';

/* The Three.js trees alone, moving, lit and at each step of detail: build the
 * core wasm module, serve the source with the workspace's own aliases, and run
 * tests/browser/three-motion.mjs, three-light.mjs and three-steps.mjs, or the
 * one named, in a headless Chromium. It needs WebGL 2,
 * which the software renderer gives, and no WebGPU. BROWSER_URL can target
 * an already-served tree instead. */
const root = new URL('../', import.meta.url);
const { paths } = JSON.parse(readFileSync(new URL('tsconfig.json', root), 'utf8')).compilerOptions;
const alias = Object.entries(paths).map(([name, [path]]) => ({ find: new RegExp(`^${name}$`), replacement: fileURLToPath(new URL(path, root)) }));
let server;
try {
  if (!process.env.BROWSER_URL) {
    execFileSync(process.execPath, ['scripts/build-wasm.mjs'], { stdio: 'inherit', timeout: 600_000 });
    server = await createServer({ configFile: false, resolve: { alias }, server: { host: '127.0.0.1', port: 0, hmr: false } });
    await server.listen();
    process.env.BROWSER_URL = `http://127.0.0.1:${server.httpServer.address().port}`;
  }
  for (const name of process.argv[2] ? [process.argv[2]] : ['three-motion', 'three-light', 'three-steps']) await import(`../tests/browser/${name}.mjs`);
} finally {
  await server?.close();
}
