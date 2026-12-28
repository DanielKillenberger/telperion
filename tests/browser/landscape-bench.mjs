import { mkdir, writeFile } from 'node:fs/promises';
import { dirname } from 'node:path';
import { chromium } from 'playwright';

const BASE_URL = process.env.BROWSER_URL;
if (!BASE_URL) {
  console.error('BROWSER_URL is required (run via `npm run bench:landscape`).');
  process.exit(1);
}

const DENSITY = Number(process.env.BENCH_DENSITY || 1024);
const WIDTH = Number(process.env.BENCH_WIDTH || 1280);
const HEIGHT = Number(process.env.BENCH_HEIGHT || 720);
const OUT_PATH = process.env.BENCH_OUT || '';

const HARDWARE_FLAGS = [
  '--headless=new',
  '--no-sandbox',
  '--enable-unsafe-webgpu',
  '--enable-features=Vulkan',
  '--use-angle=vulkan',
  '--disable-vulkan-surface',
  '--ignore-gpu-blocklist',
  '--disable-background-timer-throttling',
  '--disable-renderer-backgrounding',
];

function pct(sorted, p) {
  if (!sorted.length) return 0;
  const idx = Math.min(sorted.length - 1, Math.floor((sorted.length - 1) * p));
  return +sorted[idx].toFixed(2);
}

function statsOf(values) {
  if (!values.length) return { count: 0, mean: 0, p50: 0, p90: 0, p95: 0, p99: 0, max: 0 };
  const sorted = [...values].sort((a, b) => a - b);
  const sum = sorted.reduce((a, b) => a + b, 0);
  return {
    count: sorted.length,
    mean: +(sum / sorted.length).toFixed(2),
    p50: pct(sorted, 0.5),
    p90: pct(sorted, 0.9),
    p95: pct(sorted, 0.95),
    p99: pct(sorted, 0.99),
    max: +sorted[sorted.length - 1].toFixed(2),
  };
}

const browser = await chromium.launch({ headless: true, args: HARDWARE_FLAGS });
const errors = [];

