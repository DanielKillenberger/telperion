/* The page of apps/three-forest, 4,450 trees at 2560x1440, from two checkouts
 * by turns: the time of a picture until the card is done, in the README's
 * three views and on a walk. Both built (node scripts/build-wasm.mjs):
 * telperion-heavy 7 --card --minutes 9 -- node .flow/evidence/<spec>/forest-times.mjs <before> <after> */
import { chromium } from 'playwright';
import { createServer } from 'vite';
const roots = process.argv.slice(2, 4).map(r => r.replace(/\/?$/, '/')), FRAMES = 40, ROUNDS = 12;
const VIEWS = { down: [[0, 90, 40], [0, 0, 0]], across: [[0, 60, 175], [0, 0, 60]], ground: [[0, 1.7, 0], [30, 5, -60]], walk: [[0, 1.7, 0], [30, 5, -60]] };
const browser = await chromium.launch({ args: '--headless=new --no-sandbox --ignore-gpu-blocklist --enable-features=Vulkan --use-angle=vulkan --disable-vulkan-surface'.split(' ') });
const servers = [], pages = [], middle = v => [...v].sort((a, b) => a - b)[v.length >> 1];
try {
  for (const root of roots) {
    const server = await createServer({ root, configFile: `${root}vite.site.config.ts`, cacheDir: `${root}.flow/tmp/vite-forest`, logLevel: 'error', server: { host: '127.0.0.1', port: 0, hmr: false, ws: false, watch: null } });
    servers.push(server);
    await server.listen();
    const page = await browser.newPage({ viewport: { width: 2560, height: 1440 } });
    page.setDefaultTimeout(300_000);
    page.on('pageerror', e => console.log(String(e)));
    await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/three-forest.html?quality=${process.env.QUALITY ?? 'high'}`);
    await page.evaluate(async () => (await globalThis.forestPage).renderer.setAnimationLoop(null));
    pages.push(page);
  }
  const times = roots.map(() => ({})), triangles = roots.map(() => ({}));
  for (let round = 0; round < ROUNDS; round++) for (const [view, at] of Object.entries(VIEWS)) for (const k of round % 2 ? [1, 0] : [0, 1]) {
    const r = await pages[k].evaluate(async ([view, [from, to], frames]) => {
      const { camera, controls, renderer, frame, forest } = await globalThis.forestPage, gl = renderer.getContext(), pixel = new Uint8Array(4), all = [];
      camera.position.fromArray(from);
      controls.target.fromArray(to);
      controls.update();
      const step = controls.target.clone().sub(camera.position).setY(0).normalize().multiplyScalar(0.05);
      for (let i = -10; i < frames; i++) {
        if (view === 'walk') { camera.position.add(step); controls.target.add(step); controls.update(); }
        const start = performance.now();
        frame(0);
        gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
        if (i >= 0) all.push(performance.now() - start);
        if (i % 8 === 0) await new Promise(done => setTimeout(done));
      }
      const sum = { seen: 0, shade: 0 };
      for (const o of forest.children) if (o.visible && o.count) sum[o.layers.mask === 1 ? 'seen' : 'shade'] += o.count * (o.geometry.index ?? o.geometry.attributes.position).count / 3e6;
      return { all, sum };
    }, [view, at, FRAMES]);
    (times[k][view] ??= []).push(middle(r.all));
    triangles[k][view] = r.sum;
  }
  for (const view of Object.keys(VIEWS)) {
    // Each round has both builds a moment apart, so their ratio is what a round tells.
    const ratios = times[0][view].map((t, i) => times[1][view][i] / t), mean = v => v.reduce((x, y) => x + y) / v.length, m = mean(ratios);
    const sure = 2 * Math.sqrt(mean(ratios.map(r => (r - m) ** 2)) / (ratios.length - 1));
    const told = k => `${middle(times[k][view]).toFixed(2)} ms, ${triangles[k][view].seen.toFixed(2)} + ${triangles[k][view].shade.toFixed(2)} M`;
    console.log(`${view}: before ${told(0)}; after ${told(1)}; after against before ${(100 * m).toFixed(1)} % +- ${(100 * sure).toFixed(1)}`);
  }
} finally { await browser.close(); await Promise.all(servers.map(s => s.close())); }
