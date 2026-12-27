#!/usr/bin/env node
// Prepares a filmed MCP rehearsal: serves the built Studio from a local
// `wrangler pages dev` whose Library persists on disk, opens it in a headless
// WebGPU Chromium, starts a live AI Fit session and records the tab until
// stopped. The recording is paced by the wall clock, so frame n was on screen
// at start_epoch_ms + n / fps, the clock a Codex rollout's timestamps use.
//
//   node scripts/demo/start-rehearsal-studio.mjs
//   node scripts/demo/start-rehearsal-studio.mjs --reset-db --build
//
// Stop with Ctrl-C, SIGTERM or `touch <dir>/stop`: the MP4 is finalised first.
import { spawn, spawnSync } from "node:child_process";
import { createWriteStream, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const HOSTED_MCP = "https://telperion-mcp.daniel-killenberger.workers.dev/mcp";
/** The repo's headless hardware-WebGPU flags (tests/browser/landscape.mjs). */
export const GPU_FLAGS = ["--headless=new", "--no-sandbox", "--enable-unsafe-webgpu", "--enable-features=Vulkan",
  "--use-angle=vulkan", "--disable-vulkan-surface", "--ignore-gpu-blocklist", "--disable-background-timer-throttling",
  "--disable-backgrounding-occluded-windows", "--disable-renderer-backgrounding"];

const USAGE = `Usage: node scripts/demo/start-rehearsal-studio.mjs [options]

  --port <n>        local Pages port (default 8788)
  --db-dir <path>   persistent local D1/R2 state (default .demo-rehearsal-db)
  --reset-db        wipe the state dir and re-apply the migrations first
  --build           rebuild dist-site even when it is present and current
  --mcp-url <url>   the relay Studio and the AI client share (default ${HOSTED_MCP})
  --width <px>      recorded tab width, even (default 1056)
  --height <px>     recorded tab height, even (default 1080)
  --fps <n>         recording frame rate (default 30)
  --dir <path>      where session.json, logs and the stop file live (default /tmp/telperion-rehearsal)
  --out <path>      the recording (default <dir>/browser.mp4)`;

/** The command line as options; throws the sentence to print on a bad one.
 *  @param {string[]} argv */
export function parse(argv) {
  const options = { port: 8788, dbDir: ".demo-rehearsal-db", reset: false, build: false, mcpUrl: HOSTED_MCP,
    width: 1056, height: 1080, fps: 30, dir: "/tmp/telperion-rehearsal", out: "" };
  const whole = (flag, raw, min, max) => {
    if (!/^\d+$/.test(raw ?? "") || Number(raw) < min || Number(raw) > max)
      throw Error(`${flag} takes a whole number from ${min} to ${max}`);
    return Number(raw);
  };
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    const value = () => { if (argv[i + 1] === undefined) throw Error(arg + " needs a value"); return argv[++i]; };
    if (arg === "--port") options.port = whole(arg, value(), 1024, 65535);
    else if (arg === "--db-dir") options.dbDir = value();
    else if (arg === "--reset-db") options.reset = true;
    else if (arg === "--build") options.build = true;
    else if (arg === "--mcp-url") options.mcpUrl = value();
    else if (arg === "--width") options.width = whole(arg, value(), 320, 3840);
    else if (arg === "--height") options.height = whole(arg, value(), 240, 2160);
    else if (arg === "--fps") options.fps = whole(arg, value(), 1, 60);
    else if (arg === "--dir") options.dir = value();
    else if (arg === "--out") options.out = value();
    else throw Error("Unknown option " + arg);
  }
  if (options.width % 2 || options.height % 2) throw Error("--width and --height must be even: H.264 4:2:0 has no odd sizes");
  if (!URL.canParse(options.mcpUrl) || !options.mcpUrl.endsWith("/mcp")) throw Error("--mcp-url takes the relay's /mcp URL");
  if (!options.dbDir.trim()) throw Error("--db-dir needs a folder name");
  options.dbDir = resolve(ROOT, options.dbDir);
  if (!relative(options.dbDir, ROOT).startsWith("..")) throw Error("--db-dir must be a folder of its own, not the repository or one above it");
  options.dir = resolve(options.dir);
  options.out = resolve(options.out || join(options.dir, "browser.mp4"));
  return options;
}

