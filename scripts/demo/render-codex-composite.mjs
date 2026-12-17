#!/usr/bin/env node
// Composites a filmed rehearsal: a Codex rollout replayed as a terminal on the
// left (864 px), the Studio recording on the right (1056 px), both on the one
// wall clock, as a 1920×1080 H.264 MP4 at 30 fps.
//
//   node scripts/demo/render-codex-composite.mjs \
//     --rollout ~/.codex/sessions/2026/12/16/rollout-….jsonl \
//     --browser /tmp/telperion-rehearsal/browser.mp4 \
//     --session /tmp/telperion-rehearsal/session.json --out ~/Videos/rehearsal.mp4
//
// The terminal is drawn by a headless Chromium, one PNG per frame that differs
// from the last; ffmpeg cuts the recording to the same seconds and joins them.
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { parseRollout, parseSpeedMap, timeline } from "./rollout.mjs";
import { PAGE, toBlocks } from "./terminal-view.mjs";

const FPS = 30, LEFT = 864, RIGHT = 1056, HEIGHT = 1080;

const USAGE = `Usage: node scripts/demo/render-codex-composite.mjs --rollout <jsonl> --browser <mp4> --session <json> --out <mp4> [options]

  --speed-map <map>  speeds over the session clock, seconds from the composite's start,
                     e.g. 0-120:1x,120-900:8x,900-:1x (1x where unnamed)
  --align <how>      wall (default): both on their recorded clocks;
                     start: the rollout's first event on the recording's first frame
  --start <s>        skip this many session seconds first (default 0)
  --duration <s>     stop after this many session seconds (default: to the end)
  --show-full-prompt show each prompt whole, harness instructions included
                     (default: its heading and first paragraph, without them)`;

/** The command line as options; throws the sentence to print on a bad one.
 *  @param {string[]} argv */
export function parse(argv) {
  const options = { rollout: "", browser: "", session: "", out: "", speedMap: [], align: "wall", start: 0, duration: Infinity, fullPrompt: false };
  const seconds = (flag, raw) => {
    if (!/^\d+(\.\d+)?$/.test(raw)) throw Error(flag + " takes seconds");
    return Number(raw);
  };
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    const value = () => { if (argv[i + 1] === undefined) throw Error(arg + " needs a value"); return argv[++i]; };
    if (arg === "--rollout") options.rollout = resolve(value());
    else if (arg === "--browser") options.browser = resolve(value());
    else if (arg === "--session") options.session = resolve(value());
    else if (arg === "--out") options.out = resolve(value());
    else if (arg === "--speed-map") options.speedMap = parseSpeedMap(value());
    else if (arg === "--align") options.align = value();
    else if (arg === "--show-full-prompt") options.fullPrompt = true;
    else if (arg === "--start") options.start = seconds(arg, value());
    else if (arg === "--duration") options.duration = seconds(arg, value());
    else throw Error("Unknown option " + arg);
  }
  for (const key of ["rollout", "browser", "session", "out"]) if (!options[key]) throw Error(`--${key} is required`);
  if (!["wall", "start"].includes(options.align)) throw Error("--align takes wall or start");
  if (options.duration <= 0) throw Error("--duration must be above 0");
  return options;
}

/** The stretch of wall clock the composite covers, and how far the rollout's
 *  clock is moved to meet the recording's.
 *  @param {{ startMs: number, endMs: number }} rollout
 *  @param {{ start_epoch_ms: number, stop_epoch_ms?: number, frames?: number, fps?: number }} session
 *  @param {{ align: string, start: number, duration: number }} options */
export function span(rollout, session, { align, start, duration }) {
  const recordedEnd = session.frames ? session.start_epoch_ms + session.frames / (session.fps ?? FPS) * 1000
    : session.stop_epoch_ms ?? session.start_epoch_ms;
  const shift = align === "start" ? session.start_epoch_ms - rollout.startMs : 0;
  const shared = Math.max(rollout.startMs + shift, session.start_epoch_ms);
  const from = shared + start * 1000;
  // The last block stays up for three seconds, where the recording has them.
  const to = Math.min(rollout.endMs + shift + 3000, recordedEnd, from + duration * 1000);
  const iso = ms => new Date(ms).toISOString();
  if (!(Math.min(rollout.endMs + shift, recordedEnd) > shared) || !(to > from)) throw Error(`The rollout (${iso(rollout.startMs)} to ${iso(rollout.endMs)}) and the recording ` +
    `(${iso(session.start_epoch_ms)} to ${iso(recordedEnd)}) share no time${start ? " after --start" : ""}; ` +
    "check the pair, or line their starts up with --align start");
  return { from, to, shift };
}

/** ffmpeg's arguments: the terminal's PNGs on stdin, the recording opened once
 *  per speed stretch at that stretch's second, joined side by side. */
