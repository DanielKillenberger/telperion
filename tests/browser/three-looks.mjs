import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { createServer } from 'vite';

/* THE THREE.JS HALF OF A LOOKS PAIR
 *
 * Draws each tree of a camera list with the public adapter, in the Studio's
 * default light, from the poses the native Studio stills print
 * (`examples/headless`). Needs a hardware adapter and an already built core
 * (`npm run wasm:build`), so no CI job runs it.
 *
 *   node tests/browser/three-looks.mjs <cameras.json> <out dir> [webgl|webgpu] [tree or shot,...] [tone.glsl]
 *
 * A tone.glsl holding a `CustomToneMapping` replaces AgX under WebGL, to tell
 * the material's share of a difference from the tone curve's.
 * PHONE=<slowdown> draws at a phone's 1170 by 2532 pixels on a processor slowed
 * that many times; the graphics card stays as fast as it is.
 * LOOK=<json> is passed on as the adapter's options; with `instanced` set, the
 * wood is drawn as instances, whose matrices the tree's own undoes.
 * MATERIAL=<json> lays material rows over the preset's, for a bark no preset has.
 * EARLY=1 draws a tree before it is ready, and pictures it after.
 * cameras.json: { tree: { shot: { position, target, fov } } } */
const [cameras, out, api = 'webgl', only, toneFile] = process.argv.slice(2);
const root = new URL('../../', import.meta.url), wanted = only && only !== 'all' ? only.split(',') : null;
const tone = toneFile && await readFile(toneFile, 'utf8');
const { paths } = JSON.parse(await readFile(new URL('tsconfig.json', root), 'utf8')).compilerOptions;
const alias = Object.entries(paths).map(([name, [path]]) => ({ find: new RegExp(`^${name}$`), replacement: fileURLToPath(new URL(path, root)) }));
const server = await createServer({ configFile: false, root: fileURLToPath(root), resolve: { alias }, optimizeDeps: { entries: [], include: ['three', 'three/webgpu', 'three/tsl'] }, server: { host: '127.0.0.1', port: 0, hmr: false, ws: false } });
await server.listen();
const url = `http://127.0.0.1:${server.httpServer.address().port}`;
const browser = await chromium.launch({ channel: 'chromium', headless: true, args: ['--no-sandbox', '--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-angle=vulkan', '--disable-vulkan-surface', '--ignore-gpu-blocklist'] });
const timings = {}, phone = Number(process.env.PHONE);
try {
  await mkdir(out, { recursive: true });
  for (const [tree, shots] of Object.entries(JSON.parse(await readFile(cameras, 'utf8')))) {
    const taken = Object.entries(shots).filter(([shot]) => !wanted || wanted.includes(shot) || wanted.includes(tree));
    if (!taken.length) continue;
    const page = await browser.newPage({ viewport: { width: 1200, height: 1200 } });
    page.setDefaultTimeout(300000);
    page.on('console', m => { if (['error', 'warning'].includes(m.type())) console.log(`${tree}: ${m.text().slice(0, 600)}`); });
    page.on('pageerror', e => console.log(`${tree}: ${e}`));
    await page.route(url + '/', r => r.fulfill({ contentType: 'text/html', body: '<!doctype html><body style="margin:0"></body>' }));
    if (phone) await (await page.context().newCDPSession(page)).send('Emulation.setCPUThrottlingRate', { rate: phone });
    await page.goto(url + '/');
    for (const [shot, camera] of taken) {
      const drawn = await page.evaluate(async ask => (await import('/tests/browser/three-looks.page.mjs')).draw(ask), { gpu: api === 'webgpu', id: tree, camera, frames: 15, tone, size: phone ? [1170, 2532] : undefined, options: { look: JSON.parse(process.env.LOOK ?? '{}'), material: JSON.parse(process.env.MATERIAL ?? '{}'), early: !!process.env.EARLY } });
      await writeFile(`${out}/${tree}-${shot}.png`, Buffer.from(drawn.png, 'base64'));
      (timings[tree] ??= {})[shot] = drawn.ms;
      console.log(tree, shot, `${drawn.ms?.toFixed(2)} ms, ${drawn.cpu?.toFixed(2)} of it asking`, JSON.stringify(drawn.info));
    }
    await page.close();
  }
  await writeFile(`${out}/timings-${api}.json`, JSON.stringify(timings, null, 1));
} finally { await browser.close(); await server.close(); }
