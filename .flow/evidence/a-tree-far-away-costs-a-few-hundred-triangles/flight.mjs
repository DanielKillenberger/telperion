/* A flight over 3,000 spruces from 1,100 m down to 100 m, with today's ladder
 * and with the added steps, sun behind and against; every change of step on its
 * own; and how much the map sparkles. Pictures, film and figures in raw/flight:
 * telperion-heavy 6 --share --gpu 3 --minutes 30 -- node .flow/evidence/<spec>/flight.mjs [changes] [sparkle] [film] */
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { createServer } from 'vite';
const here = new URL('./', import.meta.url), root = fileURLToPath(new URL('../../../', here));
const { compilerOptions: { paths } } = JSON.parse(readFileSync(`${root}tsconfig.json`, 'utf8'));
const alias = [...Object.entries(paths).map(([name, [path]]) => ({ find: new RegExp(`^${name}$`), replacement: root + path })), { find: /^three$/, replacement: `${root}node_modules/three/build/three.module.js` }];
const server = await createServer({ root, configFile: false, cacheDir: `${root}.flow/tmp/vite-far`, resolve: { alias }, server: { host: '127.0.0.1', port: 0, hmr: false, watch: null }, optimizeDeps: { noDiscovery: true } });
await server.listen();
const url = `http://127.0.0.1:${server.httpServer.address().port}`, out = fileURLToPath(new URL('raw/flight/', here));
const browser = await chromium.launch({ args: '--no-sandbox --headless=new --ignore-gpu-blocklist --enable-features=Vulkan --use-angle=vulkan --disable-vulkan-surface'.split(' ') });
const asked = process.argv.slice(2), does = name => !asked.length || asked.includes(name), SUNS = [['behind', true], ['against', false]], FRAMES = 300;
const p = v => (100 * v).toFixed(1), save = (name, text) => writeFileSync(`${out}${name}.jpg`, Buffer.from(text, 'base64'));
mkdirSync(out, { recursive: true });
try {
  const page = await browser.newPage();
  page.setDefaultTimeout(1200000);
  page.on('pageerror', e => console.log(String(e)));
  await page.route(`${url}/`, r => r.fulfill({ contentType: 'text/html', body: '<!doctype html>' }));
  await page.goto(`${url}/`);
  const all = await page.evaluate(async path => (window.flight = await import(path)).open(), `/${fileURLToPath(new URL('flight.page.mjs', here)).slice(root.length)}`);
  // Those of the added steps, the one onto today's coarsest, and the next, which is today's own.
  const changes = all.filter(c => c.k <= c.first + 2 && c.away <= 1200);
  if (does('changes')) for (const c of changes) {
    const said = [];
    for (const [name, behind] of SUNS) {
      const { bright, covered, moved, picture } = await page.evaluate(([c, b]) => window.flight.change(c, b), [c, behind]);
      save(`change-${c.age}-${c.errors[0].toFixed(2)}-${name}`, picture);
      said.push(`${name} ${p(bright)} (area ${p(covered)}, a pixel by ${moved.toFixed(1)})`);
    }
    console.log(`spruce ${c.age}, ${c.errors.map(e => e.toFixed(2)).join(' to ')} m at ${c.away.toFixed(0)} m, ${c.triangles.join(' to ')} triangles${c.k === c.first ? ", today's own" : c.k === c.first - 1 ? ", onto today's" : ''}: brightness after ${said.join(', ')}`);
  }
  if (does('sparkle')) for (const away of [1100, 800, 550, 400, 250, 150]) {
    const said = [];
    for (const [name, behind] of SUNS) {
      const [a, b] = await page.evaluate(([away, behind]) => ['old', 'new'].map(l => window.flight.sparkle(away, behind, l)), [away, behind]);
      said.push(`${name} ${a.mean.toFixed(2)} (${a.high}) to ${b.mean.toFixed(2)} (${b.high})`);
    }
    console.log(`sparkle at ${away} m, old to new, mean and highest hundredth: ${said.join(', ')}`);
  }
  if (does('film')) for (const [name, behind] of SUNS) {
    const curves = {};
    for (const ladder of ['old', 'new']) {
      const folder = `${out}${name}-${ladder}/`;
      mkdirSync(folder, { recursive: true });
      curves[ladder] = [];
      for (let i = 0; i < FRAMES; i++) {
        const away = 1100 * (100 / 1100) ** (i / (FRAMES - 1)), { bright, picture } = await page.evaluate(([a, b, l]) => window.flight.frame(a, b, l), [away, behind, ladder]);
        writeFileSync(`${folder}${String(i).padStart(3, '0')}.jpg`, Buffer.from(picture, 'base64'));
        curves[ladder].push(bright);
      }
      execFileSync('ffmpeg', ['-y', '-loglevel', 'error', '-framerate', '30', '-i', `${folder}%03d.jpg`, '-c:v', 'libx264', '-crf', '16', '-pix_fmt', 'yuv420p', `${out}${name}-${ladder}.mp4`]);
    }
    writeFileSync(`${out}${name}.json`, JSON.stringify(curves));
    const jump = c => Math.max(...c.slice(1).map((v, i) => Math.abs(v / c[i] - 1)));
    const ratio = curves.new.map((v, i) => v / curves.old[i]);
    console.log(`film, sun ${name}: whole picture new against old ${p(Math.min(...ratio))} to ${p(Math.max(...ratio))}; largest change from one frame to the next old ${p(jump(curves.old))} %, new ${p(jump(curves.new))} %`);
  }
} finally { await browser.close(); await server.close(); }
