/* What near trees cost the page's thread on the landscape page: script time
 * of every picture with the camera turning, high and on the ground, and while
 * trees are planted; and how long a tree takes to come near where the camera
 * jumps to. A measurement, run by hand on a card nothing else uses:
 * 1,024 trees take 10 GB.
 * `VIEWS=plant,plant` plants two rounds in one opened page.
 * `BROWSER_URL=<npm run dev> node tests/browser/landscape-near.mjs`. */
import { writeFile } from 'node:fs/promises';
import { chromium } from 'playwright';

const { BROWSER_URL, OUT, DENSITY = '1024', SIZE = '1920x1080', VIEWS = 'high,ground,plant', PROFILE } = process.env;
const [width, height] = SIZE.split('x').map(Number);
const browser = await chromium.launch({ headless: true, args: [
  '--headless=new', '--no-sandbox', '--enable-unsafe-webgpu', ...process.platform === 'darwin'
    ? ['--use-angle=metal', '--enable-gpu'] : ['--enable-features=Vulkan', '--use-angle=vulkan', '--disable-vulkan-surface'], '--ignore-gpu-blocklist', '--disable-background-timer-throttling',
  '--disable-renderer-backgrounding',
] });
const errors = [];
const out = { density: +DENSITY, size: SIZE, views: {} };

