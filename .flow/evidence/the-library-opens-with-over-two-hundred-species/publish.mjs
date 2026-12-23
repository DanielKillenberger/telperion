// Publishes publish-set.json into the live library, one tree at a time, never one twice.
// Run from the root of a checkout of the deployed master, after `npm ci && npm run build`:
//
//   node --experimental-transform-types <here>/publish.mjs                    dry run: checks, draws and compares; sends nothing
//   node --experimental-transform-types <here>/publish.mjs --send             publishes what the library does not have yet
//   node --experimental-transform-types <here>/publish.mjs --verify           reads the library back and loads every portrait
//   node --experimental-transform-types <here>/publish.mjs --undo             removes what --send added, by published.jsonl
//
//   --include 30,114   also send these waiting or held numbers    --only 187,65   just these
//   --url <origin>     another library, on this computer only     --portraits <dir>  keep the drawings
//
// TELPERION_ADMIN_TOKEN is needed for --send and --undo. --undo also passes CF_ACCESS_CLIENT_ID and
// CF_ACCESS_CLIENT_SECRET where Cloudflare Access guards /api/admin/*.
import { appendFileSync, existsSync, mkdirSync, readFileSync, unlinkSync, writeFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";

const LIVE = "https://telperion.killenberger.com";
const { values: flags } = parseArgs({ options: { send: { type: "boolean" }, verify: { type: "boolean" }, undo: { type: "boolean" },
  include: { type: "string", default: "" }, only: { type: "string", default: "" }, url: { type: "string", default: LIVE },
  portraits: { type: "string" } } });
const origin = new URL(flags.url).origin;
// The token goes to the live library or to this computer, nowhere else: telperion.pages.dev is a stranger's site.
if (origin !== LIVE && !["localhost", "127.0.0.1"].includes(new URL(origin).hostname)) throw Error("Unknown library " + origin);
const token = process.env.TELPERION_ADMIN_TOKEN;
if ((flags.send || flags.undo) && !token) throw Error("Set TELPERION_ADMIN_TOKEN first.");

// The library's own sources name their neighbours without ".ts".
registerHooks({ resolve(name, context, next) {
  try { return next(name, context); }
  catch (error) { if (/^\.\.?\//.test(name) && context.parentURL?.endsWith(".ts")) return next(name + ".ts", context); throw error; }
} });
const here = import.meta.dirname, load = path => import(pathToFileURL(resolve(path)).href);
const { painter } = await load("scripts/mcp-seed-library.mjs");
const { hydrate } = await load("library/hydrate.ts");
const { upload } = await load("library/upload.ts");
const { CORE_VERSION, PARAMETERS_REVISION } = await load("src/browser/parameters.generated.ts");

const numbers = text => new Set(text.split(",").filter(Boolean).map(Number));
const include = numbers(flags.include), only = numbers(flags.only);
const set = JSON.parse(readFileSync(join(here, "publish-set.json"), "utf8"))
  .filter(tree => (flags.undo || tree.state === "publish" || include.has(tree.index)) && (!only.size || only.has(tree.index)));
const key = tree => [tree.author, tree.common_name, tree.scientific_name].join("|").toLowerCase();
const journal = join(here, "published.jsonl");
const note = line => appendFileSync(journal, JSON.stringify({ origin, ...line }) + "\n");
const noted = () => existsSync(journal) ? readFileSync(journal, "utf8").split("\n").filter(Boolean).map(l => JSON.parse(l)).filter(l => l.origin === origin) : [];

async function call(path, init = {}) {
  const response = await fetch(new URL(path, origin), { redirect: "error", cache: "no-store", signal: AbortSignal.timeout(60000), ...init });
  if (!response.ok) throw Error(`${init.method ?? "GET"} ${path}: ${response.status} ${(await response.text()).slice(0, 200)}`);
  return response;
}
/** Everything the library shows, by maker and name. */
async function library() {
  const cards = [];
  for (let cursor = ""; cursor !== null;) {
    const page = await (await call("/api/trees?limit=48" + (cursor && "&cursor=" + cursor))).json();
    cards.push(...page.cards);
    cursor = page.cursor;
  }
  return cards;
}

async function send() {
  // A run that was cut off while posting may still be landing: let it, then look.
  if (noted().at(-1)?.sending) { console.log("The last run stopped while sending. Waiting 30 s before looking."); await new Promise(done => setTimeout(done, 30000)); }
  const cards = await library(), there = new Set(cards.map(key));
  const missing = set.filter(tree => !there.has(key(tree)));
  console.log(`${origin} shows ${cards.length} trees. Of ${set.length} to publish, ${set.length - missing.length} are there and ${missing.length} are not.`);
  if (flags.portraits) mkdirSync(flags.portraits, { recursive: true });
  const paint = missing.length ? await painter() : null, began = Date.now();
  let bytes = 0;
  try {
    for (const [n, entry] of missing.entries()) {
      const { index, state, why, ...tree } = entry;
      tree.family = hydrate(tree.family);
      const { image, buildMs } = await paint.draw(tree.family);
      if (flags.portraits) writeFileSync(join(flags.portraits, index + ".webp"), image);
      const json = Buffer.from(JSON.stringify({ ...tree, core_version: CORE_VERSION, params_revision: PARAMETERS_REVISION, metrics: { buildMs } }));
      const init = { method: "POST", body: Buffer.concat([json, image]), headers: { "X-Tree-Bytes": String(json.length) } };
      // The library's own check, here first, so that a refusal costs nothing.
      await upload(new Request("http://localhost/api/trees", init));
      bytes += init.body.length;
      if (!flags.send) { console.log(`${n + 1}/${missing.length} would send ${index} ${tree.common_name}: ${json.length} + ${image.length} bytes`); continue; }
      note({ sending: index });
      const { id } = await (await call("/api/trees", { ...init, headers: { ...init.headers, Authorization: "Bearer " + token } })).json();
      note({ index, id });
      console.log(`${n + 1}/${missing.length} ${index} ${tree.common_name}: ${origin}/?tree=${id}`);
    }
  } finally { await paint?.close(); }
  console.log(`${flags.send ? "Published" : "Checked, sent nothing:"} ${missing.length} trees, ${(bytes / 1e6).toFixed(1)} MB, ${Math.round((Date.now() - began) / 1000)} s.`);
}

async function verify() {
  const cards = await library(), count = new Map();
  for (const card of cards) count.set(key(card), [...count.get(key(card)) ?? [], card]);
  const wrong = [];
  for (const tree of set) {
    const found = count.get(key(tree)) ?? [];
    if (found.length !== 1) { wrong.push(`${tree.index} ${tree.common_name}: ${found.length} times`); continue; }
    const picture = await call("/api/thumbs/" + found[0].thumb_key).then(r => r.arrayBuffer(), () => null);
    if (!picture || picture.byteLength < 1000) wrong.push(`${tree.index} ${tree.common_name}: no portrait`);
  }
  console.log(`${origin} shows ${cards.length} trees. ${set.length - wrong.length} of ${set.length} are there once with a portrait.`);
  if (wrong.length) { console.log(wrong.join("\n")); process.exitCode = 1; }
}

async function undo() {
  const { CF_ACCESS_CLIENT_ID: id, CF_ACCESS_CLIENT_SECRET: secret } = process.env;
  const headers = { Authorization: "Bearer " + token, ...(id && secret && { "CF-Access-Client-Id": id, "CF-Access-Client-Secret": secret }) };
  const cards = await library(), shown = new Set(cards.map(card => card.id)), lines = noted();
  const mine = lines.filter(line => line.id && shown.has(line.id)), answered = new Set(lines.filter(line => line.id).map(line => line.index));
  // A tree that was saved while its answer was lost has no number in the journal: find it by its name.
  for (const index of new Set(lines.map(line => line.sending).filter(n => n !== undefined && !answered.has(n)))) {
    const tree = set.find(one => one.index === index), card = tree && cards.find(one => key(one) === key(tree));
    if (card) mine.push({ index, id: card.id });
  }
  for (const line of mine) { await call("/api/admin/trees/" + line.id, { method: "DELETE", headers }); console.log("Removed " + line.index); }
  console.log(`Removed ${mine.length} trees.`);
}

// One run at a time: two would each see the same trees missing. A run that was killed leaves its lock behind.
const lock = join(here, ".publishing"), locks = flags.send || flags.undo;
const alive = pid => { try { process.kill(pid, 0); return true; } catch { return false; } };
if (locks) {
  if (existsSync(lock) && alive(Number(readFileSync(lock, "utf8")))) { console.error("Another run is still going."); process.exit(1); }
  writeFileSync(lock, String(process.pid));
}
try { await (flags.verify ? verify() : flags.undo ? undo() : send()); }
catch (error) { console.error("Stopped: " + error.message + "\nWhat is published stays. Run the same command again to go on."); process.exitCode = 1; }
finally { if (locks) unlinkSync(lock); }