export function ffmpegArgs({ browser, out }, pieces, videoOffset) {
  const inputs = pieces.flatMap(piece =>
    ["-ss", (videoOffset + piece.from).toFixed(3), "-t", (piece.to - piece.from).toFixed(3), "-i", browser]);
  const sped = pieces.map((piece, i) => `[${i + 1}:v]setpts=(PTS-STARTPTS)/${piece.speed},fps=${FPS}[p${i}]`);
  const joined = pieces.map((_, i) => `[p${i}]`).join("") + `concat=n=${pieces.length}:v=1:a=0[cut]`;
  const fitted = `[cut]scale=${RIGHT}:${HEIGHT}:force_original_aspect_ratio=decrease:out_range=tv,` +
    `pad=${RIGHT}:${HEIGHT}:(ow-iw)/2:(oh-ih)/2:color=0x0a0d12,setsar=1,tpad=stop_mode=clone:stop_duration=30[right]`;
  const graph = [...sped, joined, fitted, `[0:v]setsar=1[left]`, `[left][right]hstack=inputs=2:shortest=1,format=yuv420p[v]`].join(";");
  return ["-loglevel", "error", "-y", "-f", "image2pipe", "-c:v", "png", "-framerate", String(FPS), "-i", "pipe:0", ...inputs,
    "-filter_complex", graph, "-map", "[v]", "-c:v", "libx264", "-preset", "medium", "-crf", "18", "-pix_fmt", "yuv420p",
    "-color_range", "tv", "-r", String(FPS), "-movflags", "+faststart", out];
}

async function main() {
  const options = parse(process.argv.slice(2));
  const rollout = parseRollout(readFileSync(options.rollout, "utf8"), options);
  if (!rollout.events.length) throw Error("No events in " + options.rollout + ": is it a Codex rollout?");
  const session = JSON.parse(readFileSync(options.session, "utf8"));
  if (!Number.isFinite(session.start_epoch_ms)) throw Error(options.session + " has no start_epoch_ms");
  const { from, to, shift } = span(rollout, session, options);
  const plan = timeline(options.speedMap, (to - from) / 1000);
  const frames = Math.ceil(plan.duration * FPS);
  const blocks = toBlocks(rollout.events).map(block => ({ ...block, t: block.t + shift, ...(block.end !== undefined && { end: block.end + shift }) }));
  console.log(`[composite] ${rollout.model}: ${rollout.events.length} events, ${blocks.length} blocks; ` +
    `${((to - from) / 1000).toFixed(1)} s of session as ${plan.duration.toFixed(1)} s of video (${frames} frames)`);

  mkdirSync(dirname(options.out), { recursive: true });
  const ffmpeg = spawn("ffmpeg", ffmpegArgs(options, plan.pieces, (from - session.start_epoch_ms) / 1000),
    { stdio: ["pipe", "inherit", "inherit"] });
  const closed = new Promise(done => ffmpeg.once("exit", done));
  let broken = null;
  ffmpeg.stdin.on("error", error => { broken = error; });

  const { chromium } = await import("playwright");
  const browser = await chromium.launch({ headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: LEFT, height: HEIGHT }, deviceScaleFactor: 1 });
    await page.setContent(PAGE);
    await page.evaluate(() => document.fonts.ready);
    await page.evaluate(state => window.setup(state), { blocks, t0: rollout.startMs + shift,
      tokens: rollout.tokens.map(sample => ({ t: sample.t + shift, total: sample.total })),
      title: ["codex", rollout.model, ...(rollout.server ? [rollout.server + "-mcp"] : [])] });
    const cdp = await page.context().newCDPSession(page);
    let key = "", png = Buffer.alloc(0), drawn = 0;
    const began = Date.now();
    for (let n = 0; n < frames && !broken; n++) {
      const second = n / FPS;
      const next = await page.evaluate(([ms, speed]) => window.renderAt(ms, speed), [from + plan.sessionAt(second) * 1000, plan.speedAt(second)]);
      if (next !== key) {
        png = Buffer.from((await cdp.send("Page.captureScreenshot", { format: "png", optimizeForSpeed: true })).data, "base64");
        key = next;
        drawn++;
      }
      if (!ffmpeg.stdin.write(png)) await new Promise(done => ffmpeg.stdin.once("drain", done));
      if (n && n % 900 === 0) console.log(`[composite] ${n}/${frames} frames, ${((Date.now() - began) / 1000).toFixed(0)} s`);
    }
    console.log(`[composite] drew ${drawn} distinct terminal frames of ${frames}`);
  } finally {
    await browser.close().catch(() => {});
    ffmpeg.stdin.end();
  }
  const code = await closed;
  if (code !== 0 || broken) throw Error(`ffmpeg failed (${code ?? broken.message}); ${options.out} is not a finished video`);
  console.log("[composite] wrote " + options.out);
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  if (process.argv.includes("--help")) console.log(USAGE);
  else main().catch(error => { console.error(error.message + "\n\n" + USAGE); process.exit(1); });
}
