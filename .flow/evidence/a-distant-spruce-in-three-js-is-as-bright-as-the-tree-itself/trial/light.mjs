// node light.mjs <out.jsonl> '<json array>': a call is light()'s options (light.page.mjs), each on a page of its own.
import { appendFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import { chromium } from "playwright";
const [out, calls] = process.argv.slice(2), root = fileURLToPath(new URL("../../../../", import.meta.url));
const own = Object.entries({ telperion: "src/index.ts", "telperion/three": "packages/three/three.ts" }).map(([name, path]) => ({ find: new RegExp(`^${name}$`), replacement: root + path }));
const server = await createServer({
  configFile: false, root, cacheDir: `${root}.flow/tmp/vite-light`, logLevel: "error", optimizeDeps: { noDiscovery: true },
  resolve: { alias: own }, server: { host: "127.0.0.1", port: 0, hmr: false, ws: false, watch: null },
});
await server.listen();
const browser = await chromium.launch({ headless: true, args: ["--headless=new", "--no-sandbox", "--ignore-gpu-blocklist", "--enable-features=Vulkan", "--use-angle=vulkan", "--disable-vulkan-surface", "--enable-unsafe-webgpu"] });
const percent = v => (100 * v).toFixed(1).padStart(6);
try {
  for (const call of JSON.parse(calls)) {
    const page = await browser.newPage(), url = `http://127.0.0.1:${server.httpServer.address().port}/`, start = performance.now();
    page.setDefaultTimeout(1500000);
    page.on("pageerror", e => console.log("PAGEERROR", e.message));
    page.on("console", m => { if (!/ReadPixels|GPU stall|vite|WebSocket/.test(m.text()) && ["error", "warning"].includes(m.type())) console.log(m.type(), m.text().slice(0, 600)); });
    await page.route(url, r => r.fulfill({ contentType: "text/html", body: "<!doctype html><body></body>" }));
    await page.goto(url);
    const r = await page.evaluate(async ([from, c]) => (await import(from)).light(c), [`/${import.meta.dirname.slice(root.length)}/light.page.mjs`, call]);
    console.log(JSON.stringify(call), r.adapter, `${((performance.now() - start) / 1000).toFixed(0)} s`);
    for (const { error, step, sharp, cover } of r.rows) console.log(`  ${error.toFixed(2)} m`, ["with", "against"].map((side, i) =>
      `${side}: step ${step[i].toFixed(4)}, tree ${sharp[i].map(v => v.toFixed(4)).join(" ")}, share ${sharp[i].map(v => percent(step[i] / v)).join(" ")}, cover ${cover[i].map(percent).join(" ")}`).join(" | "));
    appendFileSync(out, `${JSON.stringify({ call, ...r })}\n`);
    await page.close();
  }
} finally { await browser.close(); await server.close(); }
