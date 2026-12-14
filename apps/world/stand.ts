import { WebForestRenderer as Renderer } from "@telperion/render/bindings";
import { presetToParams, toFamily } from "@telperion/render/family";
import type { GrowerParams } from "@telperion/render/params";
import { presetById } from "telperion/presets";
import { wire } from "telperion/internal/wire";
import { ForestGrowth, growthMetrics, type GrowingTree } from "../landscape/landscape-growth";
import {
  LandscapeWorkerPool,
  nextHeroIndex,
  discardMismatchedHeroes,
  type HeroMesh,
  type PlacedTrees,
} from "../landscape/landscape-pool";
import { applySlopeRootRetraction, type LandscapeTreeSpec } from "../landscape/landscape-tour";
import { studioTree } from "./bridge";
import palette from "./palette.json";

export interface Specimen extends GrowingTree {
  name: string;
  params: GrowerParams;
}

// Use the catalogue's full legal age range for an open-ended interactive session.
function specimen(site: LandscapeTreeSpec, species: string, planted = 0): Specimen {
  const preset = species === "studio" ? null : presetById(species);
  const params = preset ? presetToParams(preset) : studioTree(location.search);
  if (preset) params.seed = site.seed;
  applySlopeRootRetraction(params.family, site);
  const horizon = 1_000_000;
  const family = wire({ ...toFamily(params), age: horizon });
  return {
    name: preset?.name ?? "My Studio Tree",
    params,
    planted,
    family,
    horizon,
    placement: [site.x, site.y, site.z, site.yaw],
  };
}

export class Stand {
  readonly placed: PlacedTrees = new Map();
  readonly metrics = growthMetrics();
  readonly growth: ForestGrowth;
  readonly trees: Specimen[];
  readonly neighbors: number[][];
  readonly fallen = new Set<number>();
  private readonly ready: (HeroMesh & { treeId: number })[] = [];
  private readonly pending = new Set<number>();
  private live = true;
  private failure?: unknown;
  private editing = false;
  private dirty = true;
  floorReady = false;
  playing = true;
  autoStop = true;
  goal = 25;

  constructor(
    readonly renderer: Renderer,
    readonly pool: LandscapeWorkerPool,
    readonly density: number,
    jump = false,
  ) {
    pool.clear();
    renderer.clear();
    renderer.clearUndergrowth();
    renderer.loadLandscapeTerrain(density);
    renderer.setCinemaGrade(true);
    const coarse = { foliagePrefix: 0.15, minWoodRadius: 0.03 };
    renderer.setTierPolicy(8, 380, 150, coarse.foliagePrefix, 0.04);
    renderer.enableSmoothTransitions();
    const specs: LandscapeTreeSpec[] = JSON.parse(Renderer.landscapeSpecsJson(density));
    this.trees = specs.map((s, i) => {
      const row = palette[s.stand];
      return specimen(s, row[i % row.length]);
    });
    this.neighbors = JSON.parse(Renderer.landscapeNeighborsJson(density, 25, 8));
    this.growth = new ForestGrowth(pool, this.trees, this.neighbors, this.metrics, this.placed, coarse);
    this.growth.attach(renderer);
    this.growth.growTo(this.goal, jump ? "jump" : "play");
    pool
      .growFloor(density)
      .then((bytes) => {
        if (!this.live) return;
        renderer.setLandscapeFloorBytes(bytes);
        this.floorReady = true;
      })
      .catch((e) => {
        this.failure = e;
      });
  }

  stop() {
    this.live = false;
    this.growth.stop();
  }

  get settled() {
    return !this.editing && this.growth.settled;
  }
  get year() {
    return this.growth.currentYear;
  }

  pause() {
    this.playing = false;
    this.growth.pause();
  }

  play() {
    this.autoStop = false;
    this.playing = true;
  }

  advance(years: number) {
    if (!this.settled) return;
    this.renderer.clearFallenLogs();
    this.dirty = true;
    this.goal = this.year + years;
    this.growth.growTo(this.goal, this.playing ? "play" : "jump");
  }

  fell(index: number, dx = 0, dz = 0) {
    const { id } = this.placed.get(index)!;
    if (!this.renderer.fellTree(index, dx, dz)) return;
    this.growth.fellTree(id);
    this.fallen.add(id);
  }