/** In the page: turns or holds the camera, records, and sums up. */
async function watch({ view, seconds, plant, round }) {
  const bench = window.__landscapeBench, { renderer, pool, placed } = bench;
  const wait = ms => new Promise(r => setTimeout(r, ms));
  // The high pose looks over the valley; the ground pose stands among its trees.
  const spline = JSON.parse(JSON.stringify(window.nearPoses));
  const [ex, ey, ez, tx, ty, tz] = spline[view === 'high' ? 'high' : 'ground'];
  const reach = Math.hypot(tx - ex, tz - ez), facing = Math.atan2(tz - ez, tx - ex);
  let turning = true, begin = Infinity;
  // The trees that belong in the near slots where the camera jumped to: the
  // nearest ones it asks for. The page asks for two more to have them ready;
  // they are not waited for. Each: when it was wanted, and how long it took.
  const SLOTS = 16, jumped = performance.now(), wanted = new Map(), came = new Map();
  const turn = now => {
    if (!turning) return;
    const a = facing + (plant || now < begin ? 0 : 0.9 * Math.sin((now - begin) / 4000));
    renderer.setCamera(ex, ey, ez, ex + reach * Math.cos(a), ty, ez + reach * Math.sin(a));
    if (begin === Infinity) {
      for (const id of renderer.wantedHeroes()) if (!wanted.has(id) && wanted.size < SLOTS) wanted.set(id, now);
      for (const [id, since] of wanted) if (!came.has(id) && renderer.needsHeroRefresh(id)) came.set(id, [now - since, now - jumped]);
    }
    requestAnimationFrame(turn);
  };
  requestAnimationFrame(turn);
  await wait(12000);
  begin = performance.now();
  const sum = (frames) => {
    // A tick that drew nothing counts towards the picture it held up.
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
  // Script outside the page's tick counts in the picture that follows it.
  const planted = [];
  const record = async during => {
    bench.frames.length = 0;
    await during();
    const frames = bench.frames.slice();
    for (const [i, ms] of planted) if (frames[i]) frames[i] = { ...frames[i], jsTotalMs: frames[i].jsTotalMs + ms };
    return { ...sum(frames), plantedMs: planted.map(([, ms]) => +ms.toFixed(1)) };
  };
  // The n-th of a sorted list of times, or null while fewer trees came.
  const nth = (which, n) => { const ms = [...came.values()].map(row => row[which]).sort((a, b) => a - b)[n - 1]; return ms === undefined ? null : Math.round(ms); };
  const all = wanted.size, half = Math.ceil(all / 2);
  const rows = plant ? {} : { near: { wanted: all, came: came.size, waitMs: { half: nth(0, half), all: nth(0, all) }, afterJumpMs: { half: nth(1, half), all: nth(1, all) } } };
  if (!plant) rows.turning = await record(() => wait(seconds * 1000));
  else {
    rows.nothing = await record(() => wait(seconds * 1000));
    const { presetById } = await import('/src/browser/presets.ts'), { wire } = await import('/src/browser/wire.ts');
    window.workerCalls.length = 0;
    rows.planting = await record(async () => {
      for (let i = 0; i < 20; i++) {
        const family = presetById(['oregon-white-oak', 'silver-birch', 'european-beech', 'norway-spruce'][i % 4]);
        family.skeleton.seed = 8000 + 20 * round + i; family.age = 30 + i;
        const id = 100000 + 20 * round + i, json = wire(family), far = 10 + i, a = facing + ((i % 7) - 3) * 0.16;
        await pool.stepTree(id, json, family.age);
        const { age, packed } = await pool.packYear(id, { fullWood: false, passing: false, hero: false });
        pool.rest?.(id); // a build from before trees stood has none
        const [x, z] = [ex + far * Math.cos(a), ez + far * Math.sin(a)];
        const next = bench.frames.length, begun = performance.now();
        placed.set(renderer.addPackedTree(packed, json, x, ey - 1.7, z, i), { id, age });
        planted.push([next, performance.now() - begun]);
        await wait(300);
      }
      await wait(1500);
    });
    // Workers start and end outside the page's tick, on this same thread.
    const calls = what => { const ms = window.workerCalls.filter(c => c[0] === what).map(c => c[1]); return { times: ms.length, worstMs: +Math.max(0, ...ms).toFixed(1) }; };
    rows.planting.workers = { start: calls('start'), end: calls('end') };
  }
  turning = false;
  return rows;
}

try {
  const page = await browser.newPage({ viewport: { width, height } });
  page.on('pageerror', e => { errors.push(`page: ${e.message}`); console.error(errors.at(-1)); });
  page.on('console', m => { if (m.type() === 'error') errors.push(m.text().slice(0, 500)); });
  await page.addInitScript(() => {
    const calls = window.workerCalls = [];
    window.Worker = class extends Worker {
      constructor(...args) { const from = performance.now(); super(...args); calls.push(['start', performance.now() - from]); }
      terminate() { const from = performance.now(); super.terminate(); calls.push(['end', performance.now() - from]); }
    };
  });
  await page.goto(`${BROWSER_URL}/landscape.html?density=${DENSITY}&bench=1`);
  if (!await page.evaluate(async () => !!await navigator.gpu?.requestAdapter())) throw Error('INCONCLUSIVE: no WebGPU adapter');
  await page.waitForFunction(() => document.querySelector('.ls-error-body, .restart, [data-no-webgpu]') || window.__landscapeBench?.frames.length > 10, null, { timeout: 150_000 });
  const stopped = await page.evaluate(() => document.querySelector('.ls-error-body, .restart, [data-no-webgpu]')?.textContent);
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
  for (const [round, view] of VIEWS.split(',').entries()) {
    if (PROFILE) { await cdp.send('Profiler.enable'); await cdp.send('Profiler.setSamplingInterval', { interval: 250 }); await cdp.send('Profiler.start'); }
    const name = out.views[view] ? `${view} ${round + 1}` : view; // a view may be asked for again
    out.views[name] = await page.evaluate(`(${watch})(${JSON.stringify({ view, seconds: 12, plant: view === 'plant', round })})`);
    if (PROFILE) {
      const { profile } = await cdp.send('Profiler.stop');
      const names = new Map(profile.nodes.map(n => [n.id, n.callFrame.functionName])), ms = new Map();
      profile.samples.forEach((id, i) => ms.set(names.get(id), (ms.get(names.get(id)) ?? 0) + profile.timeDeltas[i] / 1000));
      out.views[name].profile = [...ms].sort((a, b) => b[1] - a[1]).slice(0, 40).map(([k, v]) => `${v.toFixed(0)} ms ${k.slice(0, 150)}`);
    }
    if (OUT) await page.screenshot({ path: OUT.replace(/\.json$/, `-${name}.png`) });
  }
  const fatal = await page.evaluate(() => document.querySelector('.ls-error-body, .restart, [data-no-webgpu]')?.textContent);
  if (fatal) errors.push(fatal);
} finally {
  await browser.close();
}
out.errors = errors;
console.log(JSON.stringify(out, null, 1));
if (OUT) await writeFile(OUT, JSON.stringify(out, null, 1));
if (errors.length) process.exitCode = 1;