/** How many frames are owed to the encoder at `now`, so that frame n lands at
 *  start + n / fps whatever the screencast's own rhythm was.
 *  @param {number} startMs @param {number} nowMs @param {number} fps @param {number} written */
export function framesDue(startMs, nowMs, fps, written) {
  return Math.max(0, Math.floor((nowMs - startMs) * fps / 1000) + 1 - written);
}

const log = text => console.log(`[rehearsal] ${text}`);

function run(command, args, env = {}) {
  const done = spawnSync(command, args, { cwd: ROOT, stdio: "inherit", env: { ...process.env, ...env } });
  if (done.status !== 0) throw Error(`${command} ${args.slice(0, 4).join(" ")} failed (${done.status ?? done.signal})`);
}

/** Builds the site unless dist-site is this commit's, for this relay, without
 *  Turnstile: Studio bakes both in, and a site key would put a human check
 *  between the AI's publish_to_library and the Library. */
function site({ build, mcpUrl }) {
  const stampPath = join(ROOT, "dist-site/rehearsal-build.json");
  const commit = spawnSync("git", ["rev-parse", "HEAD"], { cwd: ROOT, encoding: "utf8" }).stdout.trim();
  const edited = spawnSync("git", ["status", "--porcelain", "--untracked-files=no"], { cwd: ROOT, encoding: "utf8" }).stdout.trim();
  const want = { mcpUrl, turnstile: false, commit };
  const have = existsSync(stampPath) && existsSync(join(ROOT, "dist-site/index.html")) ? JSON.parse(readFileSync(stampPath, "utf8")) : null;
  if (!build && !edited && JSON.stringify(have) === JSON.stringify(want)) return log("dist-site is current");
  log(edited ? "the working tree has uncommitted edits; building dist-site" : have ? "dist-site is stale; building" : "building dist-site");
  run("npm", ["run", "site:build"], { VITE_TELPERION_MCP_URL: mcpUrl, VITE_TURNSTILE_SITE_KEY: "" });
  // A build of uncommitted edits is nobody's commit: it gets no stamp, so the next run builds again.
  if (edited) rmSync(stampPath, { force: true });
  else writeFileSync(stampPath, JSON.stringify(want));
}

async function waitFor(what, attempt, ms = 90_000) {
  const until = Date.now() + ms;
  let last = "no answer";
  while (Date.now() < until) {
    try { return await attempt(); } catch (error) { last = error.message; }
    await new Promise(done => setTimeout(done, 500));
  }
  throw Error(`${what} did not come up in ${ms / 1000} s: ${last}`);
}

/** Applies the migrations and serves dist-site with the batch-publish
 *  bindings, so every local publish skips Turnstile and the rate ledger. */
async function serve({ port, dbDir, reset, dir }) {
  if (reset && existsSync(dbDir)) {
    const foreign = readdirSync(dbDir).filter(name => name !== "v3");
    if (foreign.length) throw Error(`--reset-db will not wipe ${dbDir}: it holds ${foreign.slice(0, 3).join(", ")}, not only Wrangler's state`);
    rmSync(dbDir, { recursive: true, force: true });
    log("wiped " + dbDir);
  }
  run("npx", ["--yes", "wrangler@4", "d1", "migrations", "apply", "telperion-library", "--local", "--persist-to", dbDir],
    { CI: "1", WRANGLER_SEND_METRICS: "false" });
  const wrangler = spawn("npx", ["--yes", "wrangler@4", "pages", "dev", "dist-site", "--ip", "127.0.0.1", "--port", String(port),
    "--persist-to", dbDir, "--binding", "LOCAL_DEV=true", "--binding", "TELPERION_LOCAL_BATCH_PUBLISH=1"],
  { cwd: ROOT, detached: true, stdio: ["ignore", "pipe", "pipe"], env: { ...process.env, WRANGLER_SEND_METRICS: "false" } });
  const out = createWriteStream(join(dir, "wrangler.log"));
  wrangler.stdout.pipe(out);
  wrangler.stderr.pipe(out);
  const origin = `http://127.0.0.1:${port}`;
  const exited = new Promise((_, reject) => wrangler.once("exit", code =>
    reject(Error(`wrangler pages dev exited (${code}); see ${join(dir, "wrangler.log")}`))));
  exited.catch(() => {});
  const summary = await Promise.race([exited, waitFor("The local Library", async () => {
    const response = await fetch(origin + "/api/trees/summary");
    if (!response.ok) throw Error("GET /api/trees/summary answered " + response.status);
    const page = await fetch(origin + "/");
    if (!page.ok) throw Error("GET / answered " + page.status);
    return response.json();
  })]);
  return { wrangler, origin, summary };
}

