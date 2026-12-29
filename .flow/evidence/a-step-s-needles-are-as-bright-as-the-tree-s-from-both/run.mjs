/* Runs one function of a page module beside this file, on a graphics card:
 * flock <card lock> node run.mjs <page> <function> '<json>' ... */
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { createServer } from 'vite';
const here = new URL('./', import.meta.url), root = fileURLToPath(new URL('../../../', here));
const { compilerOptions: { paths } } = JSON.parse(readFileSync(`${root}tsconfig.json`, 'utf8'));
const own = Object.entries(paths).map(([name, [path]]) => ({ find: new RegExp(`^${name}$`), replacement: root + path }));
const three = [['three', 'module'], ['three/webgpu', 'webgpu'], ['three/tsl', 'tsl']].map(([name, file]) => ({ find: new RegExp(`^${name}$`), replacement: `${root}node_modules/three/build/three.${file}.js` }));
const server = await createServer({ root, configFile: false, cacheDir: `${root}.flow/tmp/vite-light-${process.pid}`, resolve: { alias: [...own, ...three] }, server: { host: '127.0.0.1', port: 0, hmr: false, watch: null }, optimizeDeps: { noDiscovery: true } });
await server.listen();
const url = `http://127.0.0.1:${server.httpServer.address().port}`;
const CARD = '--headless=new --ignore-gpu-blocklist --enable-features=Vulkan --use-angle=vulkan --disable-vulkan-surface --enable-unsafe-webgpu', SOFT = '--use-angle=swiftshader --enable-unsafe-swiftshader --ignore-gpu-blocklist';
const browser = await chromium.launch({ args: ['--no-sandbox', ...(process.env.SOFT ? SOFT : CARD).split(' ')] });
const [module, name, ...asked] = process.argv.slice(2);
try {
  for (const one of asked) {
    const page = await browser.newPage();
    page.setDefaultTimeout(1200000);
    page.on('pageerror', e => console.log(String(e)));
    page.on('console', m => { if ((m.type() === 'error' || m.type() === 'log') && !/websocket/i.test(m.text())) console.log(m.text().slice(0, 3000)); });
    await page.route(`${url}/`, r => r.fulfill({ contentType: 'text/html', body: '<!doctype html>' }));
    await page.goto(`${url}/`);
    const start = performance.now();
    const said = await page.evaluate(async ([path, name, t]) => (await import(path))[name](t), [`/${fileURLToPath(new URL(module, here)).slice(root.length)}`, name, JSON.parse(one)]);
    console.log(`${one}, ${((performance.now() - start) / 1000).toFixed(0)} s`);
    if (said?.pictures) for (const [file, data] of Object.entries(said.pictures)) writeFileSync(new URL(`raw/${file}`, here), Buffer.from(data.split(',')[1], 'base64'));
    for (const line of said?.lines ?? said ?? []) console.log(line);
    await page.close();
  }
} finally { await browser.close(); await server.close(); }
