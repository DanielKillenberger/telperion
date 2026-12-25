// Node 22.18+ reads the two generated TS data tables directly.
import { CATALOGUE } from "../src/browser/presets.generated.ts";
import { CORE_VERSION, PARAMETERS_REVISION } from "../src/browser/parameters.generated.ts";

// The Library's official trees are the listed species (src/browser/presets.ts PRESETS): not the Ordinary
// baseline, which a Library seeded before remove-ordinary-from-ui holds and this retires. A row lists its
// tree; the API answers the tree's values from the shipped preset, so an older row needs no update.
console.log("DELETE FROM trees WHERE id='ordinary' AND tier='official';");
for (const { id, name, note, family } of CATALOGUE.filter(tree => tree.id !== "ordinary")) {
  const values = [id, id, "official", "published", name, "", JSON.stringify([id]), "Telperion", "MIT",
    note, JSON.stringify(family), family.skeleton.seed, family.age, CORE_VERSION, PARAMETERS_REVISION,
    '{"sources":[],"notes":"","citations":{}}', "{}", null, 0, 0, 0];
  const sql = values.map(v => typeof v === "string" ? "'" + v.replaceAll("'", "''") + "'" : String(v));
  console.log("INSERT INTO trees VALUES (" + sql.join(",") + ") ON CONFLICT(id) DO NOTHING;");
}
