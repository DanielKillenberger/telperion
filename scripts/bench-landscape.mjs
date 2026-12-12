import { execFileSync } from 'node:child_process';
import { createServer } from 'vite';

/* Full 26 s valley fly-through benchmark for landscape.html (default 1,024 trees):
 * builds Wasm modules unless BROWSER_URL targets an already-served dev server,
 * serves the harness on an ephemeral localhost port, and drives
 * tests/browser/landscape-bench.mjs strictly headless with hardware Vulkan WebGPU. */
let server;
try {
  if (!process.env.BROWSER_URL) {
    for (const build of ['scripts/build-wasm.mjs', 'scripts/build-render.mjs']) {
      execFileSync(process.execPath, [build], { stdio: 'inherit', timeout: 900_000 });
    }
    server = await createServer({ configFile: 'vite.site.config.ts', server: { host: '127.0.0.1', port: 0 } });
    await server.listen();
    process.env.BROWSER_URL = `http://127.0.0.1:${server.httpServer.address().port}`;
  }
  await import('../tests/browser/landscape-bench.mjs');
} finally {
  await server?.close();
}
