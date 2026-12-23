// node steps.mjs <out.jsonl> '<json array of measure() options>': the steps' pictures on the graphics card.
import { appendFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import { chromium } from "playwright";
const [out, calls] = process.argv.slice(2), root = fileURLToPath(new URL("../../../../", import.meta.url));
const server = await createServer({
  configFile: false, root, logLevel: "error", optimizeDeps: { noDiscovery: true },
  resolve: { alias: [{ find: /^telperion$/, replacement: `${root}dist/telperion.js` }, { find: /^telperion\/three$/, replacement: `${root}dist/three.js` }] },
  server: { host: "127.0.0.1", port: 0, hmr: false, ws: false, watch: null },
});
await server.listen();
const browser = await chromium.launch({ headless: true, args: ["--headless=new", "--no-sandbox", "--enable-features=Vulkan", "--use-angle=vulkan", "--disable-vulkan-surface", "--ignore-gpu-blocklist"] });
try {
  const page = await browser.newPage(), url = `http://127.0.0.1:${server.httpServer.address().port}/`;
  page.on("pageerror", e => console.log("PAGEERROR", e.message));
  page.on("console", m => { if (!m.text().includes("ReadPixels") && ["error", "warning"].includes(m.type())) console.log(m.type(), m.text().slice(0, 300)); });
  await page.route(url, r => r.fulfill({ contentType: "text/html", body: "<!doctype html><body></body>" }));
  await page.goto(url);
  for (const call of JSON.parse(calls)) {
    const r = await page.evaluate(async c => (await import("/.flow/evidence/a-three-js-forest-of-whole-trees-runs-at-game-speed/raw/probe.page.mjs")).measure(c), call);
    if (Array.isArray(r)) { console.log(call.presetId); console.log(r.join('\n')); continue; }
    console.log(r.presetId, r.age, r.bare ? "bare" : "", `steps ${r.stepsMs.toFixed(0)} of ${r.coreMs.toFixed(0)} ms`, r.adapter);
    for (const s of r.report) console.log(`  ${s.error} m at ${s.away.toFixed(0)} m, ${s.crown}+${s.wood}: cover ${s.cover.toFixed(3)} least ${s.least.toFixed(3)} | top ${s.top} px ${(100 * s.top / s.height).toFixed(1)} % | outline ${s.outline.toFixed(1)} px ${(100 * s.outline / s.height).toFixed(1)} % | light with sun ${s.light[0].toFixed(2)}, against ${s.light[1].toFixed(2)}`);
    if (r.still) writeFileSync(out.replace("steps.jsonl", `s/${r.presetId}-${r.age}${r.bare ? "-bare" : ""}.png`), Buffer.from(r.still.split(",")[1], "base64"));
    delete r.still;
    appendFileSync(out, `${JSON.stringify(r)}\n`);
  }
} finally { await browser.close(); await server.close(); }