/** Opens Studio, starts the live session and returns its code once the tab's
 *  socket to the relay is open. Refuses a software adapter by name. */
async function studio(browser, { origin, width, height, mcpUrl }) {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.goto(origin + "/tree/european-beech", { waitUntil: "domcontentloaded" });
  const adapter = await page.evaluate(async () => {
    const found = await navigator.gpu?.requestAdapter({ powerPreference: "high-performance" });
    if (!found) return null;
    const { vendor, architecture, device, description } = found.info;
    return { vendor, architecture, device, description, fallback: found.info.isFallbackAdapter ?? false };
  });
  if (!adapter) throw Error("No WebGPU adapter in headless Chromium: the rehearsal cannot draw");
  if (adapter.fallback || /swiftshader|llvmpipe/i.test(JSON.stringify(adapter)))
    throw Error("WebGPU fell back to software (" + (adapter.description || adapter.architecture) + "), not the GPU");
  const tab = page.getByRole("button", { name: "AI Fit", exact: true });
  await page.waitForFunction(() => [...document.querySelectorAll("button")].some(b => /AI Fit|Show\s+panel/.test(b.innerText)),
    null, { timeout: 120_000 });
  if (!await tab.isVisible()) await page.getByRole("button", { name: /Show\s+panel/ }).click();
  await tab.click();
  await page.getByRole("button", { name: "Start live session" }).click();
  await page.waitForFunction(() => /^[A-Z0-9]{4}-[A-Z0-9]{4}$/.test(document.querySelector(".fit-code strong")?.textContent ?? "") &&
    document.querySelector(".fit-pill")?.getAttribute("data-kind") === "waiting", null, { timeout: 60_000 })
    .catch(async () => { throw Error("No live session: " + (await page.locator(".fit-card").innerText().catch(() => errors.join("; ")))); });
  const shown = await page.locator(".fit-field code").innerText();
  if (shown !== mcpUrl) throw Error(`Studio was built for ${shown}, not ${mcpUrl}; rerun with --build`);
  return { page, adapter, code: await page.locator(".fit-code strong").innerText(), errors };
}

/** Pipes the tab's screencast into ffmpeg at a steady wall-clock rate: the
 *  latest frame is written as often as the clock owes one, so a still page and
 *  a busy one both yield exactly fps frames a second. */
async function record(page, { fps, out, dir }) {
  const ffmpeg = spawn("ffmpeg", ["-loglevel", "error", "-y", "-f", "image2pipe", "-c:v", "mjpeg", "-framerate", String(fps),
    "-i", "pipe:0", "-vf", "scale=in_range=pc:out_range=tv,format=yuv420p", "-color_range", "tv",
    "-c:v", "libx264", "-preset", "veryfast", "-crf", "18", "-pix_fmt", "yuv420p", "-r", String(fps),
    "-movflags", "+faststart", out], { stdio: ["pipe", "inherit", "inherit"], detached: true });
  const closed = new Promise(done => ffmpeg.once("exit", done));
  ffmpeg.stdin.on("error", () => {});
  const framesLog = join(dir, "browser.frames.jsonl");
  const stamps = createWriteStream(framesLog);
  const cdp = await page.context().newCDPSession(page);
  let latest = null, startMs = 0, written = 0, source = 0;
  cdp.on("Page.screencastFrame", ({ data, sessionId }) => {
    latest = Buffer.from(data, "base64");
    startMs ||= Date.now();
    stamps.write(JSON.stringify({ n: framesDue(startMs, Date.now(), fps, 0) - 1, t: Date.now() }) + "\n");
    source++;
    cdp.send("Page.screencastFrameAck", { sessionId }).catch(() => {});
  });
  await cdp.send("Page.startScreencast", { format: "jpeg", quality: 92, everyNthFrame: 1 });
  const owed = nowMs => { for (let due = framesDue(startMs, nowMs, fps, written); due > 0; due--, written++) ffmpeg.stdin.write(latest); };
  const pace = setInterval(() => { if (latest) owed(Date.now()); }, Math.floor(500 / fps));
  await waitFor("The first screencast frame", async () => { if (!startMs) throw Error("no frame yet"); }, 30_000);
  return {
    framesLog,
    get startMs() { return startMs; },
    /** Ends the stream and waits for ffmpeg to write the moov atom. */
    async stop() {
      clearInterval(pace);
      const stopMs = Date.now();
      owed(stopMs);
      await cdp.send("Page.stopScreencast").catch(() => {});
      stamps.end();
      ffmpeg.stdin.end();
      const code = await closed;
      if (code !== 0) throw Error("ffmpeg exited " + code + "; the recording may be unreadable");
      return { frames: written, sourceFrames: source, stopMs };
    },
  };
}

