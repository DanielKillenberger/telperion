/* A first visit must not hold the browser. Every tab, and the window around
 * them, is drawn through one GPU process, and Chrome parses a shader module
 * and compiles a synchronous pipeline on that process's main thread. So each
 * page is opened as a first visit is, with a fresh profile and an empty
 * driver cache, while a second tab asks the GPU process for an answer every
 * 100 ms and times it, and the page's own longest task is read beside it.
 * PAGES names the pages to open. */
import { mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { chromium } from 'playwright';

const BASE_URL = process.env.BROWSER_URL?.replace(/\/$/, '');
if (!BASE_URL) throw Error('BROWSER_URL is required (run via `npm run test:first-visit`)');
const LINUX = process.platform === 'linux';
/** The longest another tab may wait for the GPU process, and the page's own
 * thread be held, in milliseconds. */
const LONGEST_WAIT = 2_000;
const LIMIT = 60_000;
/** The longest task of a page that grows its trees as the Landscape does:
 * twice the Landscape's, and what a task shorter than 50 ms, which no browser
 * tells of, may be off by. */
const besideLandscape = task => 2 * task + 100;
/** Bytes of the canvas as a JPEG: an empty one has about 5,000, a bare room
 * 3,000, and the smallest picture with a tree 38,000. */
const PICTURE = 20_000;

/** Each page's address, whether it is as far as it is watched, and what sets
 * it apart. Home is the explorer's sheet, turned once and watched until twelve
 * trees are grown on this machine and drawn. The Grove is watched until its
 * last tree stands. It grows them as the Landscape does, so its own thread is
 * held to what the Landscape's reached in this run (`likeLandscape`), not to
 * seconds. The valley is a small Landscape watched until its last tree is
 * grown, near trees and all. */
const PAGES = {
  home: ['/', () => {
    if (!window.__turned) {
      const others = [...document.querySelectorAll('button')].find(button => button.textContent === 'Twelve others' && !button.disabled);
      if (!window.__gpu.programs || !others) return false;
      others.click();
      window.__turned = true;
      return false;
    }
    return document.querySelectorAll('.tile img').length === 12 && !document.querySelector('.growing');
  }, { limit: 180_000 }],
  find: ['/find/o07', () => !!document.querySelector('.find-acts .claim:enabled')
    && /m tall/.test(document.body.innerText)],
  tree: ['/tree/european-beech', () => !/Starting renderer|Growing…|Preparing the picture/.test(document.body.innerText)
    && /foliage instances/.test(document.body.innerText)],
  landscape: ['/landscape', () => {
    const m = window.__landscapeMetrics;
    return m?.ready && m.treesSprouted > 0 && !m.stats.skipped && m.totalFrames > 10;
  }],
  grove: ['/grove', () => window.__gpu.programs > 0 && !/Initializing/.test(document.body.innerText)
    && !document.querySelector('.grove-status') && /\b[1-9]\d* FPS/i.test(document.body.innerText), { likeLandscape: true }],
  valley: ['/landscape?density=64', () => {
    const m = window.__landscapeMetrics;
    return m?.ready && !m.loading && m.heroUploads > 0 && !m.stats.skipped;
  }, { limit: 240_000 }],
};

/** Counts what the page asks the device for, before any of its code runs. */
function watchDevice() {
  const seen = window.__gpu = { programs: 0, synchronous: [], modules: 0, together: 0, task: 0 };
  new PerformanceObserver(list => {
    for (const { duration } of list.getEntries()) seen.task = Math.max(seen.task, Math.round(duration));
  }).observe({ type: 'longtask', buffered: true });
  if (!window.GPUDevice) return;
  const watch = (name, before) => {
    const made = GPUDevice.prototype[name];
    GPUDevice.prototype[name] = function (descriptor) {
      before(descriptor?.label ?? '');
      return made.call(this, descriptor);
    };
  };
  for (const name of ['createRenderPipeline', 'createComputePipeline']) {
    watch(name, label => { seen.programs++; seen.synchronous.push(label); });
    watch(`${name}Async`, () => { seen.programs++; });
  }
  // Modules handed over in one task are parsed in one stretch.
  let inTask = 0;
  const { port1, port2 } = new MessageChannel();
  port1.onmessage = () => { inTask = 0; };
  watch('createShaderModule', () => {
    if (inTask++ === 0) port2.postMessage(null);
    seen.modules++;
    seen.together = Math.max(seen.together, inTask);
  });
}

/** Asks the GPU process for an adapter again and again, and times it. */
function askAgain() {
  const seen = window.__waits = { longest: 0, asked: 0, since: null };
  const ask = async () => {
    seen.since = performance.now();
    await navigator.gpu.requestAdapter();
    seen.longest = Math.max(seen.longest, performance.now() - seen.since);
    seen.since = null;
    seen.asked++;
    setTimeout(ask, 100);
  };
  void ask();
}

/** The canvas as a viewer sees it, which a screenshot of the page leaves out. */
const picture = page => page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(() =>
  done(document.querySelector('canvas').toDataURL('image/jpeg', 0.8).split(',')[1])))))
  .then(data => Buffer.from(data, 'base64'));

