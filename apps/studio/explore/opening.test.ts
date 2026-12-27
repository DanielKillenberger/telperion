import { existsSync, readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import { PRESETS } from "telperion";
import { wire } from "telperion/internal/wire";
import { WebStudioWorker } from "@telperion/render/bindings";
import { loadModule } from "@telperion/render/module";
import { toFamily } from "@telperion/render/family";
import { fromRecipe } from "../trees";
import { OPENING_KEYS } from "./address";
import { asFound, shapeOf, type Opening } from "./finds";
import { stands } from "./stands";

const at = (name: string) => new URL("../../site-assets/finds/" + name, import.meta.url);
const opening = JSON.parse(readFileSync(at("finds.json"), "utf8")) as Opening;
beforeAll(loadModule);

/* Each opening picture is of the tree this version grows. One that fails here is
 * old: `npm run finds:build` makes them again. A change to the drawing alone,
 * a light or a shader, moves no tree and is not seen here. */
describe("the opening sheet's pictures", () => {
  it("are all there, beside every known tree's shape", () => {
    expect(opening.finds.map(find => find.key)).toEqual(OPENING_KEYS);
    expect(opening.known.map(tree => tree.id)).toEqual(PRESETS.map(tree => tree.id));
  });

  it.each(opening.finds.map((find, i) => [OPENING_KEYS[i], find] as const))("%s is current", async (key, { recipe, shape }) => {
    const worker = new WebStudioWorker();
    const grown = JSON.parse(worker.measure(wire(toFamily(asFound(fromRecipe(recipe))))));
    worker.free();
    expect(stands(grown)).toEqual({ stands: true, why: "" });
    expect(existsSync(at(key + ".webp")), key + " has no picture; run npm run finds:build").toBe(true);
    expect(await shapeOf(grown), key + " shows an older tree; run npm run finds:build").toBe(shape);
  }, 60_000);
});