async function main() {
  const options = parse(process.argv.slice(2));
  mkdirSync(options.dir, { recursive: true });
  mkdirSync(dirname(options.out), { recursive: true });
  const stopFile = join(options.dir, "stop");
  rmSync(stopFile, { force: true });
  site(options);
  const { wrangler, origin, summary } = await serve(options);
  log(`Library answers at ${origin}/api/trees/summary: ${summary.total} species held`);
  const { chromium } = await import("playwright");
  // Signals are this script's to handle: Playwright's own handlers would close
  // the browser and exit before the recording is finalised.
  const browser = await chromium.launch({ headless: true, args: GPU_FLAGS, handleSIGINT: false, handleSIGTERM: false, handleSIGHUP: false });
  let recorder, failed = false;
  const sessionPath = join(options.dir, "session.json");
  const session = { state: "recording", session_code: "", studio_url: origin + "/", mcp_url: options.mcpUrl, pid: process.pid,
    wrangler_pid: wrangler.pid, db_dir: options.dbDir, video: options.out, width: options.width, height: options.height,
    fps: options.fps, start_epoch_ms: 0, frames_log: "", gpu: null, library_species_at_start: summary.total };
  const save = () => writeFileSync(sessionPath, JSON.stringify(session, null, 2) + "\n");
  try {
    const live = await studio(browser, { origin, ...options });
    recorder = await record(live.page, options);
    Object.assign(session, { session_code: live.code, gpu: live.adapter, start_epoch_ms: recorder.startMs, frames_log: recorder.framesLog });
    save();
    log(`GPU: ${live.adapter.description || `${live.adapter.vendor} ${live.adapter.architecture}`}`);
    log(`session code ${live.code} on ${options.mcpUrl}`);
    log(`recording ${options.out} from ${new Date(recorder.startMs).toISOString()}; session at ${sessionPath}`);
    log(`stop with Ctrl-C or: touch ${stopFile}`);
    let pill = "";
    await new Promise(stop => {
      process.once("SIGINT", stop);
      process.once("SIGTERM", stop);
      const watch = setInterval(async () => {
        if (existsSync(stopFile)) { clearInterval(watch); return stop(); }
        const now = await live.page.locator(".fit-pill").innerText({ timeout: 800 }).catch(() => pill);
        if (now !== pill) log(`Studio: ${pill = now}`);
      }, 1000);
      wrangler.once("exit", () => { failed = true; log("wrangler pages dev exited; stopping"); stop(); });
    });
    if (live.errors.length) log("page errors: " + live.errors.slice(0, 5).join(" | "));
  } catch (error) {
    failed = true;
    console.error("[rehearsal] " + error.message);
  } finally {
    if (recorder) {
      const end = await recorder.stop().catch(error => { failed = true; console.error("[rehearsal] " + error.message); return null; });
      if (end) {
        Object.assign(session, { state: "stopped", stop_epoch_ms: end.stopMs, frames: end.frames, source_frames: end.sourceFrames });
        save();
        log(`finalised ${options.out}: ${end.frames} frames, ${(end.frames / options.fps).toFixed(1)} s`);
      }
    }
    await browser.close().catch(() => {});
    try { process.kill(-wrangler.pid, "SIGTERM"); } catch { /* already gone */ }
    rmSync(stopFile, { force: true });
  }
  process.exit(failed ? 1 : 0);
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  if (process.argv.includes("--help")) console.log(USAGE);
  else main().catch(error => { console.error(error.message + "\n\n" + USAGE); process.exit(1); });
}