async function visit(name) {
  const [path, shown, { likeLandscape = false, limit = LIMIT } = {}] = PAGES[name];
  const cache = await mkdtemp(join(tmpdir(), 'first-visit-'));
  const browser = await chromium.launch({
    headless: true, channel: 'chromium',
    env: { ...process.env, __GL_SHADER_DISK_CACHE_PATH: cache },
    args: ['--no-sandbox', '--enable-unsafe-webgpu', '--ignore-gpu-blocklist',
      ...(LINUX ? ['--enable-features=Vulkan', '--use-angle=vulkan', '--disable-vulkan-surface'] : [])],
  });
  try {
    const context = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    await context.route('https://bystander.test/', route => route.fulfill({ contentType: 'text/html', body: '' }));
    const other = await context.newPage();
    await other.goto('https://bystander.test/');
    // A browser still starting refuses its first requests, and one without a
    // graphics card may offer a software adapter, which the renderer refuses.
    const adapter = await other.waitForFunction(async () => {
      const info = (await navigator.gpu?.requestAdapter())?.info;
      return info && !info.isFallbackAdapter && !/swiftshader|llvmpipe/i.test(`${info.architecture} ${info.description}`);
    }, null,
      { timeout: 10_000, polling: 250 }).then(() => true, () => false);
    if (!adapter) return { name, noAdapter: true };
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    page.on('console', message => { if (message.type() === 'error') errors.push(message.text()); });
    await page.addInitScript(watchDevice);
    await other.evaluate(askAgain);
    const from = Date.now();
    await page.goto(BASE_URL + path, { waitUntil: 'commit' });
    let ready = await page.waitForFunction(shown, null, { timeout: limit, polling: 100 }).then(() => true, () => false);
    let still;
    while (ready && (still = await picture(page)).length < PICTURE) {
      ready = Date.now() - from < limit;
      await page.waitForTimeout(250);
    }
    const seconds = (Date.now() - from) / 1000;
    const says = ready ? '' : await page.evaluate(() => document.body.innerText.replace(/\s+/g, ' ').slice(0, 300));
    const gpu = await page.evaluate(() => window.__gpu);
    const waits = await other.evaluate(() => {
      const { longest, asked, since } = window.__waits;
      return { asked, longest: Math.round(Math.max(longest, since === null ? 0 : performance.now() - since)) };
    });
    if (process.env.STILLS_DIR && still) await writeFile(join(process.env.STILLS_DIR, `${name}.jpg`), still);
    return { name, likeLandscape, limit, ready, says, still: still?.length ?? 0, seconds, ...gpu, ...waits, errors };
  } finally {
    await Promise.race([browser.close(), new Promise(done => setTimeout(done, 5_000))]);
    await rm(cache, { recursive: true, force: true });
  }
}

let failed = false;
let landscape;
const names = (process.env.PAGES ?? Object.keys(PAGES).join(',')).split(',');
// The Grove is judged by the Landscape's figure, so that is read first.
if (names.includes('grove')) names.sort((a, b) => (b === 'landscape') - (a === 'landscape'));
if (names.includes('grove') && names[0] !== 'landscape') names.unshift('landscape');
for (const name of names) {
  const seen = await visit(name);
  if (seen.noAdapter) {
    console.log(`INCONCLUSIVE: no WebGPU adapter for ${name}`);
    process.exit(2);
  }
  if (name === 'landscape') landscape = seen.task;
  const longest = seen.likeLandscape ? besideLandscape(landscape) : LONGEST_WAIT;
  const faults = [
    seen.task > longest && `the page's own thread was held for ${seen.task} ms, over ${longest} ms`,
    !seen.ready && `was not there in ${seen.limit / 1000} s: a picture of ${seen.still} bytes, and the page says "${seen.says}"`,
    seen.synchronous.length > 0 && `${seen.synchronous.length} programs made synchronously (${seen.synchronous.slice(0, 4).join(', ')}, …)`,
    seen.together > 1 && `${seen.together} shader modules handed over in one task`,
    seen.longest > LONGEST_WAIT && `another tab waited ${seen.longest} ms for the GPU process`,
    ...seen.errors.map(error => `error: ${error}`),
  ].filter(Boolean);
  console.log(`${faults.length ? 'FAIL' : 'PASS'} ${name}: ${seen.seconds.toFixed(1)} s, ${seen.modules} modules, `
    + `${seen.programs} programs, another tab waited ${seen.longest} ms at most (${seen.asked} asks), longest task ${seen.task} ms`);
  for (const fault of faults) console.log(`  ${fault}`);
  failed ||= faults.length > 0;
}
process.exit(failed ? 1 : 0);
