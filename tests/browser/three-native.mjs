/* Drives `three-native.html` headless on the graphics card and hands the page
 * to one scenario: `BROWSER_URL=... node tests/browser/three-native.mjs
 * <query> <scenario.mjs> [out folder]`. A scenario exports
 * `default async ({ page, out, shot, errors })` and returns what is printed. */
import { mkdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { chromium } from 'playwright';

const [query, scenario, folder = '.flow/evidence/prototype-our-renderer-draws-the-trees-inside-a-three-js/raw'] = process.argv.slice(2);
const [width, height] = (process.env.SIZE ?? '1280x720').split('x').map(Number);
const out = resolve(folder);
await mkdir(out, { recursive: true });
const browser = await chromium.launch({ headless: true, args: [
  '--headless=new', '--no-sandbox', '--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-angle=vulkan',
  '--disable-vulkan-surface', '--ignore-gpu-blocklist', '--disable-background-timer-throttling',
  '--disable-backgrounding-occluded-windows', '--disable-renderer-backgrounding', '--enable-precise-memory-info',
  ...(process.env.FLAGS?.split(' ') ?? []),
] });
let code = 0;
try {
  const page = await browser.newPage({ viewport: { width, height } });
  const errors = [];
  page.on('pageerror', e => errors.push(`page: ${e.message}`));
  page.on('console', m => { if (['error', 'warning'].includes(m.type())) errors.push(`${m.type()}: ${m.text().slice(0, 1500)}`); });
  await page.goto(`${process.env.BROWSER_URL ?? 'http://127.0.0.1:5391'}/${process.env.PAGE ?? 'three-native.html'}?${query}`);
  if (!await page.evaluate(async () => !!await navigator.gpu?.requestAdapter())) throw Error('INCONCLUSIVE: no WebGPU adapter');
  const shot = name => page.screenshot({ path: `${out}/${name}.png` });
  const { default: run } = await import(pathToFileURL(resolve(scenario)));
  const result = await run({ page, out, shot, errors });
  console.log(JSON.stringify({ result, errors: [...new Set(errors)].slice(0, 12) }, null, 1));
} catch (error) {
  console.error(error);
  code = 1;
} finally {
  await browser.close();
}
process.exit(code);
