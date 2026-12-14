/* Live Studio proof for species-yoshino-cherry: opens Tree Studio on the
 * cherry in headless Chromium with the landscape rig's Vulkan WebGPU flags,
 * waits for the tree, and writes a screenshot. Never headed. Reports
 * INCONCLUSIVE, never pass, when no WebGPU adapter is offered.
 *   node .flow/evidence/species-yoshino-cherry/studio-live.mjs <base-url> <out.png> */
import { chromium } from 'playwright';

const [base, out] = process.argv.slice(2);
const FLAGS = [
  '--headless=new',
  '--no-sandbox',
  '--enable-unsafe-webgpu',
  '--enable-features=Vulkan',
  '--use-angle=vulkan',
  '--disable-vulkan-surface',
  '--ignore-gpu-blocklist',
];
const browser = await chromium.launch({ headless: true, args: FLAGS });
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  const errors = [];
  page.on('pageerror', e => errors.push(String(e)));
  page.on('console', m => m.type() === 'error' && !m.text().includes('404') && errors.push(m.text()));
  await page.goto(`${base}/apps/studio/index.html?species=yoshino-cherry&seed=42&age=40`);
  const adapter = await page.evaluate(async () => {
    const a = await navigator.gpu?.requestAdapter({ powerPreference: 'high-performance' });
    return a ? { vendor: a.info?.vendor, description: a.info?.description, fallback: a.isFallbackAdapter } : null;
  });
  if (!adapter || adapter.fallback) {
    console.log(`INCONCLUSIVE: no hardware WebGPU adapter (${JSON.stringify(adapter)})`);
    process.exit(2);
  }
  const exportButton = page.getByRole('button', { name: 'Export .glb' });
  await exportButton.waitFor({ state: 'visible', timeout: 60_000 });
  await page.waitForFunction(
    () => [...document.querySelectorAll('button')].some(b => b.textContent.includes('Export .glb') && !b.disabled),
    null,
    { timeout: 120_000 },
  );
  await page.waitForTimeout(3000);
  const header = await page.evaluate(() => document.querySelector('h1')?.parentElement?.innerText ?? '');
  await page.screenshot({ path: out });
  console.log(JSON.stringify({ adapter, header: header.replace(/\s+/g, ' ').slice(0, 300), errors }));
  if (errors.length) process.exit(1);
  console.log('PASS: Tree Studio drew yoshino-cherry live');
} finally {
  await browser.close();
}
