// Draws each item's library card with the Studio's own portrait painter.
//   node --experimental-transform-types cards.mjs <plan.json> <out dir>     from the repository root, after npm run build
import { existsSync, readFileSync, writeFileSync, unlinkSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { registerHooks } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { gunzipSync } from "node:zlib";

registerHooks({ resolve(name, context, next) {
  try { return next(name, context); }
  catch (error) { if (/^\.\.?\//.test(name) && context.parentURL?.endsWith(".ts")) return next(name + ".ts", context); throw error; }
} });
const load = path => import(pathToFileURL(resolve(path)).href);
const { painter } = await load("scripts/mcp-seed-library.mjs");
const { hydrate } = await load("library/hydrate.ts");
const [plan, out] = process.argv.slice(2);
const paint = await painter();
for (const e of JSON.parse(plan.endsWith(".gz") ? gunzipSync(readFileSync(plan)) : readFileSync(plan, "utf8"))) {
  const at = `${out}/${e.item}/card`;
  if (existsSync(at + ".jpg")) continue;
  try {
    const family = structuredClone(e.portrait_family ?? e.families[0]);
    family.skeleton.seed = e.seeds[0];
    writeFileSync(at + ".webp", (await paint.draw(hydrate(family))).image);
    execFileSync("magick", [at + ".webp", "-quality", "88", at + ".jpg"]);
    unlinkSync(at + ".webp");
    console.log(e.item, "card");
  } catch (error) { console.log(e.item, "NO CARD", String(error.message ?? error).slice(0, 200)); }
}
await paint.close();
