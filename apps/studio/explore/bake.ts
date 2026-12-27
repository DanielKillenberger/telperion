/* What `npm run finds:build` runs in a browser: the opening sheet's trees grown
 * and drawn by this very version, with the known trees' shapes. Not part of the
 * page a visitor gets. */

import { PRESETS } from "telperion";
import { wire } from "telperion/internal/wire";
import { presetToParams, toFamily } from "@telperion/render/family";
import { createStage } from "@telperion/render/rust-stage";
import { GrowthWorkerClient } from "../growth-client";
import { fromRecipe } from "../trees";
import { asFound, OPENING_KEYS, shapeOf, type Opening } from "./finds";
import { glance } from "./looks";
import { dataUrl, encoded, shoot, square } from "./picture";
import { stands } from "./stands";

const PX = 640;

export async function bake(recipes: string[]): Promise<{ opening: Opening; pictures: string[] }> {
  document.body.innerHTML = `<canvas style="position:fixed;inset:0;width:${PX * 2}px;height:${PX * 2}px"></canvas>`;
  const canvas = document.querySelector("canvas")!, meter = new GrowthWorkerClient();
  let broken = "";
  const stage = await createStage(canvas, { onError: message => { broken ||= message; } });
  const opening: Opening = { known: [], finds: [] }, pictures: string[] = [];
  for (const tree of PRESETS) {
    const family = toFamily(presetToParams(tree));
    opening.known.push({ id: tree.id, name: tree.name, shape: glance(family, await meter.measure(wire(family))).shape });
  }
  square(stage, canvas);
  for (const [i, recipe] of recipes.entries()) {
    const family = toFamily(asFound(fromRecipe(recipe))), text = wire(family);
    const grown = await meter.measure(text), verdict = stands(grown);
    if (!verdict.stands) throw Error(`${OPENING_KEYS[i]} is no tree any more: ${verdict.why}`);
    stage.submitStudio(family, new Uint8Array(await meter.build(text, false)));
    stage.frame();
    await stage.shown(() => true);
    if (broken) throw Error(broken);
    pictures.push(await dataUrl(await encoded(await shoot(stage, PX), 0.84)));
    opening.finds.push({ key: OPENING_KEYS[i], recipe, glance: glance(family, grown), shape: await shapeOf(grown) });
  }
  meter.dispose();
  stage.dispose();
  return { opening, pictures };
}
