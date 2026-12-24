// node steps.mjs <out.jsonl> '<json array>': the steps' pictures on the graphics card. A call is
// measure()'s options (tests/browser/three-steps.page.mjs), or with a name
// stills()'s, or shoots()'s or walk()'s where `kind` says so, saved as <name>.png or <name>/ beside.
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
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
const browser = await chromium.launch({ headless: true, args: process.env.SOFT ? ["--headless=new", "--no-sandbox", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] : ["--headless=new", "--no-sandbox", "--enable-features=Vulkan", "--use-angle=vulkan", "--disable-vulkan-surface", "--ignore-gpu-blocklist"] });
const percent = v => (100 * v).toFixed(1);
try {
  const page = await browser.newPage(), url = `http://127.0.0.1:${server.httpServer.address().port}/`;
  page.on("pageerror", e => console.log("PAGEERROR", e.message));
  page.on("console", m => { if (!m.text().includes("ReadPixels") && ["error", "warning"].includes(m.type())) console.log(m.type(), m.text().slice(0, 300)); });
  await page.route(url, r => r.fulfill({ contentType: "text/html", body: "<!doctype html><body></body>" }));
  await page.exposeFunction("keep", (name, f, data) => writeFileSync(resolve(dirname(out), "s", name, `${String(f).padStart(4, "0")}.jpg`), Buffer.from(data, "base64")));
  await page.goto(url);
  for (const call of JSON.parse(calls)) {
    await page.evaluate(v => { globalThis.noRound = v; }, call.noRound);
    const kind = call.kind ?? (call.name ? "stills" : "measure");
    if (kind === "walk") {
      const to = resolve(dirname(out), "s", call.name);
      mkdirSync(to, { recursive: true });
      const r = await page.evaluate(async ([from, c]) => (await import(from)).walk(c, async (f, blob) => {
        const bytes = new Uint8Array(await blob.arrayBuffer());
        let text = "";
        for (let i = 0; i < bytes.length; i += 8192) text += String.fromCharCode(...bytes.subarray(i, i + 8192));
        await window.keep(c.name, f, btoa(text));
      }), [pages.stills, call]);
      console.log(call.name, `${r.height.toFixed(1)} m`);
      for (const c of r.changes) console.log(`  ${c.away.toFixed(1)} m, ${c.from} to ${c.to}: mean change ${c.meanChange.toFixed(1)} of 255, brightness ${percent(c.brighter)}`);
      continue;
    }
    const r = await page.evaluate(async ([from, name, c]) => (await import(from))[name](c), [pages[call.name ? "stills" : "measure"], kind, call]);
    if (call.name) {
      writeFileSync(resolve(dirname(out), "s", `${call.name}.png`), Buffer.from(r.png.split(",")[1], "base64"));
      r.rows.forEach(row => console.log(call.name, JSON.stringify(row)));
      continue;
    }
    console.log(r.presetId, r.age, r.bare ? "bare" : "", `steps ${r.stepsMs.toFixed(0)} of ${r.coreMs.toFixed(0)} ms`);
    for (const s of r.report) console.log(`  ${s.error} m at ${s.away.toFixed(0)} m, ${s.crown}+${s.wood}: cover ${percent(s.cover)} least ${percent(s.least)} | top ${s.top} and outline ${s.outline.toFixed(1)} of ${s.height} px | light ${s.light.map(percent)} (the tree in the same pixels ${s.full.map(percent)})`);
    appendFileSync(out, `${JSON.stringify(r)}\n`);
  }
} finally { await browser.close(); await server.close(); }
