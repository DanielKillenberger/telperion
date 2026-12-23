import { readFile } from "node:fs/promises";
import { initializeTreeCore } from "../dist/telperion.js";
import { hydrate } from "../library/hydrate.ts";

const source = process.argv[2];
if (!source) throw Error("Provide an exported JSON file or a library API URL");
async function get(url) {
  const result = await fetch(url);
  if (!result.ok) throw Error("Library HTTP " + result.status);
  return result.json();
}
async function* entries() {
  if (!/^https?:/.test(source)) {
    const input = JSON.parse(await readFile(source, "utf8"));
    yield* Array.isArray(input) ? input : [input];
    return;
  }
  const url = new URL(source);
  for (;;) {
    const page = await get(url);
    if (!page.cards) { yield page; return; }
    for (const { id } of page.cards) yield await get(new URL("/api/trees/" + encodeURIComponent(id), url));
    if (!page.cursor) return;
    url.searchParams.set("cursor", page.cursor);
  }
}
const engine = await initializeTreeCore();
for await (const entry of entries()) {
  const { id, family_json } = entry;
  try {
    const family = hydrate(typeof family_json === "string" ? JSON.parse(family_json) : family_json);
    engine.build(family, { structure: true });
    if (entry.seed !== family.skeleton.seed || entry.age !== family.age) throw Error("Mismatched seed or age");
    console.log(JSON.stringify({ id, status: "valid" }));
  } catch (error) {
    process.exitCode = 1;
    console.log(JSON.stringify({ id, status: "stale", refusal: error.message }));
  }
}
