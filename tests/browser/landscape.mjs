import { mkdir } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium } from 'playwright';

const BASE_URL = process.env.BROWSER_URL;
if (!BASE_URL) {
  console.error('BROWSER_URL is required (run via `npm run test:landscape`).');
  process.exit(1);
}

const STILLS_DIR = process.env.LANDSCAPE_STILLS_DIR || '';
const HARDWARE_FLAGS = [
  '--headless=new',
  '--no-sandbox',
  '--enable-unsafe-webgpu',
  '--enable-features=Vulkan',
  '--use-angle=vulkan',
  '--disable-vulkan-surface',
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

const browser = await chromium.launch({ headless: true, args: HARDWARE_FLAGS });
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

  // Wait up to 60 s for the 256-tree valley to finish initial coarse load or report WebGPU error.
  const readyState = await page.waitForFunction(
    () => {
      const errEl = document.querySelector('.landscape-error, [role="alert"]');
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
    { timeout: 60_000, polling: 200 },
  );
  const init = await readyState.jsonValue();
  if (init.kind === 'error') {
    const adapterUnavailable = /WebGPU|adapter|software|GPU/i.test(init.text);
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

  const waves = await page.evaluate(() => performance.getEntriesByType('mark')
    .filter((entry) => entry.name.startsWith('valley-year-'))
    .map((entry) => ({ year: Number(entry.name.slice('valley-year-'.length)), ms: Math.round(entry.startTime) })));

  if (STILLS_DIR) await mkdir(STILLS_DIR, { recursive: true });

  // Phase 1: Moving tour (5.5 s) — verify active streaming in motion & smooth rAF pacing.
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
  const moveUploads = endMove.heroUploads ?? 0;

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
    waves,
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
  if (waves.length !== 6 || waves[0].year !== 8 ||
      waves.some((w, i) => i && (w.year <= waves[i - 1].year || w.ms <= waves[i - 1].ms))) {
    failures.push('expected six successive growth waves from year 8 to maturity');
  }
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

  if (failures.length > 0) {
    for (const f of failures) console.error('FAIL:', f);
    process.exitCode = 1;
  } else {
    console.log('PASS: landscape.html live headless streaming QA');
  }
} finally {
  await browser.close();
}
