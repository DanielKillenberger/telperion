/* What near trees cost the page's thread on the landscape page: script time
 * of every picture with the camera turning, high and on the ground, and while
 * trees are planted; and how long a tree takes to come near where the camera
 * jumps to. A measurement, run by hand on a card nothing else uses:
 * 1,024 trees take 10 GB.
 * `BROWSER_URL=<npm run dev> node tests/browser/landscape-near.mjs`. */
import { writeFile } from 'node:fs/promises';
import { chromium } from 'playwright';
import { MAX_QUIET_SECONDS, QuietError, withQuiet } from '../../scripts/quiet.mjs';

const { BROWSER_URL, OUT, DENSITY = '1024', SIZE = '1920x1080', VIEWS = 'high,ground,plant', PROFILE } = process.env;
const [width, height] = SIZE.split('x').map(Number);
const browser = await chromium.launch({ headless: true, args: [
  '--headless=new', '--no-sandbox', '--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-angle=vulkan',
  '--disable-vulkan-surface', '--ignore-gpu-blocklist', '--disable-background-timer-throttling',
  '--disable-renderer-backgrounding',
] });
const errors = [];
const out = { density: +DENSITY, size: SIZE, views: {} };

/** In the page: jumps to the pose, waits 12 s for near heroes to settle, and leaves the turn loop running. */
async function startNear({ view, plant }) {
  const bench = window.__landscapeBench, { renderer } = bench;
  const wait = ms => new Promise(r => setTimeout(r, ms));
  const spline = JSON.parse(JSON.stringify(window.nearPoses));
  const [ex, ey, ez, tx, ty, tz] = spline[view === 'high' ? 'high' : 'ground'];
  const reach = Math.hypot(tx - ex, tz - ez), facing = Math.atan2(tz - ez, tx - ex);
  const state = window.__nearState = { turning: true, begin: Infinity, ex, ey, ez, ty, reach, facing, plant };
  const SLOTS = 16, jumped = performance.now(), wanted = new Map(), came = new Map();
  let settled = false;
  const turn = now => {
    if (!state.turning) return;
    const a = facing + (plant || now < state.begin ? 0 : 0.9 * Math.sin((now - state.begin) / 4000));
    renderer.setCamera(ex, ey, ez, ex + reach * Math.cos(a), ty, ez + reach * Math.sin(a));
    if (!settled) {
      for (const id of renderer.wantedHeroes()) if (!wanted.has(id) && wanted.size < SLOTS) wanted.set(id, now);
      for (const [id, since] of wanted) if (!came.has(id) && renderer.needsHeroRefresh(id)) came.set(id, [now - since, now - jumped]);
    }
    requestAnimationFrame(turn);
  };
  requestAnimationFrame(turn);
  await wait(12000);
  settled = true;
  const nth = (which, n) => { const ms = [...came.values()].map(row => row[which]).sort((a, b) => a - b)[n - 1]; return ms === undefined ? null : Math.round(ms); };
  const all = wanted.size, half = Math.ceil(all / 2);
  return plant ? {} : { near: { wanted: all, came: came.size, waitMs: { half: nth(0, half), all: nth(0, all) }, afterJumpMs: { half: nth(1, half), all: nth(1, all) } } };
}

/** In the page: records one timed window (`turning`, `nothing`, or `planting`). */
async function recordNear({ seconds, doPlant }) {
  const bench = window.__landscapeBench, { renderer, pool, placed } = bench;
  const state = window.__nearState;
  const { ex, ey, ez, facing } = state;
  const wait = ms => new Promise(r => setTimeout(r, ms));
  state.begin = performance.now();
  const sum = (frames) => {
    const none = { jsTotalMs: 0, windMs: 0, nearWindMs: 0 };
    let held = none;
    const shown = frames.flatMap(f => {
      const all = { ...f };
      for (const ms in none) all[ms] = (f[ms] ?? 0) + held[ms];
      held = f.skipped ? all : none;
      return f.skipped ? [] : [all];
    });
    const of = pick => { const v = shown.map(pick).sort((a, b) => a - b); const q = s => +(v[Math.min(v.length - 1, Math.floor(s * v.length))] ?? 0).toFixed(2); return { median: q(0.5), p99: q(0.99), worst: q(1) }; };
    return {
      pictures: shown.length, heroes: of(f => f.heroTrees), uploads: frames.filter(f => f.uploaded).length,
      script: of(f => f.jsTotalMs), wind: of(f => f.windMs), nearWind: of(f => f.nearWindMs), decode: of(f => f.decodeMs), wanted: of(f => f.wantedMs), draw: of(f => f.drawCpuMs),
      gap: of(f => f.presentedDtMs), gapsOver33: shown.filter(f => f.presentedDtMs > 33).length,
      scriptOver4: shown.filter(f => f.jsTotalMs > 4).length, scriptOver8: shown.filter(f => f.jsTotalMs > 8).length, scriptOver33: shown.filter(f => f.jsTotalMs > 33).length,
      windOver1: shown.filter(f => f.windMs > 1).length,
      nearWindOver1: shown.filter(f => f.nearWindMs > 1).length,
      ticksOver4: frames.filter(f => f.jsTotalMs > 4).length, decodesOver4: frames.filter(f => f.decodeMs > 4).length,
    };
  };
  const planted = [];
  bench.frames.length = 0;
  if (!doPlant) {
    await wait(seconds * 1000);
  } else {
    const { presetById } = await import('/src/browser/presets.ts'), { wire } = await import('/src/browser/wire.ts');
    for (let i = 0; i < 20; i++) {
      const family = presetById(['oregon-white-oak', 'silver-birch', 'european-beech', 'norway-spruce'][i % 4]);
      family.skeleton.seed = 8000 + i; family.age = 30 + i;
      const id = 100000 + i, json = wire(family), far = 10 + i, a = facing + ((i % 7) - 3) * 0.16;
      await pool.stepTree(id, json, family.age);
      const { age, packed } = await pool.packYear(id, { fullWood: false, passing: false, hero: false });
      const [x, z] = [ex + far * Math.cos(a), ez + far * Math.sin(a)];
      const next = bench.frames.length, begun = performance.now();
      placed.set(renderer.addPackedTree(packed, json, x, ey - 1.7, z, i), { id, age });
      planted.push([next, performance.now() - begun]);
      await wait(300);
    }
    await wait(1500);
  }
  const frames = bench.frames.slice();
  state.begin = Infinity;
  for (const [i, ms] of planted) if (frames[i]) frames[i] = { ...frames[i], jsTotalMs: frames[i].jsTotalMs + ms };
  return { ...sum(frames), plantedMs: planted.map(([, ms]) => +ms.toFixed(1)) };
}

