/* The shadow of a tree in a ThreeForest without `shadowLayer`, just past the
 * change to its first far step, the sun 15 degrees high, on a graphics card:
 * telperion-heavy 6 --share --gpu 3 --minutes 30 -- node .flow/evidence/<spec>/low-sun.mjs [name of a tree] */
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { createServer } from 'vite';
const here = new URL('./', import.meta.url), root = fileURLToPath(new URL('../../../', here));
const { compilerOptions: { paths } } = JSON.parse((await import('node:fs')).readFileSync(`${root}tsconfig.json`, 'utf8'));
const own = Object.entries(paths).map(([name, [path]]) => ({ find: new RegExp(`^${name}$`), replacement: root + path }));
const three = [['three', 'module'], ['three/webgpu', 'webgpu'], ['three/tsl', 'tsl']].map(([name, file]) => ({ find: new RegExp(`^${name}$`), replacement: `${root}node_modules/three/build/three.${file}.js` }));
const server = await createServer({ root, configFile: false, cacheDir: `${root}.flow/tmp/vite-far`, resolve: { alias: [...own, ...three] }, server: { host: '127.0.0.1', port: 0, hmr: false, watch: null }, optimizeDeps: { noDiscovery: true } });
await server.listen();
const url = `http://127.0.0.1:${server.httpServer.address().port}`;
const browser = await chromium.launch({ args: '--no-sandbox --headless=new --ignore-gpu-blocklist --enable-features=Vulkan --use-angle=vulkan --disable-vulkan-surface --enable-unsafe-webgpu'.split(' ') });
const TREES = [['norway-spruce', 12], ['norway-spruce', 30], ['norway-spruce', 60], ['silver-birch', 40], ['oregon-white-oak', 40], ['scots-pine', 40]];
const out = fileURLToPath(new URL(`raw/${process.env.OUT ?? 'sheet'}/`, here));
mkdirSync(out, { recursive: true });
try {
  for (const [presetId, age] of TREES.filter(t => !process.argv[2] || process.argv.slice(2).includes(t.join('-')))) {
    const page = await browser.newPage();
    page.setDefaultTimeout(1200000);
    page.on('pageerror', e => console.log(String(e)));
    await page.route(`${url}/`, r => r.fulfill({ contentType: 'text/html', body: '<!doctype html>' }));
    await page.goto(`${url}/`);
    const start = performance.now();
    const { report, sheet } = await page.evaluate(async ([path, t]) => (await import(path)).low(t), [`/${fileURLToPath(new URL('low-sun.page.mjs', here)).slice(root.length)}`, { presetId, age }]);
    writeFileSync(`${out}low-sun-${presetId}-${age}.png`, Buffer.from(sheet, 'base64'));
    console.log(`${presetId} ${age}, ${((performance.now() - start) / 1000).toFixed(0)} s: ${report}`);
    await page.close();
  }
} finally { await browser.close(); await server.close(); }
