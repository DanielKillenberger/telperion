import { mkdir } from 'node:fs/promises';
import { join } from 'node:path';
import { reportGrowthTimeout } from './landscape-timeout.mjs';
import { chromium } from 'playwright';

const BASE_URL = process.env.BROWSER_URL;
if (!BASE_URL) {
  console.error('BROWSER_URL is required (run via `npm run test:landscape`).');
  process.exit(1);
}

const STILLS_DIR = process.env.LANDSCAPE_STILLS_DIR || '';
// A Mac has Metal alone: no adapter with Vulkan asked for, nor in the headless
// shell Playwright takes unless told to run the whole browser.
const LINUX = process.platform === 'linux';
const HARDWARE_FLAGS = [
  '--headless=new',
  '--no-sandbox',
  '--enable-unsafe-webgpu',
  ...(LINUX ? ['--enable-features=Vulkan', '--use-angle=vulkan', '--disable-vulkan-surface'] : []),
  '--ignore-gpu-blocklist',
  '--disable-background-timer-throttling',
  '--disable-backgrounding-occluded-windows',
  '--disable-renderer-backgrounding',
];

function percentile(values, p) {
  if (!values.length) return 0;
  const sorted = [...values].sort((a, b) => a - b);
  const idx = Math.min(sorted.length - 1, Math.max(0, Math.ceil(sorted.length * p) - 1));
  return sorted[idx];
}

/* A forest of cherries in open flower. The valley's own trees bear none, so
 * only this has the browser compile the shader flowers are drawn with. */
async function inFlower() {
  // As a phone opens it: eight trees.
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true });
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (msg) => msg.type() === 'error' && errors.push(msg.text()));
  await page.addInitScript(() => {
    const draw = GPUDevice.prototype.createShaderModule;
    GPUDevice.prototype.createShaderModule = function (told) {
      window.flowers ||= told.label === 'forest flower';
      return draw.call(this, told);
    };
  });
  await page.route(/landscape-tour\.ts/, async (route) => {
    const response = await route.fetch();
    const body = (await response.text()).replace(/presetId: "[a-z-]+"/g, 'presetId: "yoshino-cherry"');
    await route.fulfill({ response, body });
  });
  await page.goto(`${BASE_URL.replace(/\/$/, '')}/landscape.html?density=8`);
  await page.waitForFunction(() => {
    const m = window.__landscapeMetrics;
    return document.querySelector('.landscape-error, [role="alert"] .ls-error-body')
      || (m?.ready && !m.loading && m.totalFrames > 10);
  }, null, { timeout: 60_000, polling: 200 });
  const { flowers, trees } = await page.evaluate(() => ({
    flowers: !!window.flowers, trees: window.__landscapeMetrics?.treesMature,
  }));
  if (STILLS_DIR) await page.screenshot({ path: join(STILLS_DIR, 'landscape-in-flower.png') });
  await page.close();
  console.log('cherries in flower', JSON.stringify({ trees, flowers, errors: errors.length }));
  if (errors.length) return [`cherries in flower: ${errors.join('; ')}`];
  return flowers && trees === 8 ? [] : ['no cherry of the forest came into flower'];
}

