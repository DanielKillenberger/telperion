import { presetById } from "telperion/presets";
import { WebForestRenderer } from "@telperion/render/bindings";
import { wire } from "telperion/internal/wire";
import {
  aimFromEye,
  cameraFromPose,
  eyeOfCamera,
  type CameraPose,
  type GroveCamera,
  type Vec3,
} from "@telperion/render/camera";
import type { BuildProgress } from "@telperion/render/metrics";
import type { LandscapeDensity } from "./landscape-hud";
import { carveGift, placeGifts, type PlacedGift, type ValleyGift } from "./landscape-gifts";
import type { LandscapeWorkerPool, PlacedTrees } from "./landscape-pool";

export type StandId = "knoll" | "glade" | "shade" | "ridge";

export interface LandscapeTreeSpec {
  readonly x: number;
  readonly y: number;
  readonly z: number;
  readonly yaw: number;
  readonly seed: number;
  readonly age: number;
  readonly stand: StandId;
  readonly safeRootReachM?: number;
  /** Keep this tree's individual twigs even outside the near mesh pool. */
  readonly fullWood?: boolean;
}

/** Smoothly retracts surface roots on sloped valley sites so none float > 3 cm above terrain. */
export function applySlopeRootRetraction(
  family: ReturnType<typeof presetById>,
  spec: LandscapeTreeSpec,
): void {
  if (spec.safeRootReachM === undefined) return;
  const roots = family.traits.roots;
  if (roots.plate <= 0 || roots.reach <= 0) return;
  const r0Bound = Math.max(0.012 * Math.pow(Math.max(spec.age, 1), 0.85), 0.05);
  const maxReachRadii = Math.max((spec.safeRootReachM / r0Bound - 0.9) / 1.28, 0);
  const factor = Math.max(0, Math.min(1, maxReachRadii / roots.reach));
  roots.reach *= factor;
  const u = Math.max(0, Math.min(1, roots.reach / 1.5));
  roots.plate *= u * u * (3 - 2 * u);
}

export interface ResumeBlend {
  readonly from: CameraPose;
  elapsed: number;
  yawDelta?: number;
}

export const STAND_PRESET: Record<StandId, { presetId: string; label: string }> = {
  knoll: { presetId: "oregon-white-oak", label: "Oregon white oak" },
  glade: { presetId: "silver-birch", label: "Silver birch" },
  shade: { presetId: "european-beech", label: "European beech" },
  ridge: { presetId: "norway-spruce", label: "Norway spruce" },
};

export const TERRAIN_CLEARANCE_M = 1.5;
export const RESUME_BLEND_S = 0.55;
export const MOVE_KEYS = ["KeyW", "KeyA", "KeyS", "KeyD", "KeyQ", "KeyE"];

function lerp3(a: Vec3, b: Vec3, t: number): Vec3 {
  return [
    a[0] + (b[0] - a[0]) * t,
    a[1] + (b[1] - a[1]) * t,
    a[2] + (b[2] - a[2]) * t,
  ];
}

export function sampleSplinePose(timeS: number): CameraPose {
  const c = WebForestRenderer.landscapeCameraAt(timeS);
  return { position: [c[0], c[1], c[2]], target: [c[3], c[4], c[5]] };
}

export function stepBlendPose(blend: ResumeBlend, targetPose: CameraPose, dtSec: number): {
  pose: CameraPose;
  done: boolean;
} {
  blend.elapsed += dtSec;
  const u = Math.min(1, blend.elapsed / RESUME_BLEND_S);
  if (u === 1) return { pose: targetPose, done: true };
  const ease = u * u * (3 - 2 * u);
  const position = lerp3(blend.from.position, targetPose.position, ease);
  const from = cameraFromPose(blend.from);
  const to = cameraFromPose(targetPose);
  // Start on the shorter arc. Unwrap against the preceding aim so a
  // moving tour crossing the opposite heading cannot reverse the turn.
  const previous = blend.yawDelta ?? 0;
  const delta = to.yaw - from.yaw - previous;
  blend.yawDelta = previous + Math.atan2(Math.sin(delta), Math.cos(delta));
  const target = aimFromEye(position, {
    ...from,
    yaw: from.yaw + blend.yawDelta * ease,
    elevation: from.elevation + (to.elevation - from.elevation) * ease,
    distance: from.distance + (to.distance - from.distance) * ease,
  });
  return { pose: { position, target }, done: false };
}

export function clampAboveTerrain(cam: GroveCamera): GroveCamera {
  const eye = eyeOfCamera(cam);
  const floor = WebForestRenderer.landscapeTerrainHeight(eye[0], eye[2]) + TERRAIN_CLEARANCE_M;
  if (eye[1] >= floor) return cam;
  const lift = floor - eye[1];
  return { ...cam, target: [cam.target[0], cam.target[1] + lift, cam.target[2]] };
}

