import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { createReadStream, existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { extname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { MAX_QUIET_SECONDS, QuietError, withQuiet } from './quiet.mjs';

/* A game's map of whole trees, drawn with two builds of the package: 3,788
 * spruces of six models at fixed places, instanced as the package's README
 * shows, seen from 60, 150 and 1,070 m at 1920x1080 by WebGLRenderer.
 *
 *   npm run build                                    # the build under test, in dist/
 *   telperion-heavy 6 --share -- npm run bench:game  # against the 0.6.0 npm hands out
 *   ... npm run bench:game -- <before> <after>       # two built checkouts, or versions
 *   ... npm run bench:game -- --counts               # triangles and pictures alone
 *
 * It prints a table and writes .flow/tmp/bench-game/result.json with a picture
 * a view beside it. The trees of a build are grown once and kept there. Times
 * compare builds on one machine in one run, never two machines. */
const root = fileURLToPath(new URL('../', import.meta.url)), OUT = join(root, '.flow/tmp/bench-game');
const SETTLED = 0.05, ROUNDS = 2, SHORT = 'the card changed its clock too often to tell';
const counts = process.argv.includes('--counts'), named = process.argv.slice(2).filter(a => !a.startsWith('--'));
const builds = [named[0] ?? '0.6.0', named[1] ?? root].map(build);
mkdirSync(OUT, { recursive: true });

/** A built package: a checkout, or a version npm has. */
function build(name) {
  let folder = resolve(name);
  if (/^\d+\.\d+\.\d+/.test(name)) {
    const held = join(OUT, `npm-${name}`);
    folder = join(held, 'node_modules/telperion');
    if (!existsSync(folder)) execFileSync('npm', ['install', '--prefix', held, '--no-save', '--ignore-scripts', '--legacy-peer-deps', '--no-audit', '--no-fund', `telperion@${name}`], { stdio: 'inherit', timeout: 120_000 });
  }
  const dist = join(folder, 'dist'), hash = createHash('sha256');
  if (!existsSync(join(dist, 'telperion.wasm'))) throw Error(`${folder} is not built: run npm run build there`);
  const { version } = JSON.parse(readFileSync(join(folder, 'package.json'), 'utf8'));
  // The presets and the reading of the core's arrays are JavaScript.
  for (const file of readdirSync(dist).filter(f => /\.(js|wasm)$/.test(f)).sort()) hash.update(file).update(readFileSync(join(dist, file)));
  return { folder, name: /^\d/.test(name) ? name : `${version} in ${folder}`, trees: hash.digest('hex').slice(0, 12) };
}

/** `/0/` and `/1/` are the builds, `/three/` the installed three.js, and
 * `/trees/` what was grown, read and written. */
const server = createServer(async (request, response) => {
  const { pathname } = new URL(request.url, 'http://bench'), [, first, ...rest] = pathname.split('/'), path = rest.join('/');
  if (first === 'page') {
    const imports = { three: '/three/three.module.js', telperion: `/${path}/dist/telperion.js`, 'telperion/three': `/${path}/dist/three.js` };
    response.writeHead(200, { 'Content-Type': 'text/html' });
    return response.end(`<!doctype html><script type="importmap">${JSON.stringify({ imports })}</script>`);
  }
  const folder = { 0: builds[0].folder, 1: builds[1].folder, three: join(root, 'node_modules/three/build'), trees: OUT, tests: join(root, 'tests/browser') }[first];
  const file = folder && join(folder, path);
  if (first === 'trees' && request.method === 'PUT') {
    const chunks = [];
    for await (const chunk of request) chunks.push(chunk);
    writeFileSync(file, Buffer.concat(chunks));
    return response.writeHead(204).end();
  }
  if (!file || !existsSync(file) || !statSync(file).isFile()) return response.writeHead(404).end();
  const type = { '.js': 'text/javascript', '.mjs': 'text/javascript', '.wasm': 'application/wasm' }[extname(file)] ?? 'application/octet-stream';
  response.writeHead(200, { 'Content-Type': type });
  createReadStream(file).pipe(response);
});
await new Promise(done => server.listen(0, '127.0.0.1', done));
const url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ args: ['--headless=new', '--no-sandbox', '--ignore-gpu-blocklist', '--enable-features=Vulkan', '--use-angle=vulkan', '--disable-vulkan-surface', '--disable-background-timer-throttling', '--disable-renderer-backgrounding'] });

const middle = (values, share = 0.5) => [...values].sort((a, b) => a - b)[Math.floor((values.length - 1) * share)];
const apart = (a, b) => Math.abs(a - b) / Math.min(a, b);
const round = (v, digits = 3) => v === null ? null : +v.toFixed(digits);

