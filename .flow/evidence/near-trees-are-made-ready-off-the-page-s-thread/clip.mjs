/* The sway of near trees, side by side: left stepped on the page's thread as
 * before, right in the wind worker, one picture late. Writes the frames and
 * says how the pictures compare. Run against the site's dev server:
 * `telperion-heavy 3 --share --gpu 2 -- node clip.mjs <server> <out folder>`,
 * then `ffmpeg -framerate 30 -i %03d.png -crf 26 -pix_fmt yuv420p sway.mp4`. */
import { mkdir } from 'node:fs/promises';
import { chromium } from 'playwright';

const [base, out] = process.argv.slice(2), FRAMES = 240;
await mkdir(out, { recursive: true });
const browser = await chromium.launch({ headless: true, args: [
  '--headless=new', '--no-sandbox', '--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-angle=vulkan',
  '--disable-vulkan-surface', '--ignore-gpu-blocklist', '--disable-backgrounding-occluded-windows',
] });
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
  const errors = [];
  page.on('pageerror', e => errors.push(e.message));
  page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
  await page.goto(`${base}/src/browser/wire.ts`);
  await page.evaluate(async () => {
    document.body.style.cssText = 'margin:0;display:flex';
    document.body.innerHTML = '<canvas width="640" height="720"></canvas><canvas width="640" height="720"></canvas>';
    const { WebForestRenderer, WebTreeWorker } = await import('/packages/render/render/telperion_render.js');
    const { loadModule } = await import('/packages/render/module.ts');
    const { NearWind } = await import('/packages/render/near-wind.ts');
    const { presetById } = await import('/src/browser/presets.ts'), { wire } = await import('/src/browser/wire.ts');
    if (!await navigator.gpu?.requestAdapter()) throw Error('INCONCLUSIVE: no WebGPU adapter');
    await loadModule();
    const canvases = [...document.querySelectorAll('canvas')], worker = new WebTreeWorker(), sides = [];
    for (const canvas of canvases) {
      const forest = await WebForestRenderer.create(canvas);
      forest.setScene(JSON.stringify({ sunAzimuth: 110, sunElevation: 32, windStrength: 0.6, windDirection: 90, windGust: 0.8 }));
      forest.setMaxHeroes(8);
      forest.setCamera(0, 2.2, 13, 0, 4, 0);
      sides.push(forest);
    }
    const near = new NearWind(sides[1], err => { throw err; });
    ['silver-birch', 'yoshino-cherry', 'oregon-white-oak'].forEach((id, i) => {
      const family = presetById(id);
      family.age = 16 + 4 * i;
      family.skeleton.seed = i + 1;
      const json = wire(family);
      worker.stepTreeYear(i, json, family.age);
      const packed = worker.packTree(i, false, false, false), detail = worker.refineHero(i);
      for (const forest of sides) {
        forest.setTierMode('hero');
        forest.submitHeroMeshBytes(forest.addPackedTree(packed, json, 3.6 * (i - 1), 0, -2 * (i % 2), i), detail);
      }
    });
    const pixels = () => canvases.map(c => {
      const copy = new OffscreenCanvas(c.width, c.height).getContext('2d');
      copy.drawImage(c, 0, 0);
      return copy.getImageData(0, 0, c.width, c.height).data;
    });
    const apart = (a, b) => { let n = 0; for (let i = 0; i < a.length; i += 4) if (Math.abs(a[i] - b[i]) + Math.abs(a[i + 1] - b[i + 1]) + Math.abs(a[i + 2] - b[i + 2]) > 6) n++; return n / (a.length / 4); };
    let before;
    window.step = async (i, settle) => {
      for (const forest of sides) forest.setWindTime(i / 30);
      if (settle) await near.settle(); else near.ask();
      await new Promise(requestAnimationFrame);
      const stats = sides.map(f => JSON.parse(f.draw()));
      const [left, right] = pixels();
      const row = { now: apart(left, right), late: before && apart(before, right), moved: before && apart(before, left), hero: stats.map(s => s.hero) };
      before = left;
      return row;
    };
  });
  const rows = [];
  for (let i = 1; i <= 60; i++) await page.evaluate(i => window.step(i, false), i); // near trees arrive
  for (let i = 0; i < FRAMES; i++) {
    rows.push(await page.evaluate(i => window.step(i, false), 61 + i));
    await page.screenshot({ path: `${out}/${String(i).padStart(3, '0')}.png` });
  }
  const settled = [];
  for (let i = 0; i < 5; i++) settled.push((await page.evaluate(i => window.step(i, true), 301 + i)).now);
  const most = pick => Math.max(...rows.slice(1).map(pick)), share = v => `${(100 * v).toFixed(3)} %`;
  console.log({
    heroes: rows.at(-1).hero, 'left moves between pictures, up to': share(most(r => r.moved)),
    'right against the left of one picture before, up to': share(most(r => r.late)),
    'right settled at the same time, up to': share(Math.max(...settled)), errors,
  });
  if (errors.length) process.exitCode = 1;
} finally {
  await browser.close();
}
