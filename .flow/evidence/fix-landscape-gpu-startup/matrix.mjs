// What inside a browser can make the driver refuse a device? Each case is
// bracketed by a native control (`vulkaninfo --summary`, one device, one
// process), so a refusal is read against the driver's state at that moment.
import { spawnSync } from 'node:child_process';
import { chromium } from 'playwright';

const BASE = process.argv[2] ?? 'http://127.0.0.1:5173';
const ROUNDS = Number(process.argv[3] ?? 8);
const ONLY = process.argv[4];
const FLAGS = [
  '--headless=new', '--no-sandbox', '--enable-unsafe-webgpu', '--enable-features=Vulkan',
  '--use-angle=vulkan', '--disable-vulkan-surface', '--ignore-gpu-blocklist',
];
const control = () => (spawnSync('vulkaninfo', ['--summary']).status === 0 ? 'ok' : 'REFUSED');
const launch = () => chromium.launch({ headless: true, args: FLAGS });

const probe = () => {
  const log = (window.__gpuLog = []);
  let open = 0;
  const requestDevice = GPUAdapter.prototype.requestDevice;
  GPUAdapter.prototype.requestDevice = function (...args) {
    const entry = { at: Math.round(performance.now()), openBefore: open };
    log.push(entry);
    open += 1;
    return requestDevice.apply(this, args).then(
      (device) => { open -= 1; entry.ok = true; return device; },
      (error) => { open -= 1; entry.error = String(error).split('\n')[0]; throw error; },
    );
  };
};

/** Loads `path` and waits for the card or a settled device request. */
async function load(page, path) {
  await page.goto(`${BASE}/${path}`, { waitUntil: 'domcontentloaded', timeout: 30_000 });
  const state = await page.waitForFunction(() => {
    const alert = document.querySelector('[role="alert"]');
    if (alert) return `card: ${alert.querySelector('h1')?.textContent}`;
    const log = window.__gpuLog ?? [];
    if (!log.length || !log.every((e) => e.ok || e.error)) return false;
    window.__settled ??= performance.now();
    return performance.now() - window.__settled > 1500 ? 'started' : false;
  }, null, { timeout: 60_000, polling: 100 }).then((h) => h.jsonValue(), () => 'timeout');
  const log = await page.evaluate(() => window.__gpuLog ?? []);
  return {
    state,
    requests: log.length,
    overlapping: log.filter((e) => e.openBefore > 0).length,
    refused: log.filter((e) => e.error).length,
  };
}

function report(name, before, rows) {
  const sum = (key) => rows.reduce((n, row) => n + row[key], 0);
  console.log(JSON.stringify({
    case: name, controlBefore: before, controlAfter: control(), loads: rows.length,
    started: rows.filter((r) => r.state === 'started').length,
    card: rows.filter((r) => r.state.startsWith('card')).length,
    timeout: rows.filter((r) => r.state === 'timeout').length,
    requests: sum('requests'), overlapping: sum('overlapping'), refused: sum('refused'),
    cards: [...new Set(rows.map((r) => r.state).filter((state) => state.startsWith('card')))],
  }));
}

const cases = {
  // One browser, one page per load, in a fresh context each time.
  async fresh(path) {
    const before = control();
    const browser = await launch();
    const rows = [];
    for (let i = 0; i < ROUNDS; i++) {
      const context = await browser.newContext({ viewport: { width: 1280, height: 720 } });
      const page = await context.newPage();
      await page.addInitScript(probe);
      rows.push(await load(page, path));
      await context.close();
    }
    await browser.close();
    report(`fresh ${path}`, before, rows);
  },
  // One page reloaded while its previous device is still being let go.
  async reload(path) {
    const before = control();
    const browser = await launch();
    const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
    await page.addInitScript(probe);
    const rows = [];
    for (let i = 0; i < ROUNDS; i++) rows.push(await load(page, path));
    await browser.close();
    report(`reload ${path}`, before, rows);
  },
  // Eight devices asked for at once by one page.
  async burst() {
    const before = control();
    const browser = await launch();
    const page = await browser.newPage();
    await page.goto(`${BASE}/landscape.css`).catch(() => {});
    await page.goto(`${BASE}/favicon.ico`).catch(() => {});
    const rows = [];
    for (let i = 0; i < ROUNDS; i++) {
      const settled = await page.evaluate(async () => {
        const one = async () => {
          const adapter = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' });
          const device = await adapter.requestDevice();
          return device;
        };
        const all = await Promise.allSettled(Array.from({ length: 8 }, one));
        for (const result of all) if (result.status === 'fulfilled') result.value.destroy();
        return all.map((r) => (r.status === 'fulfilled' ? 'ok' : String(r.reason).split('\n')[0]));
      });
      const refused = settled.filter((s) => s !== 'ok').length;
      rows.push({ state: refused ? 'card' : 'started', requests: 8, overlapping: 7, refused });
    }
    await browser.close();
    report('burst: 8 devices at once in one page', before, rows);
  },
  // Two browsers, so two GPU processes, each loading the page at the same instant.
  async pair(path) {
    const before = control();
    const browsers = await Promise.all([launch(), launch()]);
    const pages = await Promise.all(browsers.map(async (browser) => {
      const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
      await page.addInitScript(probe);
      return page;
    }));
    const rows = [];
    for (let i = 0; i < ROUNDS; i++) rows.push(...await Promise.all(pages.map((page) => load(page, path))));
    await Promise.all(browsers.map((browser) => browser.close()));
    report(`pair: two browsers at once, ${path}`, before, rows);
  },
};

const plan = [
  ['fresh', 'landscape.html'], ['reload', 'landscape.html'],
  ['fresh', 'index.html'], ['reload', 'index.html'],
  ['fresh', 'grove.html'], ['reload', 'grove.html'],
  ['burst'], ['pair', 'landscape.html'], ['pair', 'index.html'],
];
for (const [name, path] of plan) {
  if (ONLY && ONLY !== name) continue;
  await cases[name](path);
}
