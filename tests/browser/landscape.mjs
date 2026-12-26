import { mkdir } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium } from 'playwright';
import { QuietError, withQuiet } from '../../scripts/quiet.mjs';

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
  if (STILLS_DIR) {
    await mkdir(STILLS_DIR, { recursive: true });
    const growing = await page.waitForFunction(() => {
      const m = window.__landscapeMetrics;
      if (document.querySelector('.landscape-error, [role="alert"] .ls-error-body') || (m?.ready && !m.loading)) return 'done';
      // The HUD refreshes more slowly than the underlying frame counters.
      const badge = document.querySelector('.ls-badge-h')?.textContent ?? '';
      if (m?.ready && m.treesMature < 256 && !m.stats.skipped && m.stats.hero > 0 &&
          /H\s+[1-9]/.test(badge)) return 'hero';
    }, null, { timeout: 180_000, polling: 100 });
    if (await growing.jsonValue() === 'hero') {
      await page.screenshot({ path: join(STILLS_DIR, 'landscape-growing.png') });
    }
  }
  const readyState = await page.waitForFunction(
    () => {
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
  );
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
  // Maturity time varies across machines. Begin at the same foreground chapter
  // inside the quiet window, and measure only frames and uploads inside it.
  const creek = page.getByRole('button', { name: /Creekside/ });
  let movingSamples, startUploads, moveRafs;
  try {
    ({ movingSamples, startUploads, moveRafs } = await withQuiet(15, async () => {
      await creek.click();
      await creek.blur();
      const base = await page.evaluate(() => {
        const m = window.__landscapeMetrics;
        const cap = window.__moveRafCap = { stop: false, rafs: [], last: m?.totalFrames ?? -1 };
        const step = () => {
          if (cap.stop) return;
          const cur = window.__landscapeMetrics;
          if (cur && cur.totalFrames !== cap.last && !cur.stats?.skipped && cur.recentRafMs?.length) {
            cap.rafs.push(cur.recentRafMs.at(-1));
            cap.last = cur.totalFrames;
          }
          requestAnimationFrame(step);
        };
        requestAnimationFrame(step);
        return m?.heroUploads ?? 0;
      });
      const samples = [];
      for (let i = 0; i < 11; i++) {
        await page.waitForTimeout(500);
        const m = await page.evaluate(() => window.__landscapeMetrics);
        samples.push(m);
        if (i === 5 && STILLS_DIR) {
          await page.screenshot({ path: join(STILLS_DIR, 'landscape-motion.png') });
        }
      }
      const rafs = await page.evaluate(() => {
        if (window.__moveRafCap) window.__moveRafCap.stop = true;
        return window.__moveRafCap?.rafs ?? [];
      });
      return { movingSamples: samples, startUploads: base, moveRafs: rafs };
    }));
  } catch (err) {
    if (err instanceof QuietError) {
      console.error(`FAIL: moving tour timing invalidated (${err.message})`);
      process.exitCode = 1;
      await browser.close();
      process.exit(1);
    }
    throw err;
  }
  const endMove = movingSamples[movingSamples.length - 1];
  const maxHeroesInMotion = Math.max(...movingSamples.map((s) => s.stats?.hero ?? 0));
  const movingRafP50 = percentile(moveRafs, 0.5);
  const movingRafP95 = percentile(moveRafs, 0.95);
  const movingRafMax = Math.max(0, ...(moveRafs.length ? moveRafs : [0]));
  const moveUploads = endMove.heroUploads - startUploads;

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
  if (!moveRafs.length || movingRafP95 > 55) {
    failures.push(!moveRafs.length ? 'no frames recorded during moving tour' : `main-thread rAF p95 stalled at ${movingRafP95.toFixed(1)} ms (> 55 ms)`);
  }
  if (stopEnd.tourPlaying) {
    failures.push('Space did not pause tour camera for post-stop check');
  }

  if (failures.length > 0) {
    for (const f of failures) console.error('FAIL:', f);
    process.exitCode = 1;
  } else {
    console.log('PASS: landscape.html live headless streaming QA');
  }
} finally {
  await browser.close();
}
