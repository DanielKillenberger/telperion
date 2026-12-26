import { it } from "vitest";
import { writeFileSync } from "node:fs";
import { PRESETS, TreeEngine, type Family } from "telperion";
import { presetToParams, toFamily } from "@telperion/render/family";
import { loadModule } from "@telperion/render/module";
import { blend, space } from "./tree-space";
it("ends", async () => {
  await loadModule(); const engine = await TreeEngine.create(); const out: string[] = [];
  const measured = (family: Family) => {
    const { structure, foliage } = engine.build(family, { structure: true, foliage: true, mask: false });
    let height = 0;
    for (let i = 1; i < structure!.values.length; i += 6) height = Math.max(height, structure!.values[i]);
    return { height, leaves: foliage!.leaves.length / 3 };
  };
  for (const tree of PRESETS) { const self = measured(presetToParams(tree).family);
    for (const { id } of PRESETS) if (id !== tree.id) {
      const n = measured(toFamily(blend(space([tree.id, id]), [1 - 1e-6, 1e-6], tree.skeleton.seed)));
      const h = n.height / self.height - 1, l = n.leaves / self.leaves - 1;
      out.push(`${tree.id} ${id} height ${h.toFixed(5)} leaves ${l.toFixed(5)}${Math.abs(h) > .01 ? " H" : ""}${Math.abs(l) > .01 ? " L" : ""}`);
    } }
  writeFileSync(".flow/evidence/the-studio-blends-trees-by-the-core-s-rule/raw/ends.txt", out.join("\n"));
}, 600000);
