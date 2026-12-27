#!/usr/bin/env node
// Publishes a rehearsed batch of species into a Studio Library, one at a
// time and at a chosen pace, through the Library's own POST /api/trees.
//
//   node scripts/mcp-seed-library.mjs rehearsal/ --delay-ms 120
//   node scripts/mcp-seed-library.mjs --synthetic 500 --delay-ms 0
//   node scripts/mcp-seed-library.mjs --reset-local
//
// The server decides who may batch: a local `wrangler pages dev` started with
// LOCAL_DEV=true and TELPERION_LOCAL_BATCH_PUBLISH=1, or the admin token in
// TELPERION_ADMIN_TOKEN. Every tree still passes the Library's validation.
// Needs `npm run build` (the package draws the portraits) and Node 22.18+.
import { readdir, readFile, stat, writeFile } from "node:fs/promises";
import { basename, extname, join } from "node:path";
import { pathToFileURL } from "node:url";
import { CATALOGUE } from "../src/browser/presets.generated.ts";
import { CORE_VERSION, PARAMETERS, PARAMETERS_REVISION } from "../src/browser/parameters.generated.ts";

const USAGE = `Usage: node scripts/mcp-seed-library.mjs [files or folders…] [options]

  <file>.json         a submission, a Library row, or a bare family (a tune iteration's family.json)
  <file>.values       rows in the preset value grammar, applied over --base
  <file>.webp         beside either: its portrait; drawn and saved there when missing

  --url <origin>      the Library to publish into (default http://localhost:8788)
  --delay-ms <n>      pause between publishes, 0 to 60000 (default 0)
  --synthetic <n>     also publish n blends of the built-in species, a stress set
  --reset-local       first empty the Library's community trees; loopback only
  --include-official  with --reset-local, remove the seeded official trees too
  --base <preset>     the preset a .values file's rows are applied over (default ordinary)
  --author <name>     for files that name no author (default Telperion)
  --licence <name>    for files that name no licence (default CC0)

  TELPERION_ADMIN_TOKEN, when set, is sent as the bearer token.`;

const LOOPBACK = ["localhost", "127.0.0.1", "[::1]"];
const rows = new Map(PARAMETERS.map(row => [row.path, row]));

/** The command line as options; throws the sentence to print on a bad one. */
export function parse(argv) {
  const options = { paths: [], url: "http://localhost:8788", delayMs: 0, synthetic: 0, reset: false,
    official: false, base: "ordinary", author: "Telperion", licence: "CC0" };
  const whole = (flag, raw, max) => {
    if (!/^\d+$/.test(raw ?? "") || Number(raw) > max) throw Error(`${flag} takes a whole number from 0 to ${max}`);
    return Number(raw);
  };
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    const value = () => { if (argv[i + 1] === undefined) throw Error(arg + " needs a value"); return argv[++i]; };
    if (arg === "--url") options.url = value();
    else if (arg === "--delay-ms") options.delayMs = whole(arg, value(), 60000);
    else if (arg === "--synthetic") options.synthetic = whole(arg, value(), 10000);
    else if (arg === "--reset-local") options.reset = true;
    else if (arg === "--include-official") options.official = true;
    else if (arg === "--base") options.base = value();
    else if (arg === "--author") options.author = value();
    else if (arg === "--licence") options.licence = value();
    else if (arg.startsWith("-")) throw Error("Unknown option " + arg);
    else options.paths.push(arg);
  }
  const target = new URL(options.url);
  if (!/^https?:$/.test(target.protocol)) throw Error("--url takes an http(s) origin");
  options.local = LOOPBACK.includes(target.hostname);
  if (options.reset && !options.local) throw Error("--reset-local only empties a Library on localhost");
  if (options.official && !options.reset) throw Error("--include-official goes with --reset-local");
  if (!CATALOGUE.some(tree => tree.id === options.base)) throw Error("Unknown --base preset " + options.base);
  return options;
}

function write(family, path, value) {
  const keys = path.slice(1).split("/");
  const key = keys.pop();
  let node = family;
  for (const part of keys) node = node[part] ??= {};
  node[key] = value;
}

