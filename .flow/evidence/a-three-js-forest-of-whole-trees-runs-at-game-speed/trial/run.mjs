// node run.mjs <webgl|webgpu> <out.jsonl> '<json array of [fn, options, still.png?]>'
// Serves the repository and runs the calls in one headless Chromium on the card, load and card use beside each row.
import { appendFileSync, writeFileSync } from "node:fs";
import { execSync } from "node:child_process";
import { loadavg } from "node:os";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import { chromium } from "playwright";

const [api, out, calls] = process.argv.slice(2);
const root = fileURLToPath(new URL("../../../../", import.meta.url)), here = fileURLToPath(new URL("./", import.meta.url));
const server = await createServer({
  configFile: false, root, logLevel: "error", optimizeDeps: { noDiscovery: true },
  resolve: { alias: [{ find: /^telperion$/, replacement: `${root}dist/telperion.js` }, { find: /^telperion\/three$/, replacement: `${root}dist/three.js` }] },
  server: { host: "127.0.0.1", port: 0, hmr: false, watch: null, fs: { strict: false } },
});
await server.listen();
const card = () => execSync("nvidia-smi --query-gpu=utilization.gpu,memory.used,clocks.gr --format=csv,noheader").toString().trim();
const before = card();
const browser = await chromium.launch({
  headless: true,
  args: ["--headless=new", "--no-sandbox", "--enable-unsafe-webgpu", "--enable-features=Vulkan", "--use-angle=vulkan", "--disable-vulkan-surface", "--ignore-gpu-blocklist", "--disable-background-timer-throttling", "--disable-renderer-backgrounding"],
});
try {
  const page = await browser.newPage({ viewport: { width: 2560, height: 1440 } });
  page.on("pageerror", e => console.log("PAGEERROR", e.message));
  page.on("console", m => { if (!m.text().includes("ReadPixels") && ["error", "warning"].includes(m.type())) console.log(m.type(), m.text().slice(0, 300)); });
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/${here.slice(root.length)}index.html?api=${api}`);
  await page.waitForFunction(() => window.ready, null, { timeout: 60000 });
  console.log(await page.evaluate(() => trial.start()), "| card before:", before, "| load:", loadavg()[0].toFixed(1));
  for (const [fn, options, still] of JSON.parse(calls)) {
    const result = await page.evaluate(([f, o]) => trial[f](o).catch(e => ({ failed: String(e.stack ?? e) })), [fn, options]);
    for (const row of Array.isArray(result) ? result : result.rows ?? [result]) {
      console.log(JSON.stringify(row));
      appendFileSync(out, `${JSON.stringify({ fn, ...row, load: +loadavg()[0].toFixed(1), before })}\n`);
    }
    if (result.grow) console.log("grow", result.grow, "adapt", result.adapt);
    if (still) writeFileSync(still, Buffer.from((await page.evaluate(() => trial.still())).split(",")[1], "base64"));
  }
} finally { await browser.close(); await server.close(); }
