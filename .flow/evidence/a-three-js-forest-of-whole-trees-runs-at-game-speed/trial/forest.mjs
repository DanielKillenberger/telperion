// node forest.mjs <out.jsonl> '<json array>': the example page (apps/three-forest) timed.
// With `count: 1440` it draws nothing and says what the forest chose for a picture that high.
// A call is {api, group, leaf, shadows, trees, software, width, count, views, frames, runs}; stills land
// beside <out.jsonl> as forest-<api>-<view>.png. A frame is fenced: chosen, submitted, then waited for. With
// `flight` the frame before is waited for instead, as a game does, and its time runs from one end to the next.
import { appendFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import { chromium } from "playwright";
const [out, calls] = process.argv.slice(2), root = fileURLToPath(new URL("../../../../", import.meta.url));
process.chdir(root);
const server = await createServer({ root, configFile: `${root}vite.site.config.ts`, logLevel: "error", server: { host: "127.0.0.1", port: 5391, strictPort: false, hmr: false, ws: false, watch: null } });
await server.listen();
const card = ["--enable-features=Vulkan", "--use-angle=vulkan", "--disable-vulkan-surface", "--enable-unsafe-webgpu"];
const soft = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"];
try {
  for (const { api = "webgl", software, views = ["high", "ground", "walk"], frames = 60, runs = 3, width = 2560, name = api, count, flight, ...asked } of JSON.parse(calls)) {
    const browser = await chromium.launch({ headless: true, args: ["--headless=new", "--no-sandbox", "--ignore-gpu-blocklist", ...(software ? soft : card)] });
    try {
      const page = await browser.newPage({ viewport: { width, height: width * 9 / 16 } });
      page.setDefaultTimeout(540000);
      page.on("pageerror", e => console.log("PAGEERROR", e.stack));
      page.on("console", m => { if (!/ReadPixels|WebSocket|websocket/.test(m.text()) && ["error", "warning"].includes(m.type())) console.log(m.type(), m.text().slice(0, 400)); });
      await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/three-forest.html?${new URLSearchParams({ api, ...asked })}`);
      const about = await page.evaluate(async () => {
        const { took, prepareMs, renderer } = await globalThis.forestPage;
        renderer.setAnimationLoop(null);
        return { took, prepareMs };
      });
      console.log(name, JSON.stringify(about));
      for (const view of views) for (let run = 0; run < runs; run++) {
        const row = await page.evaluate(async ({ view, frames, count, flight }) => {
          const { camera, controls, renderer, frame, scene, forest } = await globalThis.forestPage, gpu = renderer.isWebGPURenderer;
          const [from, to] = view === "high" ? [[0, 60, 175], [0, 0, 60]] : [[0, 1.7, 0], [30, 5, -60]];
          camera.position.fromArray(from);
          controls.target.fromArray(to);
          controls.update();
          const step = controls.target.clone().sub(camera.position).setY(0).normalize().multiplyScalar(0.05);
          if (count) {
            const start = performance.now();
            for (let i = 0; i < 100; i++) forest.update(camera, count);
            const update = (performance.now() - start) / 100, sums = new Map();
            for (const o of forest.children) if (o.visible && o.count) {
              const each = (o.geometry.index ?? o.geometry.attributes.position).count / 3, kind = `${o.layers.mask === 1 ? "seen" : "shade"} ${o.matrixAutoUpdate ? "tree" : "cell"} ${each}`;
              const sum = sums.get(kind) ?? [0, 0, 0];
              sums.set(kind, [sum[0] + 1, sum[1] + o.count, sum[2] + o.count * each / 1e6]);
            }
            const rows = [...sums].sort((a, b) => b[1][2] - a[1][2]);
            return { update, draws: rows.reduce((n, r) => n + r[1][0], 0), Mtri: rows.reduce((n, r) => n + r[1][2], 0), rows: rows.slice(0, 24).map(([k, v]) => `${k}: ${v[0]} draws, ${v[1]} placed, ${v[2].toFixed(2)} M`) };
          }
          let before, ended;
          const gl = gpu ? null : renderer.getContext(), pixel = new Uint8Array(4), all = [], update = [], submit = [];
          for (let i = frames > 8 ? -8 : -1; i < frames; i++) {
            if (view === "walk") { camera.position.add(step); controls.target.add(step); controls.update(); }
            if (gpu) { renderer._nodes.nodeFrame.update(); renderer.info.reset(); }
            const start = performance.now(), chose = frame(0), sent = performance.now();
            if (flight) {
              const own = gpu ? renderer.backend.device.queue.onSubmittedWorkDone() : gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
              gl?.flush();
              if (gpu) await before;
              else if (before) { while (gl.getSyncParameter(before, gl.SYNC_STATUS) !== gl.SIGNALED) await new Promise(r => { const c = new MessageChannel(); c.port1.onmessage = r; c.port2.postMessage(0); }); gl.deleteSync(before); }
              before = own;
              const now = performance.now();
              if (i >= 0) { all.push(now - ended); update.push(chose); submit.push(sent - start - chose); }
              ended = now;
              if (!gpu && i % 8 === 0) await new Promise(r => setTimeout(r));
              continue;
            }
            if (gpu) await renderer.backend.device.queue.onSubmittedWorkDone(); else gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
            if (i >= 0) { all.push(performance.now() - start); update.push(chose); submit.push(sent - start - chose); }
            if (i % 8 === 0) await new Promise(r => setTimeout(r));
          }
          const at = (list, share) => +[...list].sort((a, b) => a - b)[Math.min(list.length - 1, Math.floor(share * list.length))].toFixed(2);
          const parts = {};
          scene.traverse(o => { if (o.isInstancedMesh && o.visible && o.count) {
            const kind = o.layers.mask !== 1 ? "shadow" : o.geometry.getAttribute("aLeaf") || !o.geometry.index ? "near" : "far";
            const tri = o.count * (o.geometry.index ?? o.geometry.attributes.position).count / 3, p = parts[kind] ??= [0, 0, 0];
            p[0]++; p[1] += o.count; p[2] += tri / 1e6;
          } });
          const { calls, drawCalls, triangles } = renderer.info.render;
          return { ms: at(all, 0.5), p99: at(all, 0.99), update: at(update, 0.5), updateP99: at(update, 0.99), submit: at(submit, 0.5), calls: gpu ? drawCalls : calls, Mtri: +(triangles / 1e6).toFixed(2), parts };
        }, { view, frames, count, flight });
        console.log(name, view, flight ? "in flight" : "", JSON.stringify(row, null, count ? 1 : 0));
        appendFileSync(out, JSON.stringify({ name, api, flight, ...asked, view, run, ...row }) + "\n");
        if (!run && !count) {
          const png = await page.evaluate(async () => { const { frame, renderer } = await globalThis.forestPage; frame(0); return new Promise(r => renderer.domElement.toBlob(b => { const f = new FileReader(); f.onload = () => r(f.result); f.readAsDataURL(b); })); });
          writeFileSync(resolve(dirname(out), `forest-${name}-${view}.png`), Buffer.from(png.split(",")[1], "base64"));
        }
      }
    } finally { await browser.close(); }
  }
} finally { await server.close(); }
