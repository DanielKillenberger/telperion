/* Where the browser's memory goes on the landscape page once its trees stand:
 * by process, by Wasm module and in the page's own JavaScript heap. A
 * measurement, run by hand: 1,024 trees take 4 GB while they grow.
 * `GROW=1` opens the page as a visitor does, growing every year, and weighs it
 * two seconds after the last tree stands. `EVERY=300` weighs it that many
 * milliseconds apart for its highest moment, and `TOUR=60` lets the tour fly
 * on for so many seconds and reports the highest then. On a Mac a process weighs what
 * `footprint` says; its card has no memory of its own, so the graphics process
 * holds that too and is listed but left out of the total. The card's buffers and
 * textures are added up by label, at rest and at their highest moment, and
 * `LINE=5000` lists that sum every so many milliseconds. `MIX=scots-pine,...`
 * grows a mix of up to four species, one per stand, in place of the valley's own.
 * `BROWSER_URL=<npm run dev> node tests/browser/landscape-memory.mjs`. */
import { readdir, readFile, writeFile } from 'node:fs/promises';
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { chromium } from 'playwright';

const { BROWSER_URL, OUT, DENSITY = '1024', SIZE = '1920x1080', GROW, EVERY = '1000', TOUR = '0', MIX, LINE } = process.env;
if (MIX?.split(',').length > 4) throw new Error(`MIX names ${MIX.split(',').length} species; the page has four stands, one species each`);
const mac = process.platform === 'darwin', run = promisify(execFile);
const [width, height] = SIZE.split('x').map(Number);
const MIB = 1024 * 1024, mib = bytes => Math.round(bytes / MIB);
const server = await chromium.launchServer({ headless: true, args: [
  '--headless=new', '--no-sandbox', '--enable-unsafe-webgpu', ...mac ? ['--use-angle=metal', '--enable-gpu']
    : ['--enable-features=Vulkan', '--use-angle=vulkan', '--disable-vulkan-surface'], '--ignore-gpu-blocklist', '--disable-background-timer-throttling',
  '--disable-renderer-backgrounding',
] });
const root = server.process().pid;

/** What each of the browser's processes holds, shared pages by share, in MiB. */
async function processes() {
  if (mac) return footprints();
  const parent = new Map();
  for (const pid of (await readdir('/proc')).filter(name => /^\d+$/.test(name))) {
    const stat = await readFile(`/proc/${pid}/stat`, 'utf8').catch(() => '');
    if (stat) parent.set(+pid, +stat.slice(stat.lastIndexOf(')') + 2).split(' ')[1]);
  }
  const ours = pid => pid === root || (parent.has(pid) && ours(parent.get(pid)));
  const held = {};
  for (const pid of [...parent.keys()].filter(ours)) {
    const command = await readFile(`/proc/${pid}/cmdline`, 'utf8').catch(() => '');
    const rollup = await readFile(`/proc/${pid}/smaps_rollup`, 'utf8').catch(() => '');
    const kind = /--type=([\w-]+)/.exec(command)?.[1] ?? 'browser';
    held[kind] = (held[kind] ?? 0) + (+/^Pss:\s+(\d+)/m.exec(rollup)?.[1] || 0) / 1024;
  }
  return Object.fromEntries(Object.entries(held).map(([kind, size]) => [kind, Math.round(size)]));
}
/** The same on a Mac: the footprint of each process. */
async function footprints() {
  const { stdout } = await run('ps', ['-axo', 'pid=,ppid=,command=']);
  const all = new Map(stdout.split('\n').map(line => /^\s*(\d+)\s+(\d+)\s+(.*)/.exec(line)).filter(Boolean)
    .map(([, pid, parent, command]) => [+pid, { parent: +parent, command }]));
  const ours = pid => pid === root || (all.has(pid) && ours(all.get(pid).parent));
  const held = {};
  await Promise.all([...all.keys()].filter(ours).map(async pid => {
    const report = await run('footprint', ['-f', 'bytes', `${pid}`]).then(r => r.stdout, () => '');
    const size = /Footprint: (\d+) B/.exec(report)?.[1];
    if (!size && await run('kill', ['-0', `${pid}`]).then(() => true, () => false)) throw Error(`footprint does not weigh process ${pid}`);
    const kind = /--type=([\w-]+)/.exec(all.get(pid).command)?.[1] ?? 'browser';
    held[kind] = (held[kind] ?? 0) + +(size ?? 0) / MIB;
  }));
  return Object.fromEntries(Object.entries(held).map(([kind, size]) => [kind, Math.round(size)]));
}
const sum = held => Object.entries(held).reduce((all, [kind, size]) => mac && kind === 'gpu-process' ? all : all + size, 0);

