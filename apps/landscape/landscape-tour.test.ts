import { expect, it, vi } from "vitest";
import {
  cameraFromPose, eyeOfCamera,
  type GroveCamera, type Vec3,
} from "@telperion/render/camera";

import { WebForestRenderer } from "@telperion/render/bindings";
import { loadModule } from "@telperion/render/module";
import type { LandscapeWorkerPool, PlacedTrees } from "./landscape-pool";
import { IncompleteForest, loadValleyForest, type LandscapeTreeSpec, RESUME_BLEND_S, stepBlendPose } from "./landscape-tour";

const pose = { position: [12, 20, 30], target: [12, 20, -70] } as const;

function close(actual: Vec3, expected: Vec3) {
  actual.forEach((value, i) => expect(value).toBeCloseTo(expected[i], 10));
}

function ray(cam: GroveCamera): Vec3 {
  const eye = eyeOfCamera(cam);
  return [cam.target[0] - eye[0], cam.target[1] - eye[1], cam.target[2] - eye[2]];
}

it("resumes through a half-turn without crossing the eye or reversing as the tour moves", () => {
  const blend = { from: pose, elapsed: 0 };
  const aim = (x: number) => ({ position: pose.position, target: [x, 20, 130] as const });
  const mid = stepBlendPose(blend, aim(12.01), RESUME_BLEND_S / 2).pose;
  expect(mid.target[0]).toBeCloseTo(112, 4);
  expect(Math.hypot(...ray(cameraFromPose(mid)))).toBeCloseTo(100);
  const next = stepBlendPose(blend, aim(11.99), 0.01).pose;
  expect(next.target[0]).toBeGreaterThan(110);
  const end = stepBlendPose(blend, aim(11.98), RESUME_BLEND_S);
  expect(end.done).toBe(true);
  close(end.pose.target, aim(11.98).target);
});

it("counts silence since the last placement, names missing trees and ignores late replies", async () => {
  await loadModule();
  const specs = JSON.parse(WebForestRenderer.landscapeSpecsJson(8)) as LandscapeTreeSpec[];
  const renderer = {
    clear() {}, loadLandscapeTerrain() {}, loadLandscapeUndergrowth() {},
    reserveMaterials() {}, setCinemaGrade() {}, addPackedTree: vi.fn(() => placed.size),
  };
  const replies = specs.map(() => Promise.withResolvers<Uint8Array>());
  const pool = { size: 4, clear() {}, growPacked: (id: number) => replies[id].promise };
  const placed: PlacedTrees = new Map();
  vi.useFakeTimers();
  vi.stubGlobal("requestAnimationFrame", (fn: () => void) => fn());
  try {
    const load = loadValleyForest(renderer as unknown as WebForestRenderer,
      pool as unknown as LandscapeWorkerPool, 8, () => true, () => {}, placed);
    const error = load.catch(e => e);
    await vi.advanceTimersByTimeAsync(19_000);
    replies[3].resolve(new Uint8Array());
    await vi.advanceTimersByTimeAsync(19_999);
    replies[5].resolve(new Uint8Array());
    await vi.advanceTimersByTimeAsync(20_000);
    const result = await error;
    expect(result).toBeInstanceOf(IncompleteForest);
    for (const [id, tree] of specs.entries()) {
      expect(result.message.includes(`(seed ${tree.seed})`)).toBe(id !== 3 && id !== 5);
    }
    for (const reply of replies) reply.resolve(new Uint8Array());
    await vi.advanceTimersByTimeAsync(1);
    expect(renderer.addPackedTree).toHaveBeenCalledTimes(2);
    expect(vi.getTimerCount()).toBe(0);
  } finally {
    vi.unstubAllGlobals();
    vi.useRealTimers();
  }
});