  async edit(action: () => Promise<void>) {
    if (this.editing) throw Error("A tree is being tended.");
    this.pause();
    this.editing = true;
    try {
      while (this.live && !this.growth.settled) await new Promise(requestAnimationFrame);
      if (this.live) await action();
    } finally {
      this.editing = false;
    }
  }

  plant(x: number, z: number, species: string) {
    return this.edit(async () => {
      const y = this.renderer.terrainHeightAt(x, z);
      if (Math.max(Math.abs(x), Math.abs(z)) >= 280 || y <= 0) throw Error("Choose dry ground.");
      const id = this.trees.length;
      const near: number[] = [];
      this.trees.forEach(({ placement: [a, , b] }, j) => {
        const distance = Math.hypot(x - a, z - b);
        if (distance < 0.6) throw Error("Give the roots more room.");
        if (distance <= 25) near.push(j);
      });
      const age = 60;
      const tree = specimen(
        {
          x,
          y,
          z,
          yaw: id * 2.4,
          age,
          seed: 0x10000000 + id,
          stand: "knoll",
          safeRootReachM: Renderer.safeRootReachAt(x, y, z, age),
        },
        species,
        this.year - 1,
      );
      this.trees.push(tree);
      this.neighbors.push(near);
      near.forEach((j) => this.neighbors[j].push(id));
      try {
        await this.growth.edit(id);
      } catch (e) {
        this.trees.pop();
        this.neighbors.pop();
        near.forEach((j) => this.neighbors[j].pop());
        throw e;
      }
    });
  }

  top(index: number) {
    return this.edit(async () => {
      const { id } = this.placed.get(index)!;
      // A same-age Hero from before the cut must never replace the cut.
      while (this.live && this.pending.has(index)) await new Promise(requestAnimationFrame);
      if (!this.live) return;
      const old = this.ready.findIndex((h) => h.treeId === index);
      if (old >= 0) this.ready.splice(old, 1);
      const crown = this.growth.crown(id);
      if (!crown?.leaf_area) throw Error("Choose a leafy crown.");
      await this.growth.edit(id, crown.center[2] * 0.85);
    });
  }

  // A crown exposure estimate, using the light extinction and leaf area
  // of the actual competing crowns. This is separate from the grower's grid.
  light(id: number) {
    const [x, y, z] = this.trees[id].placement;
    const height = y + (this.growth.crown(id)?.center[2] ?? 0);
    let depth = 0;
    for (const j of this.neighbors[id]) {
      const c = this.growth.crown(j);
      if (!c?.radius) continue;
      const [a, b, d] = this.trees[j].placement;
      const above = b + c.center[2] + c.half_height - height;
      if (above <= 0) continue;
      const area = Math.PI * (c.radius ** 2 + (a - x) ** 2 + (d - z) ** 2);
      depth += ((c.extinction_k * c.leaf_area) / area) * Math.min(1, above / (2 * c.half_height));
    }
    return Math.exp(-depth);
  }

  frame() {
    if (this.failure) throw this.failure;
    this.growth.frame();
    if (this.settled && this.playing) {
      if (this.autoStop) this.playing = false;
      else this.advance(1);
    }
    if (this.settled && this.dirty) {
      this.renderer.compactGrowthArenas();
      this.dirty = false;
    }
    if (this.editing) return;
    const { renderer, metrics, ready } = this;
    discardMismatchedHeroes(ready, this.placed);
    const next = nextHeroIndex(ready, renderer, performance.now() - metrics.lastHeroMs);
    if (next >= 0) {
      const hero = ready.splice(next, 1)[0];
      renderer.submitHeroMeshBytes(hero.treeId, hero.bytes);
      metrics.lastHeroMs = performance.now();
    }
    for (const treeId of renderer.wantedHeroes()) {
      if (this.pending.size >= 2) break;
      if (this.pending.has(treeId) || ready.some((h) => h.treeId === treeId)) continue;
      this.pending.add(treeId);
      this.pool
        .refineHero(this.placed.get(treeId)!.id)
        .then((mesh) => {
          if (this.live) ready.push({ ...mesh, treeId });
        })
        .catch((e) => {
          this.failure = e;
        })
        .finally(() => this.pending.delete(treeId));
    }
  }
}