export function applyPose(renderer: WebForestRenderer | null, pose: CameraPose): void {
  if (!renderer) return;
  renderer.setCamera(
    pose.position[0],
    pose.position[1],
    pose.position[2],
    pose.target[0],
    pose.target[1],
    pose.target[2],
  );
}

function nextFrame(): Promise<void> {
  return new Promise((resolve) => requestAnimationFrame(() => resolve()));
}


function nativeTree(spec: LandscapeTreeSpec) {
  const family = presetById(STAND_PRESET[spec.stand].presetId);
  family.skeleton.seed = spec.seed;
  family.age = spec.age;
  applySlopeRootRetraction(family, spec);
  return {
    familyJson: wire(family), age: spec.age, label: STAND_PRESET[spec.stand].label,
    placement: [spec.x, spec.y, spec.z, spec.yaw] as const,
  };
}

function valleyGiftTree({ family, placement, gift }: PlacedGift) {
  return { familyJson: family, age: gift.age, label: "Valley tree", placement };
}

/** Native seeds, root retraction and ages share the stand's surfaces. */
export function reserveValleyMaterials(
  renderer: WebForestRenderer, specs: LandscapeTreeSpec[], planted: readonly PlacedGift[],
): void {
  const stands = new Map(specs.map(spec => [spec.stand, spec]));
  renderer.reserveMaterials([
    ...Array.from(stands.values(), spec => nativeTree(spec).familyJson),
    ...planted.map(tree => tree.family),
  ]);
}

export class IncompleteForest extends Error {}

export async function loadValleyForest(
  renderer: WebForestRenderer,
  pool: LandscapeWorkerPool,
  count: LandscapeDensity,
  isCurrent: () => boolean,
  onProgress: (progress: BuildProgress | null) => void,
  specIdsOut: PlacedTrees,
  gifts: Promise<readonly ValleyGift[]> = Promise.resolve([]),
): Promise<boolean> {
  onProgress({ current: 0, total: count, label: "Sculpting valley terrain…" });
  specIdsOut.clear();
  pool.clear();
  renderer.clear();
  renderer.loadLandscapeTerrain(count);
  renderer.loadLandscapeUndergrowth(count);
  renderer.setCinemaGrade(true);

  const specs = JSON.parse(WebForestRenderer.landscapeSpecsJson(count)) as LandscapeTreeSpec[];
  const planted = placeGifts(await gifts);
  const total = specs.length + planted.length;
  await nextFrame();
  if (!isCurrent()) return false;

  reserveValleyMaterials(renderer, specs, planted);
  let nextIdx = 0;
  let completed = 0;
  let stopped = false;
  const concurrency = Math.max(2, pool.size * 2);

  // Count silence across the whole stand, not time spent on any one tree.
  let timer: ReturnType<typeof setTimeout> | undefined;
  let arrived: () => void;
  const stalled = new Promise<never>((_, reject) => {
    arrived = () => {
      clearTimeout(timer);
      timer = setTimeout(() => {
        const placed = new Set(Array.from(specIdsOut.values(), tree => tree.id));
        const missing = Array.from({ length: total }, (_, id) => id)
          .filter(id => !placed.has(id))
          .map(id => id < specs.length
            ? `${STAND_PRESET[specs[id].stand].label} (seed ${specs[id].seed})`
            : `gift ${planted[id - specs.length].gift.id}`);
        reject(new IncompleteForest(`No tree arrived for 20 seconds. Missing ${missing.join(", ")}.`));
      }, 20_000);
    };
    arrived();
  });
  const runSlot = async () => {
    while (nextIdx < total && isCurrent() && !stopped) {
      const specId = nextIdx++;
      const gift = planted[specId - specs.length];
      const tree = gift ? valleyGiftTree(gift) : nativeTree(specs[specId]);
      const { familyJson, age, label } = tree;
      const [x, y, z, yaw] = tree.placement;
      const bytes = await pool.growPacked(specId, familyJson);
      if (!isCurrent() || stopped) return;
      const index = renderer.addPackedTree(bytes, familyJson, x, y, z, yaw);
      specIdsOut.set(index, { id: specId, age });
      arrived();
      if (gift) void carveGift(renderer, index, gift.gift, isCurrent);
      completed += 1;
      onProgress({ current: completed, total, label });
    }
  };

  try {
    await Promise.race([Promise.all(Array.from({ length: Math.min(concurrency, total) }, runSlot)), stalled]);
  } finally {
    stopped = true;
    clearTimeout(timer);
  }
  if (!isCurrent()) return false;

  onProgress(null);
  return true;
}