try {
  const pages = [];
  for (const [k, { trees }] of builds.entries()) {
    const page = await browser.newPage();
    page.setDefaultTimeout(300_000);
    page.on('pageerror', error => console.error(String(error)));
    await page.goto(`${url}/page/${k}`);
    pages.push(page);
    const made = await page.evaluate(async t => (window.game = await import('/tests/game-bench.page.mjs')).open(t), trees);
    const asked = await page.context().newCDPSession(page);
    await asked.send('HeapProfiler.collectGarbage');
    const { usedSize, backingStorageSize } = await asked.send('Runtime.getHeapUsage');
    Object.assign(builds[k], { ...made, pageMB: (usedSize + backingStorageSize) / 1e6, views: {} });
  }
  const VIEWS = [60, 150, 1070];
  for (const away of VIEWS) for (const [k, page] of pages.entries()) {
    const { picture, ...seen } = await page.evaluate(a => window.game.look(a), away);
    writeFileSync(join(OUT, `${k ? 'after' : 'before'}-${away}.png`), Buffer.from(picture, 'base64'));
    builds[k].views[away] = { ...seen, rounds: [] };
  }
  // One build after the other and then the other way round, so that a slower
  // minute meets both. The first round only warms the card up.
  if (!counts && builds.every(b => b.timed)) {
    for (let i = 0; i <= ROUNDS; i++) for (const away of VIEWS) for (const k of i % 2 ? [0, 1] : [1, 0]) {
      if (i === 0) {
        await pages[k].evaluate(a => window.game.time(a), away);
        continue;
      }
      let times = null;
      try {
        times = await withQuiet(MAX_QUIET_SECONDS, () => pages[k].evaluate(a => window.game.time(a), away));
      } catch (err) {
        if (!(err instanceof QuietError)) throw err;
        builds[k].views[away].quietError ??= err.message;
      }
      builds[k].views[away].rounds.push(times);
    }
  }
  report(VIEWS);
} finally {
  await browser.close();
  server.close();
}

function report(VIEWS) {
  const why = counts ? 'not asked for (--counts)' : builds.every(b => b.timed) ? null : "this browser does not give the card's time (EXT_disjoint_timer_query_webgl2)";
  const lines = [], result = { card: builds[0].card, size: [1920, 1080], times: why ?? 'milliseconds of the card', builds: [] };
  for (const b of builds) {
    const views = {};
    for (const away of VIEWS) {
      const { triangles, rounds, quietError } = b.views[away], view = views[away] = { triangles };
      if (why) continue;
      if (quietError) { view.times = quietError; continue; }
      if (rounds.includes(null)) { view.times = SHORT; continue; }
      for (const pass of ['colour', 'shadow']) {
        const all = rounds.flatMap(r => r[pass]), halves = rounds.map(r => middle(r[pass]));
        // A card whose clock moved, or that others used, gives no figure to trust.
        view[pass] = { median: round(middle(all)), p95: round(middle(all, 0.95)), settled: apart(...halves) <= SETTLED };
      }
    }
    result.builds.push({ name: b.name, grownMs: b.grownMs, meshesMB: round(b.meshesMB, 1), pageMB: round(b.pageMB, 1), views });
  }
  for (const away of VIEWS) for (const pass of ['colour', 'shadow']) {
    const cells = result.builds.map(({ views: { [away]: v } }) => [
      `${(v.triangles[pass] / 1e6).toFixed(3)} M`, why || v.times ? '-' : `${v[pass].median} (${v[pass].p95})${v[pass].settled ? '' : ' not settled'}`]);
    lines.push(`| ${away} m | ${pass} | ${cells.map(c => c.join(' | ')).join(' | ')} |`);
  }
  console.log(`On ${result.card}. Before: ${builds[0].name}. After: ${builds[1].name}.`);
  console.log(why ? `No times: ${why}.` : 'Times are milliseconds of the card, the median and in brackets the 95th percentile.');
  for (const away of VIEWS) {
    const reasons = [...new Set(result.builds.map(b => b.views[away].times).filter(Boolean))];
    for (const reason of reasons) console.log(`No times from ${away} m: ${reason}.`);
  }
  console.log(['| Seen from | Pass | Before, triangles | ms | After, triangles | ms |', '|---|---|---|---|---|---|', ...lines].join('\n'));
  for (const [k, b] of result.builds.entries()) console.log(`${k ? 'After' : 'Before'}: meshes ${b.meshesMB} MB, page ${b.pageMB} MB`);
  writeFileSync(join(OUT, 'result.json'), `${JSON.stringify(result, null, 2)}\n`);
  console.log(`${OUT}/result.json, and a picture of each view beside it`);
}