try {
  const page = await browser.newPage({ viewport: { width: WIDTH, height: HEIGHT } });
  page.on('pageerror', (err) => errors.push(`pageerror: ${err.message}`));
  page.on('console', (msg) => {
    if (msg.type() === 'error') errors.push(`console.error: ${msg.text()}`);
  });

  const url = `${BASE_URL}/landscape.html?density=${DENSITY}&bench=1`;
  await page.goto(url, { waitUntil: 'domcontentloaded', timeout: 60_000 });

  const probe = await page.evaluate(async () => {
    const gpu = navigator.gpu;
    if (!gpu) return { ok: false, reason: 'navigator.gpu missing' };
    try {
      const adapter = await gpu.requestAdapter({ powerPreference: 'high-performance' });
      return adapter ? { ok: true } : { ok: false, reason: 'requestAdapter returned null' };
    } catch (e) {
      return { ok: false, reason: String(e) };
    }
  });
  if (!probe.ok) {
    console.error(`INCONCLUSIVE: headless WebGPU adapter unavailable (${probe.reason}).`);
    process.exitCode = 2;
    await browser.close();
    process.exit(2);
  }

  // Wait for valley population to finish (up to 180 s for 1,024 trees).
  const loadStart = Date.now();
  await page.waitForFunction(
    () => {
      const m = window.__landscapeMetrics;
      const err = document.querySelector('.ls-error-body, .restart, [data-no-webgpu]');
      return Boolean(err || (m && m.ready && !m.loading && m.totalFrames >= 10));
    },
    null,
    { timeout: 180_000 },
  );
  const fatal = await page.evaluate(() => document.querySelector('.ls-error-body, .restart, [data-no-webgpu]')?.textContent);
  if (fatal) {
    console.error(`FAIL: landscape error during load: ${fatal.trim()}`);
    process.exitCode = 1;
    await browser.close();
    process.exit(1);
  }
  const loadWallS = +((Date.now() - loadStart) / 1000).toFixed(2);
  console.log(`Loaded ${DENSITY} trees in ${loadWallS} s; recording full 26 s fly-through...`);

  // Reset to t = 0 (Valley View) and clear bench buffer for a clean [0 .. 26.0s] pass.
  await page.getByRole('button', { name: 'More', exact: true }).click();
  await page.getByRole('button', { name: /Valley View/ }).click();
  await page.keyboard.press('Escape');
  await page.locator('#valley-options').waitFor({ state: 'hidden' });
  await page.waitForTimeout(100);
  await page.evaluate(() => {
    const b = window.__landscapeBench;
    if (b && Array.isArray(b.frames)) b.frames.length = 0;
  });

  // Wait until tour completes one full 26.0 s pass (max 45 s wall time).
  await page.waitForFunction(
    () => {
      const b = window.__landscapeBench;
      if (!b || !Array.isArray(b.frames) || b.frames.length < 300) return false;
      let maxT = 0;
      let wrapped = false;
      for (let i = 0; i < b.frames.length; i++) {
        const t = b.frames[i].t;
        if (t > maxT) maxT = t;
        if (maxT > 24.5 && t < 2.0) {
          wrapped = true;
          break;
        }
      }
      return wrapped || maxT >= 25.85;
    },
    null,
    { timeout: 60_000, polling: 250 },
  );

  const raw = await page.evaluate(() => window.__landscapeBench);
  // Trim any trailing frames after wrap-around so the cycle covers strictly [start .. 26.0s].
  const frames = [];
  let seenHigh = false;
  for (const f of raw.frames) {
    if (f.t > 24.0) seenHigh = true;
    if (seenHigh && f.t < 2.0) break;
    frames.push(f);
  }

  const presentedFrames = frames.filter((f) => !f.skipped && f.presentedDtMs > 0);
  const rafDts = frames.map((f) => f.rafDtMs);
  const presentedDts = presentedFrames.map((f) => f.presentedDtMs);
  const normalDraw = frames
    .filter((f) => !f.uploaded && f.drawCpuMs <= 6.0 && !f.skipped)
    .map((f) => f.drawCpuMs);
  const heroBuildDraw = frames
    .filter((f) => (f.hadPending && f.drawCpuMs > 6.0) || f.uploaded)
    .map((f) => f.drawCpuMs);
  const decodeDts = frames.filter((f) => f.uploaded).map((f) => f.decodeMs);

  const attribution = {
    hero_decode_build: 0,
    gpu_backpressure: 0,
    js_wind_or_wanted: 0,
    draw_cpu_non_hero: 0,
    browser_gc_or_compositor: 0,
  };
  const stutterFrames = [];
  for (let i = 0; i < frames.length; i++) {
    const f = frames[i];
    const prev = i > 0 ? frames[i - 1] : null;
    const prev2 = i > 1 ? frames[i - 2] : null;
    const isStutter = (!f.skipped && f.presentedDtMs > 22.0) || f.skipped;
    if (!isStutter) continue;
    const isHeroCpuSpike = (x) => Boolean(x && (x.uploaded || (x.hadPending && x.drawCpuMs > 6.0)));
    let cause = 'browser_gc_or_compositor';
    if (isHeroCpuSpike(f) || isHeroCpuSpike(prev) || isHeroCpuSpike(prev2)) {
      cause = 'hero_decode_build';
    } else if (f.skipped) {
      cause = 'gpu_backpressure';
    } else if (f.windMs + f.wantedMs > 4.0) {
      cause = 'js_wind_or_wanted';
    } else if (f.drawCpuMs > 8.0) {
      cause = 'draw_cpu_non_hero';
    }
    attribution[cause] += 1;
    if (!f.skipped && f.presentedDtMs > 22.0) {
      stutterFrames.push({ idx: i, cause, ...f });
    }
  }

  const chapters = [
    { name: 'Valley View (0-8s)', lo: 0, hi: 8 },
    { name: 'Ridge Descent (8-16s)', lo: 8, hi: 16 },
    { name: 'Creekside (16-24s)', lo: 16, hi: 24 },
    { name: 'Crane Finale (24-26s)', lo: 24, hi: 27 },
  ].map((ch) => {
    const sub = frames.filter((f) => f.t >= ch.lo && f.t < ch.hi);
    const pres = sub.filter((f) => !f.skipped && f.presentedDtMs > 0);
    const pd = statsOf(pres.map((f) => f.presentedDtMs));
    const avg = (fn) => (sub.length ? +(sub.reduce((a, f) => a + fn(f), 0) / sub.length).toFixed(1) : 0);
    return {
      chapter: ch.name,
      frames: sub.length,
      skipped: sub.filter((f) => f.skipped).length,
      uploads: sub.filter((f) => f.uploaded).length,
      presentedFps: pd.mean > 0 ? +(1000 / pd.mean).toFixed(1) : 0,
      presentedP50: pd.p50,
      presentedP95: pd.p95,
      presentedP99: pd.p99,
      presentedMax: pd.max,
      stuttersOver25Ms: pres.filter((f) => f.presentedDtMs > 25.0).length,
      meanHeroes: avg((f) => f.heroTrees),
      meanDraws: avg((f) => f.draws),
      meanTrisK: +(avg((f) => f.triangles) / 1000).toFixed(0),
      meanFoliageK: +(avg((f) => f.foliageInstances) / 1000).toFixed(0),
      peakVramMb: +Math.max(0, ...sub.map((f) => f.gpuMb)).toFixed(1),
    };
  });

  const summary = {
    density: raw.density,
    canvas: `${raw.width}x${raw.height}`,
    loadWallS,
    errors: errors.length,
    totalTicks: frames.length,
    presentedCount: presentedFrames.length,
    skippedCount: frames.filter((f) => f.skipped).length,
    skipPct: +((frames.filter((f) => f.skipped).length * 100) / Math.max(1, frames.length)).toFixed(2),
    effectiveFps:
      presentedDts.length > 0
        ? +(1000 / (presentedDts.reduce((a, b) => a + b, 0) / presentedDts.length)).toFixed(1)
        : 0,
    totalUploads: frames.filter((f) => f.uploaded).length,
    peakVramMb: +Math.max(0, ...frames.map((f) => f.gpuMb)).toFixed(1),
    hitches: {
      over20ms: presentedDts.filter((x) => x > 20.0).length,
      over25ms: presentedDts.filter((x) => x > 25.0).length,
      over33_4ms: presentedDts.filter((x) => x > 33.4).length,
      over50ms: presentedDts.filter((x) => x > 50.0).length,
    },
    cadence: {
      rafDtMs: statsOf(rafDts),
      presentedDtMs: statsOf(presentedDts),
    },
    cpuPhasesMs: {
      jsTotal: statsOf(frames.map((f) => f.jsTotalMs)),
      wind: statsOf(frames.map((f) => f.windMs)),
      wanted: statsOf(frames.map((f) => f.wantedMs)),
      hud: statsOf(frames.filter((f) => f.hudMs > 0).map((f) => f.hudMs)),
      decodeOnUpload: statsOf(decodeDts),
      drawCpuNormal: statsOf(normalDraw),
      drawCpuWithHeroBuild: statsOf(heroBuildDraw),
    },
    stutterAttribution: attribution,
    chapters,
    worstStutters: stutterFrames
      .sort((a, b) => b.presentedDtMs - a.presentedDtMs)
      .slice(0, 15)
      .map((f) => ({
        t: +f.t.toFixed(2),
        cause: f.cause,
        presentedDtMs: +f.presentedDtMs.toFixed(1),
        rafDtMs: +f.rafDtMs.toFixed(1),
        jsTotalMs: +f.jsTotalMs.toFixed(1),
        decodeMs: +f.decodeMs.toFixed(1),
        drawCpuMs: +f.drawCpuMs.toFixed(1),
        windMs: +f.windMs.toFixed(1),
        wantedMs: +f.wantedMs.toFixed(1),
        hudMs: +f.hudMs.toFixed(1),
        uploaded: f.uploaded,
        hadPending: f.hadPending,
        H: f.heroTrees,
        M: f.midTrees,
        draws: f.draws,
      })),
  };

  if (OUT_PATH) {
    await mkdir(dirname(OUT_PATH), { recursive: true });
    await writeFile(OUT_PATH, JSON.stringify({ summary, frames }, null, 2));
  }
  console.log(JSON.stringify(summary, null, 2));
  if (errors.length > 0) {
    console.error('Console/page errors:', errors);
    process.exitCode = 1;
  }
} finally {
  await browser.close();
}
