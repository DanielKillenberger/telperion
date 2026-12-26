/* Visible wood and the light of leaves and wood apart, on a graphics card:
 * telperion-heavy 6 --share --gpu 3 --minutes 30 -- node .flow/evidence/<spec>/light-split.mjs [name of a tree] */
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
const out = fileURLToPath(new URL(`raw/${process.env.OUT ?? 'sheet'}/`, here)), p = v => (100 * v).toFixed(1);
mkdirSync(out, { recursive: true });
try {
  for (const [presetId, age] of TREES.filter(t => !process.argv[2] || process.argv.slice(2).includes(t.join('-')))) {
    const page = await browser.newPage();
    page.setDefaultTimeout(1200000);
    page.on('pageerror', e => console.log(String(e)));
    await page.route(`${url}/`, r => r.fulfill({ contentType: 'text/html', body: '<!doctype html>' }));
    await page.goto(`${url}/`);
    const start = performance.now();
    const report = await page.evaluate(async ([path, t]) => (await import(path)).split(t), [`/${fileURLToPath(new URL('light-split.page.mjs', here)).slice(root.length)}`, { presetId, age, shadows: !process.env.BARE, share: Number(process.env.SHARE ?? 1 / 8) }]);
    console.log(`${presetId} ${age}, ${((performance.now() - start) / 1000).toFixed(0)} s`);
    for (const r of report) { console.log(`  ${r.error.toFixed(2)} m ${r.names}`); r.views.forEach((v, i) => console.log(`    ${["with", "against", "above"][i]}: ` + v.map(s => `wood ${p(s.wood)} leaf ${s.leafLight.toFixed(4)} bark ${s.woodLight.toFixed(4)} all ${s.light.toFixed(4)}`).join(" | "))); }
    await page.close();
  }
} finally { await browser.close(); await server.close(); }
