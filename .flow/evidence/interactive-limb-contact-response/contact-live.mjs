/* Live proof for interactive-limb-contact-response (AGENTS.md, "Native stills
 * and synchronous helpers do not prove browser streaming"): drives the built
 * bindings in headless Chromium on the hardware Vulkan adapter, never a
 * window. Run against a served dev site:
 *   BROWSER_URL=http://localhost:5191 node .flow/evidence/interactive-limb-contact-response/contact-live.mjs
 * Prints one JSON summary; exits 2 (INCONCLUSIVE) without a WebGPU adapter. */
import { chromium } from 'playwright';

const url = process.env.BROWSER_URL ?? 'http://localhost:5191';
const FLAGS = ['--headless=new', '--no-sandbox', '--enable-unsafe-webgpu', '--enable-features=Vulkan',
  '--use-angle=vulkan', '--disable-vulkan-surface', '--ignore-gpu-blocklist',
  '--disable-background-timer-throttling', '--disable-renderer-backgrounding'];

const browser = await chromium.launch({ headless: true, args: FLAGS });
const page = await browser.newPage({ viewport: { width: 960, height: 640 } });
const errors = [];
page.on('pageerror', e => errors.push(String(e)));
page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
const route = url + '/contact-live';
await page.route(route, r => r.fulfill({ contentType: 'text/html',
  body: '<!doctype html><body style="margin:0"><canvas style="display:block;width:960px;height:640px"></canvas></body>' }));
await page.goto(route);

const result = await page.evaluate(async () => {
  if (!navigator.gpu || !(await navigator.gpu.requestAdapter())) return { inconclusive: 'no WebGPU adapter' };
  const { presetById } = await import('/src/browser/core.ts');
  const { presetToParams, toFamily } = await import('/packages/render/family.ts');
  const { createRenderer } = await import('/packages/render/render.ts');
  const canvas = document.querySelector('canvas');
  const raf = () => new Promise(resolve => requestAnimationFrame(resolve));
  const read = async () => {
    const image = new Image();
    image.src = canvas.toDataURL('image/png');
    await image.decode();
    const off = document.createElement('canvas');
    [off.width, off.height] = [192, 128];
    const ctx = off.getContext('2d', { willReadFrequently: true });
    ctx.drawImage(image, 0, 0, off.width, off.height);
    return ctx.getImageData(0, 0, off.width, off.height).data;
  };
  const changed = (a, b) => {
    let n = 0;
    for (let i = 0; i < a.length; i += 4) {
      if (Math.abs(a[i] - b[i]) + Math.abs(a[i + 1] - b[i + 1]) + Math.abs(a[i + 2] - b[i + 2]) > 24) n++;
    }
    return n;
  };
  /* Frames until `frame()` reports idle (or `ms` pass), counting the busy ones. */
  const run = async (renderer, ms, stopWhenIdle) => {
    const start = performance.now();
    let busy = 0;
    while (performance.now() - start < ms) {
      await raf();
      if (renderer.frame()) busy++;
      else if (stopWhenIdle) return { busy, idleAfterMs: Math.round(performance.now() - start) };
    }
    return { busy, idleAfterMs: null };
  };

  const renderer = await createRenderer(canvas);
  const submitted = renderer.setTree(toFamily({ ...presetToParams(presetById('oregon-white-oak')), seed: 1 }));
  renderer.setCamera(renderer.hero());
  const calm = await run(renderer, 4000, true);
  const rest = await read();
  const restPng = canvas.toDataURL('image/png');
  const { min, max } = submitted.bounds;
  const span = [0, 1, 2].map(k => max[k] - min[k]);
  // A body-sized sphere in the crown's +X flank, pushing it outward, across the view.
  const contact = { centre: [max[0] - 0.2 * span[0], min[1] + 0.62 * span[1], (min[2] + max[2]) / 2],
    radius: 0.25 * span[0], push: [3, 0, 0] };
  renderer.setContacts([contact]);
  const pushed = await run(renderer, 1500, false);
  const held = await read();
  const heldPng = canvas.toDataURL('image/png');
  let refused = null;
  try { renderer.setContacts([{ ...contact, radius: Number.NaN }]); } catch (e) { refused = String(e.message ?? e); }
  renderer.setContacts([]);
  const released = await run(renderer, 90_000, true);
  const after = await read();
  renderer.dispose();
  return { stills: { restPng, heldPng }, bounds: submitted.bounds, contact, calm, pushed, released, refused,
    pixelsChangedWhileHeld: changed(rest, held), pixelsChangedAfterSettle: changed(rest, after),
    sampledPixels: rest.length / 4 };
});
/* The forest in calm: oak A at the origin, oak B 26 m to its right. A world
   sphere in A's crown moves A; the picture's right third, where B stands,
   is compared on its own. */
