// Brings the stored families to today's rows with the Studio's own `hydrate`
// and `validateFamily`, read from their sources (no node_modules on this Mac).
//   node hydrate.mjs <all200 dir> <out dir>
import { readFileSync, writeFileSync, readdirSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
const root = new URL("../../../", import.meta.url).pathname;
const source = readFileSync(root + "apps/studio/trees.ts", "utf8");
const from = source.indexOf("const RETIRED_HABIT_KEYS"), to = source.indexOf("export async function libraryTree");
const text = source.slice(from, to).replace('<T extends GrowerParams["family"]>(family: T): T', "(family: any): any");
const file = join(mkdtempSync(join(tmpdir(), "hydrate-")), "hydrate.ts");
writeFileSync(file, text);
const { hydrate } = await import(file);
const schemaText = readFileSync(root + "library/schema.ts", "utf8")
  .replace('"../src/browser/parameters.generated"', JSON.stringify(root + "src/browser/parameters.generated.ts"))
  .replace("import { PARAMETERS, PARAMETERS_REVISION, CORE_VERSION, type Family }", "import { PARAMETERS, PARAMETERS_REVISION, CORE_VERSION }")
  .replace(/constructor\(message: string, readonly status = 400\) \{ super\(message\); \}/, "constructor(message: string) { super(message); }")
  .replace("asserts input is Family", "void");
const schema = file.replace("hydrate.ts", "schema.ts");
writeFileSync(schema, schemaText);
const { validateFamily } = await import(schema);
const [, , inDir, outDir] = process.argv;
let ok = 0, gaps = 0;
for (const name of readdirSync(inDir).filter(n => n.endsWith(".json")).sort()) {
  try {
    const family = hydrate(JSON.parse(readFileSync(join(inDir, name), "utf8")));
    // `hydrate` does not know the inner bark rows (#311) and refuses every one of
    // these families for them. Exposure zero is the dormant state: no colour is read.
    const { material } = family;
    if (material.innerBarkExposure === undefined) {
      gaps++;
      material.innerBarkRed = 0; material.innerBarkGreen = 0; material.innerBarkBlue = 0;
      material.innerBarkExposure = 0;
    }
    validateFamily(family);
    writeFileSync(join(outDir, name), JSON.stringify(family));
    ok++;
  } catch (error) { console.log(name, "REFUSED", error.message); }
}
console.log(ok, "families admitted;", gaps, "needed the inner bark rows");