const browser = await chromium.launch({ headless: true, channel: LINUX ? undefined : 'chromium', args: HARDWARE_FLAGS });
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
  const errors = [];
  page.on('pageerror', (e) => errors.push(`pageerror: ${e.message}`));
  page.on('console', (msg) => {
    if (msg.type() === 'error') errors.push(`console.error: ${msg.text()}`);
  });

  await page.goto(`${BASE_URL.replace(/\/$/, '')}/landscape.html`, {
    waitUntil: 'domcontentloaded',
    timeout: 30_000,
  });

  // Observe the draw loop through growth, including partial first passes.
  // Use presented intervals so a dropped frame counts against the budget.
  await page.evaluate(() => {
    const probe = window.growthProbe = {
      steps: [], peakMb: 0, intervals: [], partial: false,
      firstHeroStep: null, growingHeroes: 0, growingUploads: 0,
    };
    let last = -1;
    const sample = () => {
      const m = window.__landscapeMetrics;
      // Compare with a few seconds ago even when the steps have stopped.
      const now = performance.now();
      if (m && (!probe.checkpoint || now - probe.checkpoint.ms >= 5000)) {
        probe.previous = probe.checkpoint;
        probe.checkpoint = {
          ms: now, simulated: m.growthStepsSimulated,
          applied: m.growthStepsApplied, presented: m.growthStepsPresented,
        };
      }
      if (m?.ready) {
        probe.peakMb = Math.max(probe.peakMb, m.gpuMb);
        if (m.totalFrames !== last && !m.stats.skipped && m.recentRafMs.length) {
          probe.intervals.push(m.recentRafMs.at(-1));
          last = m.totalFrames;
        }
        if (m.treesSprouted > 0 && m.treesSprouted < 256) probe.partial = true;
        if (m.loading && m.treesMature < 256 && !m.stats.skipped) {
          probe.growingUploads = Math.max(probe.growingUploads, m.heroUploads);
          probe.growingHeroes = Math.max(probe.growingHeroes, m.stats.hero);
          if (m.stats.hero > 0) probe.firstHeroStep ??= m.growthStepsApplied;
        }
        if (m.growthStepsApplied !== probe.steps.at(-1)) probe.steps.push(m.growthStepsApplied);
        if (!m.loading) return;
      }
      requestAnimationFrame(sample);
    };
    sample();
  });
  const onTimeout = (error) => reportGrowthTimeout(page, error);
  if (STILLS_DIR) {
    await mkdir(STILLS_DIR, { recursive: true });
    const growing = await page.waitForFunction(() => {
      const m = window.__landscapeMetrics;
      if (document.querySelector('[data-no-webgpu], .landscape-error, [role="alert"] .ls-error-body') || (m?.ready && !m.loading)) return 'done';
      if (m?.ready && m.treesMature < 256 && !m.stats.skipped && m.stats.hero > 0 && m.heroUploads > 0) return 'hero';
    }, null, { timeout: 180_000, polling: 100 }).catch(onTimeout);
    if (await growing.jsonValue() === 'hero') {
      await page.screenshot({ path: join(STILLS_DIR, 'landscape-growing.png') });
    }
  }
  const readyState = await page.waitForFunction(
    () => {
      if (document.querySelector('[data-no-webgpu]')) return { kind: 'error', text: 'WebGPU is unavailable: still view' };
      const errEl = document.querySelector('.landscape-error, [role="alert"] .ls-error-body');
      if (errEl && errEl.textContent && errEl.textContent.trim().length > 0) {
        return { kind: 'error', text: errEl.textContent.trim() };
      }
      const m = window.__landscapeMetrics;
      if (m && m.ready && !m.loading && m.totalFrames > 10) {
        return { kind: 'ready', metrics: m };
      }
      return null;
    },
    null,
    { timeout: 180_000, polling: 200 },
  ).catch(onTimeout);
  const init = await readyState.jsonValue();
  if (init.kind === 'error') {
    const adapterUnavailable = /^(?:WebGPU is (?:unavailable:|not available in this browser)|no hardware GPU adapter;)/i.test(init.text);
    if (adapterUnavailable) {
      console.log(`INCONCLUSIVE: headless Chromium WebGPU unavailable (${init.text})`);
      process.exitCode = 2;
    } else {
      console.error(`FAIL: landscape page error: ${init.text}`);
      process.exitCode = 1;
    }
    await browser.close();
    process.exit();
  }

  const probe = await page.evaluate(() => window.growthProbe);
  const { firstTreeMs, growthMs, growthStepsApplied, treesMature, compactions, packMs } = init.metrics;
  const growthP95 = percentile(probe.intervals, 0.95);
  const growth = {
    firstTreeMs, growthMs, growthStepsApplied, treesMature, compactions, packMs,
    stepsPerSecond: growthStepsApplied * 1000 / growthMs,
    growthP95, peakMb: probe.peakMb, updates: probe.steps.length,
    firstHeroStep: probe.firstHeroStep, growingHeroes: probe.growingHeroes,
    growingUploads: probe.growingUploads,
    samples: probe.steps.filter((_, i) => i % Math.ceil(probe.steps.length / 8) === 0),
  };
  console.log('live growth', JSON.stringify(growth));

  // Phase 1: Moving tour (5.5 s) — verify active streaming in motion & smooth rAF pacing.
  // Maturity time varies across machines. Begin at the same foreground
  // chapter every time, and count only new uploads in this window.
  await page.getByRole('button', { name: 'More', exact: true }).click();
  await page.getByRole('button', { name: /Creekside/ }).click();
  await page.keyboard.press('Escape');
  await page.locator('#valley-options').waitFor({ state: 'hidden' });
  // Space must reach the tour, not activate the button that regained focus.
  await page.evaluate(() => document.activeElement?.blur());
  const movingSamples = [];
  for (let i = 0; i < 11; i++) {
    await page.waitForTimeout(500);
    const m = await page.evaluate(() => window.__landscapeMetrics);
    movingSamples.push(m);
    if (i === 5 && STILLS_DIR) {
      await page.screenshot({ path: join(STILLS_DIR, 'landscape-motion.png') });
    }
  }
  const endMove = movingSamples[movingSamples.length - 1];
  const maxHeroesInMotion = Math.max(...movingSamples.map((s) => s.stats?.hero ?? 0));
  const movingRafP50 = percentile(endMove.recentRafMs ?? [], 0.5);
  const movingRafP95 = percentile(endMove.recentRafMs ?? [], 0.95);
  const movingRafMax = Math.max(0, ...(endMove.recentRafMs ?? [0]));
  const moveUploads = endMove.heroUploads - init.metrics.heroUploads;

  // Phase 2: Stop camera (`Space`) and observe 1.5 s post-stop behavior.
  await page.keyboard.press('Space');
  await page.waitForTimeout(100);
  const stopStart = await page.evaluate(() => window.__landscapeMetrics);
  const stop0Buf = await page.screenshot(
    STILLS_DIR ? { path: join(STILLS_DIR, 'landscape-stop-0ms.png') } : undefined,
  );
  await page.waitForTimeout(1500);
  const stopEnd = await page.evaluate(() => window.__landscapeMetrics);
  const stop1500Buf = await page.screenshot(
    STILLS_DIR ? { path: join(STILLS_DIR, 'landscape-stop-1500ms.png') } : undefined,
  );

  const postStopHeroDelta = Math.abs((stopEnd.stats?.hero ?? 0) - (stopStart.stats?.hero ?? 0));
  const postStopUploads = (stopEnd.heroUploads ?? 0) - (stopStart.heroUploads ?? 0);
  const nonBlank = stop0Buf.length > 20_000 && stop1500Buf.length > 20_000;

  const summary = {
    settledMb: endMove.gpuMb,
    errors: errors.length,
    nonBlank,
    tourTimeS: Number((endMove.tourTime ?? 0).toFixed(2)),
    maxHeroesInMotion,
    moveUploads,
    movingRafP50Ms: Number(movingRafP50.toFixed(2)),
    movingRafP95Ms: Number(movingRafP95.toFixed(2)),
    movingRafMaxMs: Number(movingRafMax.toFixed(2)),
    skippedFrames: endMove.skippedFrames ?? 0,
    totalFrames: endMove.totalFrames ?? 0,
    stopTourPlaying: stopEnd.tourPlaying,
    postStopHeroDelta,
    postStopUploads,
  };
  console.log('landscape headless QA:', JSON.stringify(summary));

  const failures = [];
  if (!probe.growingHeroes || !probe.growingUploads) {
    failures.push('no refined Hero drawn while the valley was growing');
  }
  if (!probe.partial || !(firstTreeMs > 0 && firstTreeMs < 5000)) {
    failures.push('did not see individual saplings arrive within five seconds');
  }
  if (init.metrics.growthStepsPresented !== growthStepsApplied || treesMature !== 256 || !compactions || probe.steps.length < 20 ||
      probe.steps.some((n, i) => i && n <= probe.steps[i - 1])) {
    failures.push('annual updates did not advance monotonically to maturity');
  }
  if (!growthP95 || growthP95 > 55) failures.push(`growth p95 stalled at ${growthP95} ms`);
  if (errors.length > 0) failures.push(`console/page errors: ${errors.join('; ')}`);
  if (!nonBlank) failures.push('canvas screenshot appears blank');
  if (maxHeroesInMotion < 1 || moveUploads < 1) {
    failures.push(`no streaming hero promotions during motion (maxHeroes=${maxHeroesInMotion}, uploads=${moveUploads})`);
  }
  if (movingRafP95 > 55) {
    failures.push(`main-thread rAF p95 stalled at ${movingRafP95.toFixed(1)} ms (> 55 ms)`);
  }
  if (stopEnd.tourPlaying) {
    failures.push('Space did not pause tour camera for post-stop check');
  }

  failures.push(...await inFlower());

  if (failures.length > 0) {
    for (const f of failures) console.error('FAIL:', f);
    process.exitCode = 1;
  } else {
    console.log('PASS: landscape.html live headless streaming QA');
  }
} finally {
  await browser.close();
}