const forest = result.inconclusive ? null : await page.evaluate(async () => {
  const { loadModule } = await import('/packages/render/module.ts');
  await loadModule();
  // The very binding module `module.ts` initialised (Vite may stamp its URL).
  const served = await (await fetch('/packages/render/module.ts')).text();
  const binding = /from "([^"]*telperion_render\.js[^"]*)"/.exec(served)[1];
  const { WebForestRenderer } = await import(binding);
  const { presetById } = await import('/src/browser/presets.ts');
  const { wire } = await import('/src/browser/wire.ts');
  const canvas = document.querySelector('canvas');
  const raf = () => new Promise(resolve => requestAnimationFrame(resolve));
  const forest = await WebForestRenderer.create(canvas);
  forest.resize(canvas.width = 960, canvas.height = 640);
  forest.setScene(JSON.stringify({ sunAzimuth: 200, sunElevation: 40, windStrength: 0 }));
  forest.setTierMode('hero');
  const family = wire(presetById('oregon-white-oak'));
  forest.addTree(family, 0, 0, 0, 0);
  forest.addTree(family, 26, 0, 3, 1.1);
  forest.setCamera(13, 8, 34, 13, 5, 1);
  const frames = async (n, step) => {
    for (let k = 0; k < n; k++) { await raf(); step?.(k); forest.draw(); }
  };
  const read = async () => {
    const image = new Image();
    image.src = canvas.toDataURL('image/png');
    await image.decode();
    const off = document.createElement('canvas');
    [off.width, off.height] = [192, 128];
    const ctx = off.getContext('2d', { willReadFrequently: true });
    ctx.drawImage(image, 0, 0, off.width, off.height);
    return ctx.getImageData(0, 0, off.width, off.height).data;
  };
  const changed = (a, b, fromColumn) => {
    let n = 0;
    for (let i = 0; i < a.length; i += 4) {
      if ((i / 4) % 192 < fromColumn) continue;
      if (Math.abs(a[i] - b[i]) + Math.abs(a[i + 1] - b[i + 1]) + Math.abs(a[i + 2] - b[i + 2]) > 24) n++;
    }
    return n;
  };
  await frames(120);
  const rest = await read();
  let refused = null;
  try { forest.setContacts(new Float32Array(6)); } catch (e) { refused = String(e.message ?? e); }
  await frames(90, k => {
    forest.setContacts(new Float32Array([4.0, 10.0, 1.0, 3.0, 0, 0, 3]));
    forest.setWindTime(k / 60);
  });
  const held = await read();
  forest.dispose();
  return { refused, pixelsChanged: changed(rest, held, 0), pixelsChangedRightThird: changed(rest, held, 128) };
});
await browser.close();
if (process.env.STILLS_DIR && result.stills) {
  const { writeFile } = await import('node:fs/promises');
  for (const [name, url] of Object.entries(result.stills)) {
    await writeFile(`${process.env.STILLS_DIR}/${name.replace('Png', '')}.png`, Buffer.from(url.split(',')[1], 'base64'));
  }
}
delete result.stills;
console.log(JSON.stringify({ ...result, forest, errors }, null, 2));
if (result.inconclusive) { console.log('INCONCLUSIVE'); process.exit(2); }
const ok = result.calm.idleAfterMs !== null && result.pushed.busy > 0 && result.pixelsChangedWhileHeld > 0
  && result.released.idleAfterMs !== null && result.pixelsChangedAfterSettle === 0
  && result.refused !== null && forest.refused !== null && forest.pixelsChanged > 0
  && errors.every(e => /WebSocket|websocket/.test(e));
console.log(ok ? 'PASS' : 'FAIL');
process.exit(ok ? 0 : 1);
