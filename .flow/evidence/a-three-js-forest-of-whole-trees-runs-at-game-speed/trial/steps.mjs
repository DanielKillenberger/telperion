// node steps.mjs <out.jsonl> '<json array>': the steps' pictures on the graphics card. A call is
// measure()'s options (tests/browser/three-steps.page.mjs), or with a name stills()'s, saved as <name>.png beside.
import { appendFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import { chromium } from "playwright";
const [out, calls] = process.argv.slice(2), root = fileURLToPath(new URL("../../../../", import.meta.url));
const pages = { measure: "/tests/browser/three-steps.page.mjs", stills: `/${import.meta.dirname.slice(root.length)}/stills.page.mjs` };
const server = await createServer({
  configFile: false, root, logLevel: "error", optimizeDeps: { noDiscovery: true },
  resolve: { alias: [{ find: /^telperion$/, replacement: `${root}dist/telperion.js` }, { find: /^telperion\/three$/, replacement: `${root}dist/three.js` }] },
  server: { host: "127.0.0.1", port: 0, hmr: false, ws: false, watch: null },
});
await server.listen();
const browser = await chromium.launch({ headless: true, args: ["--headless=new", "--no-sandbox", "--enable-features=Vulkan", "--use-angle=vulkan", "--disable-vulkan-surface", "--ignore-gpu-blocklist"] });
const percent = v => (100 * v).toFixed(1);
try {
  const page = await browser.newPage(), url = `http://127.0.0.1:${server.httpServer.address().port}/`;
  page.on("pageerror", e => console.log("PAGEERROR", e.message));
  page.on("console", m => { if (!m.text().includes("ReadPixels") && ["error", "warning"].includes(m.type())) console.log(m.type(), m.text().slice(0, 300)); });
  await page.route(url, r => r.fulfill({ contentType: "text/html", body: "<!doctype html><body></body>" }));
  await page.goto(url);
  for (const call of JSON.parse(calls)) {
    const kind = call.name ? "stills" : "measure";
    const r = await page.evaluate(async ([from, name, c]) => (await import(from))[name](c), [pages[kind], kind, call]);
    if (call.name) {
      writeFileSync(resolve(dirname(out), "s", `${call.name}.png`), Buffer.from(r.png.split(",")[1], "base64"));
      console.log(call.name, JSON.stringify(r.rows));
      continue;
    }
    console.log(r.presetId, r.age, r.bare ? "bare" : "", `steps ${r.stepsMs.toFixed(0)} of ${r.coreMs.toFixed(0)} ms`);
    for (const s of r.report) console.log(`  ${s.error} m at ${s.away.toFixed(0)} m, ${s.crown}+${s.wood}: cover ${percent(s.cover)} least ${percent(s.least)} | top ${s.top} and outline ${s.outline.toFixed(1)} of ${s.height} px | light ${s.light.map(percent)} (the tree in the same pixels ${s.full.map(percent)})`);
    appendFileSync(out, `${JSON.stringify(r)}\n`);
  }
} finally { await browser.close(); await server.close(); }
