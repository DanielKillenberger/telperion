import { expect, test } from "vitest";

import { loadModule } from "../src/browser/module";
import { presetById } from "../src/browser/presets";
import { WebTreeWorker } from "../src/browser/render/telperion_render.js";
import { wire } from "../src/browser/wire";
import type { CrownSummary } from "./landscape-worker";

function growBirch(worker: WebTreeWorker, json: string, compete: boolean) {
  worker.clear();
  worker.advanceTreeCoarse(0, json, 8, 1, 0);
  const crown = JSON.parse(worker.takeCrownJson()!) as CrownSummary;
  // The same sapling on the uphill side, in world coordinates.
  const neighbors = compete
    ? JSON.stringify([[0, 0, 0, 0], [[[1, 1, 0, 0.5], crown]]])
    : undefined;
  const mesh = worker.advanceTreeCoarse(0, json, 13, 0.3, 0.014, neighbors);
  return { mesh, summary: JSON.parse(worker.takeCrownJson()!) as CrownSummary };
}

const family = presetById("silver-birch");
family.age = 20;
const json = wire(family);

test("a neighbouring summer crown changes subsequent growth, and clear restores open sky", async () => {
  await loadModule();
  const worker = new WebTreeWorker();
  try {
    const open = growBirch(worker, json, false);
    const shaded = growBirch(worker, json, true);
    expect(Buffer.from(open.mesh).equals(shaded.mesh)).toBe(false);
    expect(open.summary.leaf_area).toBeGreaterThan(0);
    expect(shaded.summary.leaf_area).toBeLessThan(open.summary.leaf_area);
    // The shadow is on +X. The centre shifts at least a millimetre away.
    expect(open.summary.center[0] - shaded.summary.center[0]).toBeGreaterThan(0.001);
    expect(Buffer.from(open.mesh).equals(growBirch(worker, json, false).mesh)).toBe(true);
  } finally {
    worker.free();
  }
});

test("one-shot benchmark growth is deterministic after a shaded session", async () => {
  await loadModule();
  const worker = new WebTreeWorker();
  try {
    const reference = worker.growCoarse(0, json, 0.3, 0.014);
    growBirch(worker, json, true);
    const replay = worker.growCoarse(0, json, 0.3, 0.014);
    expect(Buffer.from(reference).equals(replay)).toBe(true);
    expect(worker.takeCrownJson()).toBeUndefined();
  } finally {
    worker.free();
  }
});