/** In a page or a worker: how large its renderer module's memory is. */
const wasm = async () => {
  const module = await import('/packages/render/render/telperion_render.js');
  const { memory } = await module.default();
  return { bytes: memory.buffer.byteLength, probe: module.heapProbe ? [...module.heapProbe()] : undefined };
};

/** In the page, before its scripts: adds up what the card is asked for, by label. */
const watchCard = line => {
  const device = globalThis.GPUDevice?.prototype, by = new Map(), lost = new FinalizationRegistry(end => end());
  const texel = format => /rgba32/.test(format) ? 16 : /rgba16|rg32/.test(format) ? 8 : /^(r8|stencil8)|bc[2-7]|astc-4x4/.test(format) ? 1
    : /^(r16|rg8|depth16)/.test(format) ? 2 : 4;
  const sizes = {
    createBuffer: ({ size }) => size,
    createTexture: ({ size, format, mipLevelCount = 1, sampleCount = 1, dimension }) => {
      const [w, h = 1, layers = 1] = Array.isArray(size) ? size : [size.width, size.height, size.depthOrArrayLayers];
      const level = m => Math.max(1, w >> m) * Math.max(1, h >> m) * (dimension === '3d' ? Math.max(1, layers >> m) : layers);
      return Array.from({ length: mipLevelCount }, (_, m) => level(m)).reduce((a, b) => a + b) * texel(format) * sampleCount;
    },
  };
  let held = 0;
  const count = (label, bytes) => { held += bytes; by.set(label, (by.get(label) ?? 0) + bytes); };
  const now = () => ({ second: Math.round(performance.now() / 1000), total: Math.round(held / 1048576),
    ...Object.fromEntries([...by].filter(([, bytes]) => bytes >= 1048576).sort((a, b) => b[1] - a[1]).map(([label, bytes]) => [label, Math.round(bytes / 1048576)])) });
  const card = globalThis.__card = { now, line: [], most: 0 };
  for (const [name, size] of device ? Object.entries(sizes) : []) {
    const create = device[name];
    device[name] = function (what) {
      const it = create.call(this, what), { destroy } = it, bytes = size(what), label = what.label || 'unnamed';
      let live = true;
      const end = () => { if (live) count(label, -bytes); live = false; };
      count(label, bytes);
      lost.register(it, end);
      it.destroy = function () { end(); return destroy.call(this); };
      if (held > card.most) { card.most = held; card.top = now(); }
      return it;
    };
  }
  if (line) setInterval(() => card.line.push(now()), line);
};