/** A value file's rows over a preset's family. The Library checks the result's bounds. */
export function parseValues(text, base) {
  const family = structuredClone(base);
  for (const [n, raw] of text.split("\n").entries()) {
    const line = raw.replace(/#.*/, "").trim();
    if (!line) continue;
    const [, path, word] = /^(\/\S+)\s*=\s*(\S+)$/.exec(line) ?? [];
    const value = word === "true" ? true : word === "false" ? false : Number(word);
    if (!rows.has(path) || Number.isNaN(value)) throw Error(`line ${n + 1}: expected "/row = value", got "${line}"`);
    write(family, path, value);
  }
  return family;
}

const titled = file => basename(file, extname(file)).replace(/[-_]+/g, " ").replace(/^./, c => c.toUpperCase());

/** One file as the Library's submission, its names filled from the file's name and the options.
 *  `open` is the package's: it brings an older tree up to date, or throws why it cannot. */
export function entry(file, text, options, open) {
  const base = CATALOGUE.find(tree => tree.id === options.base).family;
  const read = file.endsWith(".values") ? { family: parseValues(text, base) } : JSON.parse(text);
  const bare = read.family === undefined && read.family_json === undefined;
  const family = open(read);
  const named = bare ? {} : read;
  return {
    common_name: named.common_name ?? titled(file), scientific_name: named.scientific_name ?? "",
    tags: named.tags ?? (named.tags_json ? JSON.parse(named.tags_json) : []),
    author: named.author ?? options.author, licence: named.licence ?? options.licence, summary: named.summary ?? "",
    family, seed: family.skeleton.seed, age: family.age,
    core_version: CORE_VERSION, params_revision: PARAMETERS_REVISION, metrics: { buildMs: 0 },
    provenance: named.provenance ?? named.provenance_json ?? { sources: [], notes: "", citations: {} },
  };
}

// A small seeded generator: the same count always gives the same species.
function mulberry(seed) {
  return () => {
    let t = seed += 0x6d2b79f5;
    t = Math.imul(t ^ t >>> 15, t | 1);
    t ^= t + Math.imul(t ^ t >>> 7, t | 61);
    return ((t ^ t >>> 14) >>> 0) / 4294967296;
  };
}

const read = (family, path) => path.slice(1).split("/").reduce((node, key) => node?.[key], family);

/** `count` species for rehearsal: each a blend of three built-ins by weight,
 *  switches and counts from the strongest, with the two rows that spread
 *  species widest on Studio's map moved part-way to a random admitted value. */
export function synthetic(count) {
  const spread = { "/traits/form/apicalControl": [.05, .99], "/traits/form/twigDroopHi": [-.5, 5] };
  return Array.from({ length: count }, (_, n) => {
    const random = mulberry(n + 1);
    const pool = CATALOGUE.filter(tree => tree.id !== "ordinary");
    const picks = [0, 1, 2].map(() => pool.splice(Math.floor(random() * pool.length), 1)[0]);
    const raw = picks.map(() => .15 + random());
    const weights = raw.map(w => w / raw.reduce((a, b) => a + b));
    const lead = picks[weights.indexOf(Math.max(...weights))].family;
    const family = structuredClone(lead);
    for (const row of PARAMETERS) {
      const values = picks.map(tree => read(tree.family, row.path));
      if (row.kind !== "real" || row.path === "/age" || !values.every(v => typeof v === "number")) continue;
      // A row that admits zero beside its range has a gap a blend can land in: the strongest keeps its own there.
      const mixed = values.reduce((sum, v, i) => sum + weights[i] * v, 0);
      if (mixed <= row.high && (row.lowOpen ? mixed > row.low : mixed >= row.low)) write(family, row.path, mixed);
    }
    for (const [path, [low, high]] of Object.entries(spread))
      write(family, path, (read(family, path) + low + random() * (high - low)) / 2);
    family.skeleton.seed = 1 + Math.floor(random() * 99999);
    return {
      common_name: `${picks[0].name.split(" ").at(-1)} × ${picks[1].name.split(" ").at(-1)} ${String(n + 1).padStart(3, "0")}`,
      scientific_name: "", tags: ["synthetic"], author: "Telperion", licence: "CC0",
      summary: "A rehearsal blend of " + picks.map(tree => tree.name).join(", "),
      family, seed: family.skeleton.seed, age: family.age, core_version: CORE_VERSION,
      params_revision: PARAMETERS_REVISION, metrics: { buildMs: 0 },
      provenance: { sources: [], notes: "", citations: {} },
    };
  });
}

async function core() {
  const { initializeTreeCore } = await import("../dist/telperion.js").catch(() => {
    throw Error("Run `npm run build` first: the package opens the trees and draws the portraits.");
  });
  return initializeTreeCore();
}

/** Draws portraits the way Studio's publish does: the package grows the tree,
 *  Studio's rasteriser paints it, and a headless Chromium encodes the WebP. */
export async function painter() {
  const { portrait } = await import("../apps/studio/portrait-raster.ts");
  const { chromium } = await import("playwright");
  const engine = await core();
  const browser = await chromium.launch({ headless: true }).catch(error => {
    throw Error("Cannot start Chromium to encode portraits (try `npx playwright install chromium`): " + error.message.split("\n")[0]);
  });
  const page = await browser.newPage();
  return {
    async draw(family) {
      const tree = engine.build(family, { structure: true, foliage: true, mask: false });
      const pixels = portrait(family, tree, 512);
      const encoded = await page.evaluate(async rgba => {
        const canvas = new OffscreenCanvas(512, 512);
        const ctx = canvas.getContext("2d");
        ctx.putImageData(new ImageData(Uint8ClampedArray.from(atob(rgba), c => c.charCodeAt(0)), 512, 512), 0, 0);
        ctx.globalCompositeOperation = "destination-over";
        ctx.fillStyle = "#17221e";
        ctx.fillRect(0, 0, 512, 512);
        for (const quality of [.88, .7, .5, .3, .12]) {
          const blob = await canvas.convertToBlob({ type: "image/webp", quality });
          if (blob.type !== "image/webp" || blob.size > 60 * 1024) continue;
          return new Promise(done => {
            const reader = new FileReader();
            reader.onload = () => done(String(reader.result).split(",")[1]);
            reader.readAsDataURL(blob);
          });
        }
        return null;
      }, Buffer.from(pixels.buffer, pixels.byteOffset, pixels.byteLength).toString("base64"));
      if (!encoded) throw Error("Cannot encode a WebP under 60 KiB");
      return { image: Buffer.from(encoded, "base64"), buildMs: tree.diagnostics.timings.buildMs };
    },
    close: () => browser.close(),
  };
}

async function files(paths) {
  const found = [];
  for (const path of paths) {
    if (!(await stat(path)).isDirectory()) { found.push(path); continue; }
    for (const name of (await readdir(path)).sort())
      if (/\.(json|values)$/.test(name)) found.push(join(path, name));
  }
  return found;
}

/** Empties a local Library. The server refuses anything but a loopback dev host. */
export async function reset({ url, official, token }, send = fetch) {
  const response = await send(new URL("/api/admin/trees" + (official ? "?tier=all" : ""), url),
    { method: "DELETE", headers: token ? { Authorization: "Bearer " + token } : {} });
  const body = await response.json().catch(() => ({}));
  if (!response.ok) throw Error(`Reset refused (${response.status}): ${body.error ?? "no reason given"}`);
  return body.removed;
}

const HINT = "Start the local Library with --binding LOCAL_DEV=true --binding TELPERION_LOCAL_BATCH_PUBLISH=1, or set TELPERION_ADMIN_TOKEN.";

/** Publishes each species in turn. `species` are `{ tree, image?, save? }`;
 *  one without an image is drawn, and `save` keeps the drawing. A refusal of
 *  the tree itself is reported and passed over; a refusal of the publisher
 *  (limit, token, Turnstile, storage) stops the run. Returns the counts. */
export async function seed(species, { url, delayMs, token }, { send = fetch, draw, log = console.log,
  sleep = ms => new Promise(done => setTimeout(done, ms)) } = {}) {
  let published = 0, refused = 0;
  for (const [n, { tree, image, save }] of species.entries()) {
    const line = { n: n + 1, of: species.length, name: tree.common_name };
    let photo = image;
    try {
      if (!photo) {
        const drawn = await draw(tree.family);
        photo = drawn.image;
        tree.metrics = { buildMs: drawn.buildMs };
        await save?.(photo);
      }
    } catch (error) {
      refused++;
      log(JSON.stringify({ ...line, refused: "No portrait: " + error.message }));
      continue;
    }
    const json = Buffer.from(JSON.stringify(tree));
    const response = await send(new URL("/api/trees", url), { method: "POST", body: Buffer.concat([json, photo]),
      headers: { "X-Tree-Bytes": String(json.length), ...(token && { Authorization: "Bearer " + token }) } });
    const body = await response.json().catch(() => ({}));
    if (response.ok) { published++; log(JSON.stringify({ ...line, id: body.id })); }
    else if ([400, 413].includes(response.status)) { refused++; log(JSON.stringify({ ...line, refused: body.error })); }
    else throw Error(`Publishing stopped at ${tree.common_name} (${response.status}): ${body.error ?? "no reason given"}. ${HINT}`);
    if (delayMs && n + 1 < species.length) await sleep(delayMs);
  }
  return { published, refused };
}

async function main() {
  const options = parse(process.argv.slice(2));
  const token = process.env.TELPERION_ADMIN_TOKEN || undefined;
  if (!options.reset && !options.paths.length && !options.synthetic) return console.log(USAGE);
  if (options.reset) console.log(`Removed ${await reset({ ...options, token })} trees from ${options.url}`);
  const species = [], paths = await files(options.paths);
  const engine = paths.length ? await core() : undefined;
  for (const file of paths) {
    const beside = file.replace(/\.(json|values)$/, ".webp");
    let tree;
    try { tree = entry(file, await readFile(file, "utf8"), options, saved => engine.open(saved)); }
    catch (error) {
      console.log(JSON.stringify({ file, refused: error.message }));
      process.exitCode = 1;
      continue;
    }
    species.push({ tree, image: await readFile(beside).catch(() => undefined), save: image => writeFile(beside, image) });
  }
  for (const tree of synthetic(options.synthetic)) species.push({ tree });
  if (!species.length) return;
  // Started before the first tree: a missing browser stops the run, it does not refuse every species.
  const paint = species.some(one => !one.image) ? await painter() : undefined;
  try {
    const { published, refused } = await seed(species, { ...options, token }, { draw: family => paint.draw(family) });
    console.log(`Published ${published} of ${species.length} species to ${options.url}` + (refused ? `, ${refused} refused` : ""));
    if (refused) process.exitCode = 1;
  } finally { await paint?.close(); }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href)
  main().catch(error => { console.error(error.message); process.exitCode = 1; });
