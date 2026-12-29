/* What `npm run finds:build` runs in a browser: the opening sheet's trees grown
 * and drawn by this very version, with the known trees' shapes. Not part of the
 * page a visitor gets. */

import { PRESETS, type Family } from "telperion";
import { wire } from "telperion/internal/wire";
import { presetToParams, toFamily } from "@telperion/render/family";
import { createStage, type Stage } from "@telperion/render/rust-stage";
import { GrowthWorkerClient } from "../growth-client";
import { fromRecipe } from "../trees";
import { openingSeconds } from "../two-trees";
import { DRAWN_KEYS, OPENING_KEYS } from "./address";
import { asFound, shapeOf, type Opening } from "./finds";
import { known as measuring, structureOf } from "./likeness";
import { glance } from "./looks";
import { clearing, dataUrl, encoded, shoot, square } from "./picture";
import { MOODS } from "./moods";
import { stands } from "./stands";

const PX = 640, HANDS = 4;

/** Each known tree is grown at so many seeds to tell others from it, and once each at half and twice its age, 120 years at most. */
const SEEDS = 6;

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

async function likeness() {
  const rows = PRESETS.flatMap(tree => Array.from({ length: SEEDS + 2 }, (_, i) => {
    const family = structuredClone(toFamily(presetToParams(tree)));
    if (i) family.skeleton.seed = 1000 + 77 * i;
    if (i === SEEDS) family.age = Math.round(family.age / 2);
    if (i > SEEDS) family.age = Math.min(120, family.age * 2);
    return wire(family);
  }));
  const grown = await all(rows, async (text, meter) => structureOf(await meter.glimpse(text)));
  const kinds = PRESETS.map((_, i) => grown.slice(i * (SEEDS + 2), (i + 1) * (SEEDS + 2)).map(tree => tree!));
  return measuring(kinds.map(trees => trees.slice(0, SEEDS)), kinds.flatMap(trees => trees.slice(SEEDS)));
}

/** One short, silent wind study, drawn with the lead photograph's light and camera. */
export async function breeze(stage: Stage) {
  const scene = stage.scene();
  // Read the frame before WebGPU presents it. A stream on the swapchain
  // itself records black frames on a machine without a display.
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = PX;
  const ctx = canvas.getContext("2d")!;
  const draw = async () => {
    const jpeg = await stage.capture(source => encoded(source, .96, "image/jpeg"));
    const frame = await createImageBitmap(jpeg);
    ctx.drawImage(frame, 0, 0, PX, PX);
    frame.close();
  };
  const stream = canvas.captureStream(24);
  const recorder = new MediaRecorder(stream, { mimeType: "video/webm;codecs=vp9", videoBitsPerSecond: 4_000_000 });
  const done = new Promise<Blob>((resolve, reject) => {
    recorder.ondataavailable = event => resolve(event.data);
    recorder.onerror = reject;
  });
  try {
    await draw();
    recorder.start();
    stage.setScene({ ...scene, windStrength: 0.18 });
    const until = performance.now() + 3900;
    do { await draw(); } while (performance.now() < until);
    recorder.stop();
    return { key: OPENING_KEYS[0], data: await dataUrl(await done) };
  } finally {
    stage.setScene(scene);
    stream.getTracks().forEach(track => track.stop());
  }
}

export async function landmarks() {
  const known = await all(PRESETS, async (tree, meter) => {
    const family = toFamily(presetToParams(tree));
    const at = glance(family, await meter.measure(wire(family)));
    const moods = MOODS.filter(mood => mood.rows(family) && mood.grown(at)).map(mood => mood.id);
    return { id: tree.id, name: tree.name, shape: at.shape, moods };
  });
  return { known, unlike: await likeness() };
}

/** A long bake can release the graphics device between batches. Recipe
 * numbers still refer to their original addresses on every sheet. */
export async function bake(recipes: string[], batch?: {
  start: number; includeSpecies: boolean; landmarks: Awaited<ReturnType<typeof landmarks>>;
}) {
  const { known, unlike } = batch?.landmarks ?? await landmarks();
  // Everything is grown before the graphics card is asked for anything.
  const grown = await all(recipes, async (recipe, meter, i) => {
    const family = toFamily(asFound(fromRecipe(recipe))), text = wire(family);
    const key = DRAWN_KEYS[i + (batch?.start ?? 0)];
    const metrics = await meter.measure(text), verdict = stands(metrics), seen = await meter.glimpse(text);
    if (!verdict.stands) throw Error(`${key} is no tree any more: ${verdict.why}`);
    const find = { key, recipe, glance: glance(family, seen, unlike), shape: await shapeOf(metrics) };
    return { find, family, packet: await meter.build(text, false) };
  });
  document.body.innerHTML = `<canvas style="position:fixed;inset:0;width:${PX * 2}px;height:${PX * 2}px"></canvas>`;
  const canvas = document.querySelector("canvas")!, pictures: string[] = [];
  let broken = "";
  const stage = await createStage(canvas, { onError: message => { broken ||= message; } });
  stage.setScene({ ...stage.scene(), ...clearing });
  stage.setFigure(false);
  square(stage, canvas);
  // A light that swells and fades is held at its fullest, so a tree drawn twice gives the same file.
  const photograph = async (family: Family, packet: ArrayBuffer) => {
    stage.submitStudio(family, new Uint8Array(packet));
    stage.setTime(openingSeconds(family));
    stage.frame();
    await stage.shown(() => true);
    if (broken) throw Error(broken);
    pictures.push(await dataUrl(await encoded(await shoot(stage, PX), 0.84)));
  };
  let wind;
  for (const { find, family, packet } of grown) {
    await photograph(family, packet);
    if (find.key === OPENING_KEYS[0]) wind = await breeze(stage);
  }
  // One at a time keeps the gallery independent of the number of species.
  const worker = new GrowthWorkerClient();
  for (const tree of batch && !batch.includeSpecies ? [] : PRESETS) {
    const family = toFamily(presetToParams(tree));
    await photograph(family, await worker.build(wire(family), false));
  }
  worker.dispose();
  stage.dispose();
  const opening: Opening = { known, finds: grown.map(({ find }) => find) };
  return { opening, unlike, pictures, wind };
}
