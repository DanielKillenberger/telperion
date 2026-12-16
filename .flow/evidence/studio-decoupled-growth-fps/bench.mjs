import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { createServer } from 'vite';
import { chromium } from 'playwright';

const PHASE = process.env.BENCH_PHASE || 'before';
const OUT_DIR = process.env.BENCH_OUT_DIR || `.flow/evidence/studio-decoupled-growth-fps/raw/${PHASE}`;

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
  return Number(sorted[idx].toFixed(2));
}

function summarize(deltas, wallMs, extra = {}) {
  const gt20 = deltas.filter((d) => d > 20).length;
  const gt33 = deltas.filter((d) => d > 33).length;
  const gt50 = deltas.filter((d) => d > 50).length;
  const maxFrameMs = deltas.length ? Number(Math.max(...deltas).toFixed(2)) : 0;
  const fps = wallMs > 0 ? Number(((deltas.length * 1000) / wallMs).toFixed(1)) : 0;
  return {
    frames: deltas.length,
    wallMs: Math.round(wallMs),
    fps,
    p50: percentile(deltas, 0.5),
    p95: percentile(deltas, 0.95),
    p99: percentile(deltas, 0.99),
    maxFrameMs,
    gt20,
    gt33,
    gt50,
    ...extra,
  };
}

async function waitForInitialTree(page) {
  const stats = page.locator('.gd-note').filter({ hasText: /foliage/ });
  const alert = page.getByRole('alert');
  await Promise.race([
    stats.waitFor({ timeout: 120_000 }),
    alert.waitFor({ timeout: 120_000 }),
  ]);
  if (await alert.count()) {
    const text = (await alert.first().textContent())?.trim() ?? 'unknown alert';
    throw new Error(`Studio alert during load: ${text}`);
  }
  await page.waitForTimeout(400);
}

