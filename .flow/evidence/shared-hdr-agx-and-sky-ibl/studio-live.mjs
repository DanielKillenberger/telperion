// Live proof of the Studio page (index.html) on a hardware WebGPU adapter,
// headless: the lit tree, the collider overlay over it, and an obstacle's
// guide, each as a still, with every page and console error counted.
// `BROWSER_URL=http://127.0.0.1:<port> node studio-live.mjs <out-dir>`
// against a served harness (`npx vite --config vite.site.config.ts`).
// The launch flags are tests/browser/landscape.mjs's, which is what hands
// headless Chromium the Vulkan adapter on this machine.
import { mkdir } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium } from 'playwright';

const base = process.env.BROWSER_URL;
const out = process.argv[2];
if (!base || !out) {
  console.error('usage: BROWSER_URL=<served harness> node studio-live.mjs <out-dir>');
  process.exit(1);
}
await mkdir(out, { recursive: true });
const flags = ['--headless=new', '--no-sandbox', '--enable-unsafe-webgpu', '--enable-features=Vulkan',
  '--use-angle=vulkan', '--disable-vulkan-surface', '--ignore-gpu-blocklist'];
const browser = await chromium.launch({ headless: true, args: flags });
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  const errors = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
  await page.goto(`${base}/index.html?species=japanese-maple`);
  const adapter = await page.evaluate(async () => {
    const a = navigator.gpu ? await navigator.gpu.requestAdapter() : null;
    return a ? { fallback: a.isFallbackAdapter, vendor: a.info?.vendor ?? '' } : null;
  });
  if (!adapter || adapter.fallback) {
    console.log(`INCONCLUSIVE: no hardware WebGPU adapter (${JSON.stringify(adapter)})`);
    process.exit(0);
  }
  const colliders = page.getByRole('button', { name: 'Show collision capsules' });
  await colliders.waitFor({ state: 'visible', timeout: 180_000 });
  await page.waitForFunction(() => !document.querySelector('button[aria-label="Show collision capsules"]')?.disabled,
    null, { timeout: 180_000 });
  await page.waitForTimeout(2500);
  const still = (name) => page.screenshot({ path: join(out, name) });
  await still('studio-lit.png');
  await colliders.click();
  await page.waitForTimeout(2500);
  await still('studio-colliders.png');
  await page.getByRole('button', { name: 'Hide collision capsules' }).click();
  await page.getByRole('button', { name: 'Scene', exact: true }).click();
  await page.getByRole('button', { name: 'Obstacles & Pruning' }).first().click();
  const shape = page.locator('.env-shapes button').first();
  await shape.click();
  await page.getByRole('button', { name: 'Place beside the tree' }).click();
  await page.waitForTimeout(4000);
  await still('studio-obstacle-guide.png');
  const obstacles = await page.locator('ul[aria-label="Obstacles"] li').count();
  console.log('studio live:', JSON.stringify({ adapter, errors, obstacles }));
  console.log(errors.length === 0 && obstacles === 1 ? 'PASS: index.html live headless' : 'FAIL');
  process.exit(errors.length === 0 && obstacles === 1 ? 0 : 1);
} finally {
  await browser.close();
}