try {
  const page = await browser.newPage({ viewport: { width, height } });
  page.on('pageerror', e => { errors.push(`page: ${e.message}`); console.error(errors.at(-1)); });
  page.on('console', m => { if (m.type() === 'error') errors.push(m.text().slice(0, 500)); });
  await page.goto(`${BROWSER_URL}/landscape.html?density=${DENSITY}&bench=1`);
  if (!await page.evaluate(async () => !!await navigator.gpu?.requestAdapter())) throw Error('INCONCLUSIVE: no WebGPU adapter');
  await page.waitForFunction(() => document.querySelector('.ls-error') || window.__landscapeBench?.frames.length > 10, null, { timeout: 150_000 });
  const stopped = await page.locator('.ls-error').textContent({ timeout: 100 }).catch(() => null);
  if (stopped) throw Error(`the page stopped: ${stopped}`);
  const drawn = await page.evaluate(() => window.__landscapeBench.density);
  if (drawn !== +DENSITY) throw Error(`the page has no density ${DENSITY}; it drew ${drawn}`);
  await page.keyboard.press('Space'); // the tour stops; the scenario holds the camera
  await page.evaluate(async () => {
    const { WebForestRenderer } = await import('/packages/render/render/telperion_render.js');
    window.nearPoses = { high: [...WebForestRenderer.landscapeCameraAt(0)], ground: [...WebForestRenderer.landscapeCameraAt(20)] };
    const g = window.nearPoses.ground, y = WebForestRenderer.landscapeTerrainHeight(g[0], g[2]) + 1.7;
    g[4] += y - g[1]; g[1] = y;
  });
  const cdp = await page.context().newCDPSession(page);
  for (const view of VIEWS.split(',')) {
    const plant = view === 'plant';
    if (PROFILE) { await cdp.send('Profiler.enable'); await cdp.send('Profiler.setSamplingInterval', { interval: 250 }); await cdp.send('Profiler.start'); }
    try {
      const rows = await page.evaluate(`(${startNear})(${JSON.stringify({ view, plant })})`);
      if (!plant) {
        rows.turning = await withQuiet(MAX_QUIET_SECONDS, () =>
          page.evaluate(`(${recordNear})(${JSON.stringify({ seconds: 12, doPlant: false })})`),
        );
      } else {
        rows.nothing = await withQuiet(MAX_QUIET_SECONDS, () =>
          page.evaluate(`(${recordNear})(${JSON.stringify({ seconds: 12, doPlant: false })})`),
        );
        rows.planting = await withQuiet(MAX_QUIET_SECONDS, () =>
          page.evaluate(`(${recordNear})(${JSON.stringify({ seconds: 12, doPlant: true })})`),
        );
      }
      out.views[view] = rows;
    } catch (err) {
      if (err instanceof QuietError) {
        out.views[view] = { quiet_error: err.message };
        errors.push(`${view}: ${err.message}`);
      } else {
        throw err;
      }
    } finally {
      await page.evaluate(() => { if (window.__nearState) window.__nearState.turning = false; }).catch(() => {});
    }
    if (PROFILE) {
      const { profile } = await cdp.send('Profiler.stop');
      if (!out.views[view]?.quiet_error) {
        const names = new Map(profile.nodes.map(n => [n.id, n.callFrame.functionName])), ms = new Map();
        profile.samples.forEach((id, i) => ms.set(names.get(id), (ms.get(names.get(id)) ?? 0) + profile.timeDeltas[i] / 1000));
        out.views[view].profile = [...ms].sort((a, b) => b[1] - a[1]).slice(0, 40).map(([k, v]) => `${v.toFixed(0)} ms ${k.slice(0, 150)}`);
      }
    }
    if (OUT) await page.screenshot({ path: OUT.replace(/\.json$/, `-${view}.png`) });
  }
  const fatal = await page.locator('.ls-error').textContent({ timeout: 100 }).catch(() => null);
  if (fatal) errors.push(fatal);
} finally {
  await browser.close();
}
out.errors = errors;
console.log(JSON.stringify(out, null, 1));
if (OUT) await writeFile(OUT, JSON.stringify(out, null, 1));
if (errors.length) process.exitCode = 1;
