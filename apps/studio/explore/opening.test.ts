import { existsSync, readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import { PRESETS } from "telperion";
import { wire } from "telperion/internal/wire";
import { WebStudioWorker } from "@telperion/render/bindings";
import { loadModule } from "@telperion/render/module";
import { toFamily } from "@telperion/render/family";
import { fromRecipe } from "../trees";
import { DRAWN_KEYS, OPENING_KEYS } from "./address";
import { asFound, type Opening } from "./finds";
import { stands } from "./stands";

const at = (name: string) => new URL("../../site-assets/finds/" + name, import.meta.url);
const opening = JSON.parse(readFileSync(at("finds.json"), "utf8")) as Opening;
beforeAll(loadModule);

/* Each tree the sheet opens still grows and has its picture. Whether the picture
 * is of the tree as this version grows it is asked before a release alone:
 * `npm run finds:build` draws them again, and git shows which changed. */
describe("the opening sheet's pictures", () => {
  it("are all there, beside every known tree's shape", () => {
    expect(opening.finds.map(find => find.key)).toEqual(DRAWN_KEYS);
    expect(existsSync(at(OPENING_KEYS[0] + ".webm"))).toBe(true);
    for (const tree of opening.known) {
      expect(existsSync(at("t_" + tree.id + ".webp"))).toBe(true);
      expect(tree.moods).toBeDefined();
    }
    expect(opening.known.map(tree => tree.id)).toEqual(PRESETS.map(tree => tree.id));
  });

  it.each(opening.finds.map((find, i) => [DRAWN_KEYS[i], find] as const))("%s still stands", (key, { recipe }) => {
    const worker = new WebStudioWorker();
    const grown = JSON.parse(worker.measure(wire(toFamily(asFound(fromRecipe(recipe))))));
    worker.free();
    expect(stands(grown)).toEqual({ stands: true, why: "" });
    expect(existsSync(at(key + ".webp")), key + " has no picture; run npm run finds:build").toBe(true);
  }, 60_000);
});
