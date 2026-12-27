// How long the Studio takes to open a tree, stage by stage, on one or more
// built sites taken in turns (`npm run site:build` writes `dist-site`).
//
//   node scripts/open-times.mjs [options] name=dist-site[:query] ...
//     --trees norway-spruce,yoshino-cherry   which trees
//     --cases open,switch                    a fresh page, a click in an open one
//     --runs 5                               kept runs; one more primes the caches
//     --out rows.jsonl                       where each load's raw row goes
//     --prime 0                              no priming run: with an emptied driver
//                                            cache, this measures a first visit
//
// `:query` opens a tree by `/?species=`, as sites up to 0.5.0 did. Build an old
// site in a checkout with its own installed packages: linked `node_modules` lead
// back to today's renderer, and both sites then measure the same code. The driver
// keeps its compiled programs outside the browser's profile: on Linux NVIDIA's
// cache is given a folder per site, on a Mac Metal keeps one for the test browser.
// The stages, in ms from the page's start or the click:
//   programs  asked for before the picture, and when the last of them was ready
//   growth    from the first request the growth worker got to its last answer
//   upload    the main thread's own time for the grown tree
//   picture   the first canvas frame with the tree in it, done on the device
//   settled   the last frame done, with none after it for 800 ms
import { createServer } from "node:http";
import { appendFileSync, existsSync, mkdirSync, readFileSync } from "node:fs";
import { extname, join } from "node:path";
import os from "node:os";
import { parseArgs } from "node:util";
import { chromium } from "playwright";

const { values, positionals } = parseArgs({ allowPositionals: true, options: {
  trees: { type: "string", default: "norway-spruce" }, cases: { type: "string", default: "open,switch" },
  runs: { type: "string", default: "5" }, prime: { type: "string", default: "1" }, out: { type: "string" },
} });
const hook = readFileSync(new URL("open-times/hook.js", import.meta.url), "utf8");
const TYPES = { ".js": "text/javascript", ".css": "text/css", ".html": "text/html", ".wasm": "application/wasm", ".svg": "image/svg+xml", ".json": "application/json" };

function serve(root) {
  const server = createServer((request, response) => {
    const path = decodeURIComponent(new URL(request.url, "http://x").pathname);
    const file = join(root, extname(path) ? path : "index.html");
    if (path.startsWith("/api") || path.includes("..") || !existsSync(file)) { response.statusCode = 404; response.end(); return; }
    response.setHeader("content-type", TYPES[extname(file)] ?? "application/octet-stream");
    const body = readFileSync(file);
    response.end(/worker.*\.js$/.test(file) ? `${hook}\n${body}` : body);
  });
  return new Promise((resolve) => server.listen(0, "127.0.0.1", () => resolve(server)));
}

async function launch(site) {
  const args = ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--disable-background-timer-throttling"];
  const env = { ...process.env };
  const linux = process.platform === "linux";
  if (linux) {
    env.DISPLAY ||= ":0";
    args.push("--no-sandbox", "--enable-features=Vulkan", "--use-angle=vulkan", "--disable-vulkan-surface");
    const cache = join(os.tmpdir(), "telperion-open-times", site.name);
    mkdirSync(cache, { recursive: true });
    Object.assign(env, { __GL_SHADER_DISK_CACHE: "1", __GL_SHADER_DISK_CACHE_PATH: cache, __GL_SHADER_DISK_CACHE_SKIP_CLEANUP: "1" });
  }
  // On a Mac only the whole browser is given an adapter, on Linux with NVIDIA
  // only the headless shell Playwright takes by default.
  return chromium.launch({ channel: linux ? undefined : "chromium", headless: true, args, env });
}

// The tree's foliage is counted, nothing is in progress and the device has been idle for 800 ms.
// A page that says it cannot draw never gets there: its own words end the wait.
const settled = ({ since, before }) => {
  const refused = document.querySelector(".gpu-help");
  if (refused) throw Error(["h1", "pre"].map((part) => refused.querySelector(part)?.textContent).join(": ").replace(/\s+/g, " "));
  const { notes, frames } = window.__open;
  const note = notes.at(-1), last = frames.at(-1);
  if (!last || !note || note.busy || !/foliage/.test(note.note) || last.sub < since || note.note === before) return false;
  return frames.every((f) => f.done !== null) && performance.timeOrigin + performance.now() - last.done > 800;
};