const errors = [], out = { density: +DENSITY, size: SIZE };
const browser = await chromium.connect(server.wsEndpoint());
try {
  const page = await browser.newPage({ viewport: { width, height } });
  page.on('pageerror', e => errors.push(`page: ${e.message}`));
  page.on('console', m => { if (m.type() === 'error') errors.push(m.text().slice(0, 500)); });
  await page.addInitScript(watchCard, +(LINE ?? 0));
  if (MIX) await page.route(/landscape-tour\.ts/, async route => {
    const response = await route.fetch(), species = MIX.split(',');
    let i = 0;
    await route.fulfill({ response, body: (await response.text()).replace(/presetId: "[a-z-]+"/g, () => `presetId: "${species[i++ % species.length]}"`) });
  });
  let watching = true;
  /** The highest moment for as long as it is `going`. */
  const highest = async going => {
    let peak = { total: 0 };
    while (going()) {
      const held = await processes(), total = sum(held);
      if (total > peak.total) peak = { total, ...held };
      await new Promise(done => setTimeout(done, +EVERY));
    }
    return peak;
  };
  const watched = highest(() => watching);
  await page.goto(`${BROWSER_URL}/landscape.html?density=${DENSITY}${GROW ? '' : '&bench=1'}`);
  if (!await page.evaluate(async () => !!await navigator.gpu?.requestAdapter())) throw Error('INCONCLUSIVE: no WebGPU adapter');
  await page.waitForFunction(() => document.querySelector('.ls-error-body') || window.__landscapeBench?.frames.length > 10
    || performance.getEntriesByName('valley-mature').length, null, { timeout: 600_000 });
  watching = false; // what follows is not growth
  const landed = Date.now() + 1000 * TOUR;
  const touring = +TOUR ? highest(() => Date.now() < landed) : undefined;
  const stopped = await page.locator('.ls-error-body').textContent({ timeout: 100 }).catch(() => null);
  if (stopped) throw Error(`the page stopped: ${stopped}`);
  if (GROW) out.lastTreeMs = await page.evaluate(() => Math.round(performance.getEntriesByName('valley-mature')[0].startTime));
  const drawn = await page.evaluate(() => window.__landscapeBench?.density ?? window.__landscapeMetrics.treesMature);
  if (drawn !== +DENSITY) throw Error(`the page has no density ${DENSITY}; it drew ${drawn}`);
  if (GROW) {
    await page.evaluate(() => new Promise(done => setTimeout(done, performance.getEntriesByName('valley-mature')[0].startTime + 2000 - performance.now())));
    out.weighedMsAfterLastTree = await page.evaluate(() => Math.round(performance.now() - performance.getEntriesByName('valley-mature')[0].startTime));
    const held = await processes();
    out.twoSecondsAfter = { total: sum(held), ...held };
    // What each worker that makes near trees then holds; one may end meanwhile.
    const near = page.workers().filter(worker => /landscape-worker/.test(worker.url()));
    out.nearWorkerWasm = await Promise.all(near.map(worker => worker.evaluate(`(${wasm})()`).then(({ bytes }) => mib(bytes), () => 'ended')));
  }
  out.peakWhileGrowing = await watched;
  out.peakOnTour = await touring;
  await page.keyboard.press('Space'); // the tour stops
  await page.waitForTimeout(10_000);
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('HeapProfiler.collectGarbage');
  await page.waitForTimeout(5000);
  const held = await processes();
  out.standing = { total: sum(held), ...held };
  const heap = await cdp.send('Runtime.getHeapUsage');
  out.javascript = { objects: mib(heap.usedSize), arrayBuffers: mib(heap.backingStorageSize ?? 0) };
  const of = ({ bytes, probe }) => probe ? [mib(bytes), ...probe.map(mib)] : mib(bytes);
  out.pageWasm = of(await page.evaluate(`(${wasm})()`));
  out.workerWasm = [];
  for (const worker of page.workers()) {
    if (!/landscape-worker/.test(worker.url())) continue;
    out.workerWasm.push(of(await worker.evaluate(`(${wasm})()`)));
  }
  out.card = GROW ? undefined : await page.evaluate(() => Math.round(window.__landscapeBench.renderer.gpuBytes() / 1024 / 1024));
  Object.assign(out, await page.evaluate(() => ({ cardByLabel: __card.now(), cardAtItsMost: __card.top, cardOverTime: __card.line })));
  const probe = await page.evaluate(() => window.__landscapeBench?.renderer.arenaProbe?.());
  if (probe) out.arrays = JSON.parse(probe).map(([name, ...sizes]) => `${name}: ${sizes.map(n => (n / 1024 / 1024).toFixed(1)).join(' / ')}`);
} finally {
  await browser.close();
  await server.close();
}
out.errors = errors;
console.log(JSON.stringify(out, null, 1));
if (OUT) await writeFile(OUT, JSON.stringify(out, null, 1));
if (errors.length) process.exitCode = 1;
