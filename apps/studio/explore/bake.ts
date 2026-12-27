/* What `npm run finds:build` runs in a browser: the opening sheet's trees grown
 * and drawn by this very version, with the known trees' shapes. Not part of the
 * page a visitor gets. */

import { PRESETS } from "telperion";
import { wire } from "telperion/internal/wire";
import { presetToParams, toFamily } from "@telperion/render/family";
import { createStage } from "@telperion/render/rust-stage";
import { GrowthWorkerClient } from "../growth-client";
import { fromRecipe } from "../trees";
import { OPENING_KEYS } from "./address";
import { asFound, shapeOf, type Opening } from "./finds";
import { glance } from "./looks";
import { dataUrl, encoded, shoot, square } from "./picture";
import { stands } from "./stands";

const PX = 640, HANDS = 4;

/** Every item through one worker of a few, answered in order. */
async function all<T, R>(items: readonly T[], work: (item: T, meter: GrowthWorkerClient, i: number) => Promise<R>): Promise<R[]> {
  const done: R[] = [];
  let next = 0;
  await Promise.all(Array.from({ length: HANDS }, async () => {
    const meter = new GrowthWorkerClient();
    for (let i = next++; i < items.length; i = next++) done[i] = await work(items[i], meter, i);
    meter.dispose();
  }));
  return done;
}

export async function bake(recipes: string[]): Promise<{ opening: Opening; pictures: string[] }> {
  const known = await all(PRESETS, async (tree, meter) => {
    const family = toFamily(presetToParams(tree));
    return { id: tree.id, name: tree.name, shape: glance(family, await meter.measure(wire(family))).shape };
  });
  // Everything is grown before the graphics card is asked for anything.
  const grown = await all(recipes, async (recipe, meter, i) => {
    const family = toFamily(asFound(fromRecipe(recipe))), text = wire(family);
    const metrics = await meter.measure(text), verdict = stands(metrics);
    if (!verdict.stands) throw Error(`${OPENING_KEYS[i]} is no tree any more: ${verdict.why}`);
    const find = { key: OPENING_KEYS[i], recipe, glance: glance(family, metrics), shape: await shapeOf(metrics) };
    return { find, family, packet: await meter.build(text, false) };
  });
  document.body.innerHTML = `<canvas style="position:fixed;inset:0;width:${PX * 2}px;height:${PX * 2}px"></canvas>`;
  const canvas = document.querySelector("canvas")!, pictures: string[] = [];
  let broken = "";
  const stage = await createStage(canvas, { onError: message => { broken ||= message; } });
  square(stage, canvas);
  for (const { family, packet } of grown) {
    stage.submitStudio(family, new Uint8Array(packet));
    stage.frame();
    await stage.shown(() => true);
    if (broken) throw Error(broken);
    pictures.push(await dataUrl(await encoded(await shoot(stage, PX), 0.84)));
  }
  stage.dispose();
  return { opening: { known, finds: grown.map(({ find }) => find) }, pictures };
}