async function load(site, tree, kind) {
  const browser = await launch(site);
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 });
    await page.addInitScript(hook);
    const at = kind === "switch" ? "/tree/european-beech" : site.query ? `/?species=${tree}` : `/tree/${tree}`;
    const wait = (asked) => page.waitForFunction(settled, asked, { timeout: 180_000, polling: 50 });
    await page.goto(`http://127.0.0.1:${site.port}${at}`, { waitUntil: "commit" });
    await wait({ since: 0, before: null });
    let since = await page.evaluate(() => performance.timeOrigin);
    if (kind === "switch") {
      await page.waitForTimeout(3000);
      const before = await page.evaluate(() => window.__open.notes.at(-1).note);
      since = await page.evaluate((words) => {
        const card = [...document.querySelectorAll(".cards button")]
          .find((button) => words.every((word) => button.getAttribute("aria-label").toLowerCase().includes(word)));
        const clicked = performance.timeOrigin + performance.now();
        card.click();
        return clicked;
      }, tree.split("-").slice(-2));
      await wait({ since, before });
    }
    return { since, ...await page.evaluate(() => window.__open) };
  } finally {
    await browser.close();
  }
}

function stages({ since, events, frames, notes }) {
  const seen = events.filter((e) => e.s >= since - 5);
  const from = (e) => e.s - since, to = (e) => e.e - since;
  const growing = (e) => /growth-worker/.test(e.name);
  const posts = seen.filter((e) => growing(e) && e.name.startsWith("post"));
  const replies = seen.filter((e) => growing(e) && e.name.startsWith("reply"));
  // 0.5.0 grew and uploaded in one call on the page's thread.
  const put = seen.filter((e) => /^call webrenderer_(submit|setTree|set_tree)/.test(e.name));
  const drawn = frames.filter((f) => f.canvas && put.length && f.sub >= put[0].s && f.done).map((f) => f.done - since);
  const picture = Math.min(...drawn);
  const programs = seen.filter((e) => e.name.startsWith("program") && from(e) < picture);
  return {
    device: Math.max(0, ...seen.filter((e) => e.name === "device").map(to)),
    programs: programs.length,
    ready: Math.max(0, ...programs.map(to)),
    grow: posts.length ? from(posts[0]) : from(put[0]),
    grown: replies.length ? to(replies.at(-1)) : to(put.at(-1)),
    upload: posts.length ? put.reduce((sum, e) => sum + e.e - e.s, 0) : 0,
    picture,
    settled: Math.max(...frames.filter((f) => f.sub >= since).map((f) => f.done - since)),
    foliage: Number(notes.at(-1).note.split(" ")[0].replaceAll(",", "")),
  };
}

const median = (list) => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)];
const sites = await Promise.all(positionals.map(async (spec) => {
  const [name, rest] = spec.split("=");
  const query = rest.endsWith(":query");
  const server = await serve(query ? rest.slice(0, -6) : rest);
  return { name, query, server, port: server.address().port };
}));
const kept = new Map();
const KEYS = ["device", "programs", "ready", "grow", "grown", "upload", "picture", "settled", "foliage"];
const line = (row) => KEYS.map((key) => String(Math.round(row[key])).padStart(9)).join("");
console.log("tree, case, site, run, load".padEnd(48) + KEYS.map((key) => key.padStart(9)).join(""));
for (let run = 1 - Number(values.prime); run <= Number(values.runs); run += 1) {
  for (const tree of values.trees.split(",")) for (const kind of values.cases.split(",")) for (const site of sites) {
    const about = { site: site.name, tree, kind, run, load: Number(os.loadavg()[0].toFixed(1)) };
    const label = `${tree} ${kind} ${site.name} ${run} ${about.load}`.padEnd(48);
    try {
      const raw = await load(site, tree, kind);
      const row = stages(raw);
      if (values.out) appendFileSync(values.out, JSON.stringify({ ...about, stages: row, ...raw }) + "\n");
      if (run > 0) kept.set(`${tree} ${kind} ${site.name}`, [...kept.get(`${tree} ${kind} ${site.name}`) ?? [], row]);
      console.log(label + line(row));
    } catch (error) {
      process.exitCode = 1;
      console.log(`${label} failed: ${String(error).split("\n")[0]}`);
    }
  }
}
console.log("\nmedians");
for (const [label, rows] of kept) {
  console.log(`${label} (${rows.length})`.padEnd(48) + line(Object.fromEntries(KEYS.map((key) => [key, median(rows.map((row) => row[key]))]))));
}
for (const site of sites) { site.server.closeAllConnections(); site.server.close(); }
