// The page's Wasm memory while it takes a tree from its worker, on a real card:
//   BROWSER_URL=<npm run dev> node page.mjs <rows.json> [picture.png]
// A Studio worker glimpses and builds the tree, the renderer takes the packet,
// and MiB of the page's own Wasm memory are printed at each step.
import { createRequire } from 'node:module';
import { readFileSync } from 'node:fs';
const { chromium } = createRequire(`${process.cwd()}/`)('playwright');
const [tree, picture] = process.argv.slice(2);
const browser = await chromium.launch({ headless: true, args: ['--enable-unsafe-webgpu', '--enable-features=Vulkan',
  '--use-angle=vulkan', '--disable-vulkan-surface', '--ignore-gpu-blocklist'] });
try {
  const page = await browser.newPage({ viewport: { width: 900, height: 900 } });
  const errors = [];
  page.on('pageerror', e => errors.push(e.message));
  await page.route('**/bare-page', r => r.fulfill({ contentType: 'text/html', body: '<canvas width=900 height=900></canvas>' }));
  await page.goto(`${process.env.BROWSER_URL ?? 'http://localhost:5173'}/bare-page`);
  const out = await page.evaluate(async text => {
    const { default: init } = await import('/packages/render/render/telperion_render.js');
    const { createRenderer } = await import('/packages/render/render.ts');
    const { memory } = await init({ module_or_path: fetch('/packages/render/telperion-render.wasm') });
    const mib = () => +(memory.buffer.byteLength / 2 ** 20).toFixed(1);
    const worker = new Worker('/apps/studio/growth-worker.ts', { type: 'module' });
    const ask = (type, requestId) => new Promise((done, fail) => {
      worker.onmessage = ({ data }) => data.type === 'error' ? fail(Error(data.message)) : done(data);
      worker.postMessage({ type, requestId, familyWire: text, ...(type === 'build' && { includeWindMaps: false }) });
    });
    const at = { start: mib() };
    const renderer = await createRenderer(document.querySelector('canvas'));
    at.renderer = mib();
    await ask('glimpse', 1);
    const { buffer } = await ask('build', 2);
    at.packet = +(buffer.byteLength / 2 ** 20).toFixed(1);
    at.received = mib();
    const since = performance.now();
    renderer.submitStudio(JSON.parse(text), new Uint8Array(buffer));
    at.submitMs = Math.round(performance.now() - since);
    at.submitted = mib();
    await new Promise(done => setTimeout(done, 3000));
    at.drawn = mib();
    return at;
  }, readFileSync(tree, 'utf8'));
  if (picture) await page.screenshot({ path: picture });
  console.log(JSON.stringify({ tree, ...out, errors }));
} finally { await browser.close(); }
