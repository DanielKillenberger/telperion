// Brings the stored families to today's rows with the library's own `hydrate`
// and `validateFamily`.
//   node --experimental-transform-types hydrate.mjs <all200 dir> <out dir>
import { existsSync, mkdirSync, readFileSync, writeFileSync, readdirSync } from "node:fs";
import { registerHooks } from "node:module";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
registerHooks({
  resolve(name, context, next) {
    if (name.startsWith(".") && !/\.\w+$/.test(name.replace(/\.generated$/, ""))) {
      const file = new URL(name + ".ts", context.parentURL);
      if (existsSync(fileURLToPath(file))) return next(file.href, context);
    }
    return next(name, context);
  },
});
const root = new URL("../../../library/", import.meta.url);
const { hydrate } = await import(new URL("hydrate.ts", root));
const { validateFamily } = await import(new URL("schema.ts", root));
const [, , inDir, outDir] = process.argv;
mkdirSync(outDir, { recursive: true });
let ok = 0;
for (const name of readdirSync(inDir).filter(n => n.endsWith(".json")).sort()) {
  try {
    const family = hydrate(JSON.parse(readFileSync(join(inDir, name), "utf8")));
    validateFamily(family);
    writeFileSync(join(outDir, name), JSON.stringify(family));
    ok++;
  } catch (error) { console.log(name, "REFUSED", error.message); }
}
console.log(ok, "families admitted");