async function startRafMonitor(page) {
  await page.evaluate(() => {
    window.__rafMonitor = {
      active: true,
      deltas: [],
      last: 0,
      startedAt: performance.now(),
      endedAt: 0,
      progressSeen: [],
      observer: null,
    };
    const recordProgress = () => {
      const m = window.__rafMonitor;
      if (!m || !m.active) return;
      const el = document.querySelector('.dock .progress[role="status"]');
      const txt = el?.textContent?.trim();
      if (txt && m.progressSeen.at(-1) !== txt) m.progressSeen.push(txt);
    };
    const obs = new MutationObserver(recordProgress);
    obs.observe(document.body, { subtree: true, childList: true, characterData: true });
    window.__rafMonitor.observer = obs;
    const tick = (now) => {
      const m = window.__rafMonitor;
      if (!m || !m.active) return;
      if (m.last > 0) m.deltas.push(now - m.last);
      m.last = now;
      recordProgress();
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  });
}

async function stopRafMonitor(page) {
  return await page.evaluate(() => {
    const m = window.__rafMonitor;
    if (!m) return { deltas: [], wallMs: 0, progressSeen: [] };
    m.active = false;
    m.endedAt = performance.now();
    m.observer?.disconnect();
    return {
      deltas: m.deltas,
      wallMs: m.endedAt - m.startedAt,
      progressSeen: m.progressSeen,
    };
  });
}

async function gentleOrbitLoop(page, shouldStop) {
  const box = await page.locator('canvas.gd-canvas').boundingBox();
  if (!box) return;
  const cx = box.x + box.width * 0.65;
  const cy = box.y + box.height * 0.45;
  await page.mouse.move(cx, cy);
  await page.mouse.down();
  let step = 0;
  try {
    while (!shouldStop()) {
      step += 1;
      const dx = Math.sin(step * 0.12) * 90;
      await page.mouse.move(cx + dx, cy);
      await page.waitForTimeout(32);
    }
  } finally {
    await page.mouse.up().catch(() => {});
  }
}

async function runGrowOrYear(page, baseUrl, label, path, buttonName, shotName) {
  await page.goto(`${baseUrl}${path}`, { waitUntil: 'domcontentloaded', timeout: 60_000 });
  await waitForInitialTree(page);

  const btn = page.getByRole('button', { name: buttonName });
  await btn.waitFor({ state: 'visible', timeout: 30_000 });

  await startRafMonitor(page);
  // Click BEFORE starting pointer drag on the canvas so the click is never swallowed!
  await btn.click();

  const progress = page.locator('.dock .progress[role="status"]');
  await progress.waitFor({ state: 'visible', timeout: 15_000 });

  let done = false;
  const orbit = gentleOrbitLoop(page, () => done);

  // Wait for playback to finish (status indicator disappears).
  await progress.waitFor({ state: 'detached', timeout: 240_000 });
  done = true;
  await orbit;
  const { deltas, wallMs, progressSeen } = await stopRafMonitor(page);

  // Settle a few frames and take a screenshot for visual parity verification.
  await page.waitForTimeout(350);
  if (shotName) {
    await page.screenshot({ path: join(OUT_DIR, shotName) });
  }
  const note = (await page.locator('.gd-note').first().textContent())?.trim() ?? '';
  return summarize(deltas, wallMs, {
    label,
    stepsSeen: progressSeen.length,
    firstStep: progressSeen[0] ?? null,
    lastStep: progressSeen.at(-1) ?? null,
    note,
  });
}

async function runAgeScrub(page, baseUrl) {
  await page.goto(`${baseUrl}/tree/oregon-white-oak?wind=0.35`, {
    waitUntil: 'domcontentloaded',
    timeout: 60_000,
  });
  await waitForInitialTree(page);

  const slider = page.locator('#gd-age');
  await slider.waitFor({ state: 'visible' });
  const box = await slider.boundingBox();
  if (!box) throw new Error('Age slider not visible');

  await startRafMonitor(page);
  const xs = [0.15, 0.28, 0.42, 0.56, 0.72, 0.85, 0.65, 0.45, 0.3, 0.5];
  await page.mouse.move(box.x + box.width * xs[0], box.y + box.height / 2);
  await page.mouse.down();
  for (const frac of xs) {
    await page.mouse.move(box.x + box.width * frac, box.y + box.height / 2, { steps: 3 });
    await page.waitForTimeout(160);
  }
  await page.mouse.up();
  await page.waitForFunction(
    () => /foliage/.test(document.querySelector('.gd-note')?.textContent ?? ''),
    null,
    { timeout: 60_000, polling: 50 },
  );
  await page.waitForTimeout(300);
  const { deltas, wallMs } = await stopRafMonitor(page);
  const note = (await page.locator('.gd-note').first().textContent())?.trim() ?? '';
  return summarize(deltas, wallMs, { label: 'age-scrub-oak', note });
}

async function runSpaceMapDrag(page, baseUrl) {
  await page.goto(`${baseUrl}/blend?wind=0.35`, {
    waitUntil: 'domcontentloaded',
    timeout: 60_000,
  });
  await waitForInitialTree(page);

  await page.getByRole('button', { name: 'Space Map' }).click();
  const svg = page.locator('svg.space-map');
  await svg.waitFor({ state: 'visible', timeout: 30_000 });
  const box = await svg.boundingBox();
  if (!box) throw new Error('SpaceMap SVG not visible');

  await startRafMonitor(page);
  await page.evaluate(() => {
    const noteEl = document.querySelector('.gd-note');
    window.__morphUpdates = 0;
    let lastText = noteEl?.textContent ?? '';
    const obs = new MutationObserver(() => {
      const txt = noteEl?.textContent ?? '';
      if (txt !== lastText && /foliage/.test(txt)) {
        window.__morphUpdates += 1;
        lastText = txt;
      }
    });
    if (noteEl) obs.observe(noteEl, { subtree: true, childList: true, characterData: true });
    window.__morphObserver = obs;
  });
  const pts = [
    [0.25, 0.3],
    [0.45, 0.35],
    [0.7, 0.4],
    [0.75, 0.65],
    [0.5, 0.75],
    [0.3, 0.6],
    [0.55, 0.5],
  ];
  await page.mouse.move(box.x + box.width * pts[0][0], box.y + box.height * pts[0][1]);
  await page.mouse.down();
  for (const [fx, fy] of pts) {
    await page.mouse.move(box.x + box.width * fx, box.y + box.height * fy, { steps: 4 });
    await page.waitForTimeout(220);
  }
  const midDragUpdates = await page.evaluate(() => window.__morphUpdates ?? 0);
  await page.mouse.up();
  await page.waitForFunction(
    () => /foliage/.test(document.querySelector('.gd-note')?.textContent ?? ''),
    null,
    { timeout: 60_000, polling: 50 },
  );
  await page.waitForTimeout(300);
  const totalMorphUpdates = await page.evaluate(() => {
    window.__morphObserver?.disconnect();
    return window.__morphUpdates ?? 0;
  });
  const { deltas, wallMs } = await stopRafMonitor(page);
  await page.screenshot({ path: join(OUT_DIR, 'space-map-blend.png') });
  const note = (await page.locator('.gd-note').first().textContent())?.trim() ?? '';
  return summarize(deltas, wallMs, {
    label: 'space-map-drag',
    midDragUpdates,
    totalMorphUpdates,
    note,
  });
}

await mkdir(OUT_DIR, { recursive: true });

let server;
let browser;
try {
  server = await createServer({
    configFile: 'vite.site.config.ts',
    server: { host: '127.0.0.1', port: 0 },
  });
  await server.listen();
  const baseUrl = `http://127.0.0.1:${server.httpServer.address().port}`;

  browser = await chromium.launch({ headless: true, args: HARDWARE_FLAGS });
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1 });
  const errors = [];
  const http404 = [];
  page.on('pageerror', (e) => errors.push(`pageerror: ${e.message}`));
  page.on('response', (res) => {
    if (res.status() === 404) http404.push(res.url());
  });
  page.on('console', (msg) => {
    if (msg.type() === 'error' && !msg.text().includes('status of 404')) {
      errors.push(`console.error: ${msg.text()}`);
    }
  });

  // Verify real hardware WebGPU adapter first.
  await page.goto(`${baseUrl}/tree/oregon-white-oak?wind=0.35`, { waitUntil: 'domcontentloaded' });
  const gpuInfo = await page.evaluate(async () => {
    if (!navigator.gpu) return null;
    const adapter = await navigator.gpu.requestAdapter();
    if (!adapter) return null;
    return {
      vendor: adapter.info?.vendor ?? 'unknown',
      architecture: adapter.info?.architecture ?? 'unknown',
      device: adapter.info?.device ?? 'unknown',
      description: adapter.info?.description ?? 'unknown',
      isFallbackAdapter: Boolean(adapter.isFallbackAdapter),
    };
  });
  if (!gpuInfo || gpuInfo.isFallbackAdapter) {
    console.error('INCONCLUSIVE: No hardware WebGPU adapter:', gpuInfo);
    process.exitCode = 2;
    process.exit();
  }
  console.log('Hardware WebGPU adapter:', JSON.stringify(gpuInfo));

  const results = [];
  const record = (res) => {
    results.push(res);
    const steps = res.stepsSeen !== undefined ? ` steps=${res.stepsSeen} (${res.firstStep}..${res.lastStep})` : '';
    const morph = res.midDragUpdates !== undefined ? ` midDrag=${res.midDragUpdates} totalMorph=${res.totalMorphUpdates}` : '';
    console.log(`[${PHASE}] ${res.label}: fps=${res.fps} p50=${res.p50}ms p95=${res.p95}ms p99=${res.p99}ms max=${res.maxFrameMs}ms >20ms=${res.gt20} >33ms=${res.gt33} >50ms=${res.gt50} wall=${res.wallMs}ms${steps}${morph} | ${res.note}`);
  };
  record(await runGrowOrYear(
    page, baseUrl, 'grow-in-oak-80y',
    '/tree/oregon-white-oak?age=80&wind=0.35', 'Grow In', 'oak-80y-grown.png',
  ));
  record(await runGrowOrYear(
    page, baseUrl, 'grow-in-spruce',
    '/tree/norway-spruce?wind=0.35', 'Grow In', 'spruce-grown.png',
  ));
  record(await runGrowOrYear(
    page, baseUrl, 'grow-in-beech',
    '/tree/european-beech?wind=0.35', 'Grow In', 'beech-grown.png',
  ));
  record(await runGrowOrYear(
    page, baseUrl, 'grow-in-silver-birch-basitony',
    '/tree/silver-birch?wind=0.35&/traits/form/basitony=0.75', 'Grow In', 'silver-birch-basitony-grown.png',
  ));
  record(await runGrowOrYear(
    page, baseUrl, 'play-year-oak-80y',
    '/tree/oregon-white-oak?age=80&wind=0.35', 'Play Year', 'oak-80y-year.png',
  ));
  record(await runAgeScrub(page, baseUrl));
  record(await runSpaceMapDrag(page, baseUrl));

  const report = {
    phase: PHASE,
    timestamp: new Date().toISOString(),
    gpuInfo,
    errors,
    http404: [...new Set(http404)],
    results,
  };
  await writeFile(join(OUT_DIR, 'metrics.json'), JSON.stringify(report, null, 2) + '\n');
  console.log('404 URLs (non-fatal dev endpoints):', [...new Set(http404)]);
  if (errors.length > 0) {
    console.error('Console/page errors detected:', errors);
    process.exitCode = 1;
  }
} finally {
  await browser?.close();
  await server?.close();
}
