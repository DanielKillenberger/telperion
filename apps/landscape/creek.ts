import { WebForestRenderer } from "@telperion/render/bindings";
import type { CameraPose } from "@telperion/render/camera";
import { openTree } from "@telperion/render/module";
import { wire } from "telperion/internal/wire";
import { presetById } from "telperion/presets";
import plane from "../studio/maker/starts/london-plane.tree.json";
import fern from "./sword-fern.tree.json";
import scene from "./creek.json";
import { ForestGrowth, type GrowingTree, type GrowthMetrics } from "./landscape-growth";
import type { LandscapeWorkerPool, PlacedTrees } from "./landscape-pool";
import { applySlopeRootRetraction, STAND_PRESET, type LandscapeTreeSpec } from "./landscape-tour";

export const creekLight = scene.light;

export function creekPose(portrait: boolean): CameraPose {
  const [x, z, heading, rise] = scene.path[0];
  const y = WebForestRenderer.creekHeight(x, z) + 1.6;
  const angle = (heading + (portrait ? scene.portraitTurnRightDegrees[0] : 0)) * Math.PI / 180;
  return { position: [x, y, z], target: [x + 12 * Math.sin(angle), y + rise, z + 12 * Math.cos(angle)] };
}

interface Treatment {
  family?: string;
  form?: object;
  surface?: object;
  material?: object;
}

function plant(spec: LandscapeTreeSpec, materials: Map<string, string>): GrowingTree {
  const edits: Record<string, Treatment> = scene.nearTrees;
  const edit = edits[spec.seed];
  const pine = scene.scotsPineSeeds.includes(spec.seed);
  const preset = pine ? "scots-pine" : STAND_PRESET[spec.stand].presetId;
  const family = edit?.family ? openTree(plane) : presetById(preset);
  const palette: Record<string, object> = scene.palette;
  if (!edit?.family && !pine) Object.assign(family.material, palette[spec.stand]);
  Object.assign(family.traits.form, edit?.form);
  Object.assign(family.surface, edit?.surface);
  Object.assign(family.material, edit?.material);
  family.skeleton.seed = spec.seed;
  family.age = spec.age;
  applySlopeRootRetraction(family, spec);
  const json = wire(family);
  materials.set(edit ? String(spec.seed) : preset, json);
  return {
    family: json, placement: [spec.x, spec.y, spec.z, spec.yaw],
    horizon: spec.age, fullWood: scene.fullWoodSeeds.includes(spec.seed),
  };
}

export async function growCreek(
  creating: Promise<WebForestRenderer>, pool: LandscapeWorkerPool, isCurrent: () => boolean,
  placed: PlacedTrees, metrics: GrowthMetrics, progress: (percent: number) => void,
): Promise<boolean> {
  const { trees, neighbors } = JSON.parse(WebForestRenderer.creekPlanting()) as {
    trees: LandscapeTreeSpec[]; neighbors: number[][];
  };
  const materials = new Map<string, string>();
  const stand = trees.map(spec => plant(spec, materials));
  const years = stand.reduce((sum, t) => sum + t.horizon, 0);
  const growth = new ForestGrowth(pool, stand, neighbors, metrics, placed);
  performance.mark("creek-growth");
  growth.growTo(Math.max(...stand.map(t => t.horizon)), "jump");
  const renderer = await creating;
  if (!isCurrent()) { growth.stop(); return false; }
  const plantFern = openTree(fern);
  renderer.reserveMaterials([...materials.values(), wire(plantFern)]);
  const litter = scene.litter.map(id => wire(presetById(id)));
  performance.mark("creek-materials");
  renderer.loadCreekGround([...litter, wire(openTree(plane))], scene.tuftScale);
  renderer.setCinemaGrade(true);
  growth.attach(renderer);
  performance.mark("creek-floor");
  let next = 0, previous = -1;
  while (metrics.treesMature < stand.length || next < scene.swordFernXZ.length) {
    await new Promise(requestAnimationFrame);
    if (!isCurrent()) { growth.stop(); return false; }
    if (next < scene.swordFernXZ.length) {
      const [x, z] = scene.swordFernXZ[next];
      plantFern.skeleton.seed = scene.swordFernFirstSeed + next;
      renderer.addTree(wire(plantFern), x, WebForestRenderer.creekHeight(x, z) - 0.02, z,
        next * 2.4, scene.swordFernRetainDetail);
      if (++next === scene.swordFernXZ.length) performance.mark("creek-ferns");
    }
    growth.frame();
    const percent = Math.floor(metrics.growthStepsSimulated * 100 / years);
    if (percent !== previous) {
      progress(percent);
      previous = percent;
    }
  }
  performance.mark("creek-last-tree");
  renderer.compactGrowthArenas();
  return true;
}

/** Only the opening owns the camera. After handover, a resize must leave
 * the visitor where they walked. */
export class CreekOpening {
  private portrait?: boolean;
  private draws = 0;
  private quietSince?: number;
  private complete = false;

  resize(width: number, height: number): CameraPose | undefined {
    const portrait = height > width;
    if (this.complete || this.portrait === portrait) return;
    this.portrait = portrait;
    this.quietSince = undefined;
    return creekPose(portrait);
  }

  /** Count only successful draws after the last tree arrived. The renderer
   * brings a tree in by 0.08 per draw, but glides near detail by the clock. */
  presented(now: number, busy: boolean): boolean {
    // Promotion to near detail waits until the spawn has finished.
    if (++this.draws < Math.ceil(1 / 0.08)) return false;
    this.quietSince = busy ? undefined : this.quietSince ?? now;
    this.complete = this.quietSince !== undefined && now - this.quietSince >= 600;
    return this.complete;
  }
}
