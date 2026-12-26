/* Strays and pictures of the coarsest steps, eight trees, on a graphics card:
 * telperion-heavy 6 --share --gpu 3 --minutes 30 -- node .flow/evidence/<spec>/far-sheet.mjs [name of a tree] */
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
const TREES = [['norway-spruce', 12], ['norway-spruce', 30], ['norway-spruce', 60], ['silver-birch', 40], ['oregon-white-oak', 40], ['scots-pine', 40], ['japanese-maple', 40], ['weeping-willow', 40]];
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
    const { report, sheet } = await page.evaluate(async ([path, t]) => (await import(path)).far(t), [`/${fileURLToPath(new URL('far-sheet.page.mjs', here)).slice(root.length)}`, { presetId, age, share: Number(process.env.SHARE ?? 1 / 8), bare: !!process.env.BARE }]);
    writeFileSync(`${out}${presetId}-${age}.png`, Buffer.from(sheet, 'base64'));
    console.log(`${presetId} ${age}, ${((performance.now() - start) / 1000).toFixed(0)} s`);
    for (const r of report) console.log(`  ${r.error.toFixed(2)} m, ${r.tall.toFixed(0)} px, ${r.crown} + ${r.wood}: cover ${p(r.cover.reduce((a, b) => a + b) / r.cover.length)} least ${p(Math.min(...r.cover))}, above ${r.above.map(p).join('/')}, top ${r.top}, outline ${r.outline.toFixed(2)}, above ${r.outlineAbove.toFixed(2)} px, light with ${p(r.light[0])} against ${p(r.light[1])} above ${p(r.light[2])}/${p(r.light[3])} (tree in same pixels ${r.full.map(p).join(' ')})`);
    await page.close();
  }
} finally { await browser.close(); await server.close(); }
