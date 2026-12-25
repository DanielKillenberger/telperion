import { readFileSync } from "node:fs";
import ts from "typescript";
import type { Vector3 } from "three";
import type { ThreeForest } from "telperion/forest";
import type { SightForest } from "telperion/sight";
import { expect, it } from "vitest";

/* The Three.js example the documents show, run as written. */
const modules: Record<string, () => Promise<unknown>> = {
  three: () => import("three"), telperion: () => import("telperion"), "telperion/forest": () => import("telperion/forest"), "telperion/sight": () => import("telperion/sight"),
};
const example = (file: string) => [...readFileSync(new URL(`../../${file}`, import.meta.url), "utf8").matchAll(/```ts\n([\s\S]*?)```/g)]
  .map(m => m[1]).find(code => code.includes('from "telperion/sight"'))!;

it("the line-of-sight example runs and hides the player behind the birches", async () => {
  const code = example("docs/sight.md");
  expect(example("README.md")).toBe(code);
  const body = ts.transpile(code, { target: ts.ScriptTarget.ESNext })
    .replace(/import \* as (\w+) from ("[^"]+");/g, "const $1 = await load[$2]();")
    .replace(/import (\{[^}]+\}) from ("[^"]+");/g, "const $1 = await load[$2]();");
  const run = new Function("load", `return (async () => { ${body}\nreturn { seen, forest, stand, guard, player }; })()`);
  const { seen, forest, stand, guard, player } = await run(modules) as { seen: number; forest: ThreeForest; stand: SightForest; guard: Vector3; player: Vector3 };
  let met = 0;
  stand.each(guard, player, 0.4, () => { met++; });
  expect(met).toBe(2);
  forest.dispose();
  expect(seen).toBeGreaterThanOrEqual(0);
  expect(seen).toBeLessThan(0.9);
});
