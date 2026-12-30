import { presetById } from "telperion/presets";
import { wire } from "telperion/internal/wire";
import { WebForestRenderer } from "@telperion/render/bindings";
import { carveGift, giftNeighbors, placeGifts, type ValleyGift } from "./landscape-gifts";
import type { LandscapeDensity, LandscapeProgress } from "./landscape-hud";
import {
  HERO_LOOKAHEAD_S,
  type HeroMesh, type LandscapeWorkerPool, type PlacedTrees, type Placement,
} from "./landscape-pool";
import { applySlopeRootRetraction, reserveValleyMaterials, STAND_PRESET, type LandscapeTreeSpec } from "./landscape-tour";
import type { CrownSummary, PackRequest } from "./landscape-worker";

export function growthMetrics() {
  return {
    growthStepsApplied: 0, growthStepsPresented: 0, treesSprouted: 0, treesMature: 0, meanTreeAge: 0,
    heroRefreshes: 0,
    maxTreeAge: 0, firstTreeMs: 0, compactions: 0, growthMs: 0, packMs: 0,
    growthStepsSimulated: 0, packsApplied: 0,
  };
}
export type GrowthMetrics = ReturnType<typeof growthMetrics>;

/** Metres around a fell, plant or prune whose trees show every year. */
export const DISTURB_RADIUS_M = 25;
/** Years a disturbed neighbourhood stays on that cadence. */
export const DISTURBED_YEARS = 10;
/** Most years a tree grows unseen, on the farthest ridge or out of view. */
export const MAX_PACK_INTERVAL = 4;
/** A year adds about half a metre: at 12 px a metre it moves the crown some
 * six pixels at 1080p, so a foreground tree shows every year it grows. */
const FOREGROUND_PX_PER_M = 12;
/** A sapling keeps every twig and leaf until its wood outgrows the far mesh. */
const FULL_DETAIL_YEARS = 12;
/** Render-thread milliseconds a frame spends placing packed years. */
const APPLY_BUDGET_MS = 3;
/** Packed years of one tree that may wait to be shown. The workers do not
 * wait for a frame, so one is always on its way to the screen; past two
 * the tree's later years go unpacked until the screen catches up. Heroes go
 * up one at a time on one clock, so a tree with a Hero has one waiting. */
const MAX_WAITING = 2;

/** Years between display packs of a tree whose metre spans `pxPerMetre`
 * pixels at 1080p (`0` outside the view). Each halving of that scale lets
 * one more year pass unseen. The simulation still steps every year. */
export function packInterval(pxPerMetre: number): number {
  if (pxPerMetre >= FOREGROUND_PX_PER_M) return 1;
  if (pxPerMetre <= 0) return MAX_PACK_INTERVAL;
  return Math.min(MAX_PACK_INTERVAL, 1 + Math.ceil(Math.log2(FOREGROUND_PX_PER_M / pxPerMetre)));
}

export interface GrowingTree {
  /** A foreground silhouette can keep every twig in its base packet. */
  readonly fullWood?: boolean;
  /** The tree's family as wire JSON; its `age` is the horizon. */
  readonly family: string;
  readonly placement: Placement;
  /** The last age this tree grows to. */
  readonly horizon: number;
  /** The forest year it was planted in, `0` for a tree there from the start:
   * its age in year `y` is `y - planted`. */
  readonly planted?: number;
}

/** `play` shows each tree as often as its place in the view is worth;
 * `jump` shows only the year asked for. Both simulate every year between. */
export type GrowthMode = "play" | "jump";

export type GrowthRenderer = Pick<
  WebForestRenderer,
  "addPackedTree" | "updatePackedTree" | "stageHero" | "needsHeroRefresh" | "viewScales"
>;
type GrowthPool = Pick<LandscapeWorkerPool, "assign" | "stepTree" | "packYear" | "rest" | "refineNow" | "heroSource">;

interface Pack {
  age: number;
  packed: Uint8Array;
  hero?: Uint8Array;
  refining?: boolean;
  /** Its Hero is on its way to the card (`stageHero`). */
  staging?: boolean;
}
interface Waiter {
  readonly promise: Promise<HeroMesh>;
  resolve(hero: HeroMesh | Promise<HeroMesh>): void;
  reject(err: Error): void;
}

/**
 * A forest growing year by year on the pool's workers. Every tree takes
 * every year's whole simulation step, under the crowns its neighbours had
 * the year before, so the forest that grows does not depend on how often it
 * is shown or on worker timing. What is shown is decided apart from that:
 * a year is packed only when the tree is due one, after the year's steps so
 * that no tree waits for another's pack, and the render thread places the
 * packs it gets, most visible first.
 */
export class ForestGrowth {
  private renderer: GrowthRenderer | null = null;
  private readonly simAge: Uint32Array;
  private readonly shownAge: Uint32Array;
  /** `growthStepsApplied` when the tree was last shown: it is on screen
   * once that many steps were presented. */
  private readonly shownStep: Uint32Array;
  /** Packs asked for that the workers still make. */
  private readonly packing: Uint32Array;
  /** The last year a pack was asked for. */
  private readonly packedAge: Uint32Array;
  private readonly disturbedUntil: Uint32Array;
  private readonly treeIds: (number | undefined)[] = [];
  private readonly crowns: (CrownSummary | undefined)[] = [];
  /** Each felled tree and the last age it grew to. */
  private readonly felled = new Map<number, number>();
  /** Packed years waiting to be shown, oldest first. */
  private readonly ready = new Map<number, Pack[]>();
  private readonly heroWaiters = new Map<number, Waiter>();
  /** Trees whose Hero mesh the page is uploading, and until when to wait. */
  private readonly heroHold = new Map<number, number>();
  private scales: Float32Array = new Float32Array();
  private year = 0;
  private target = 0;
  private mode: GrowthMode = "play";
  private inFlight = 0;
  private live = true;
  private error: unknown;
  private readonly started = performance.now();
  private readonly heroSource = (id: number) => this.heroFor(id);
  /** Told each tree's forest index the first time it goes up. */
  sprouted: ((id: number, treeId: number) => void) | null = null;

  constructor(
    private readonly pool: GrowthPool,
    private readonly trees: readonly GrowingTree[],
    /** For each tree, the trees whose crowns shade it. */
    private readonly neighbors: readonly (readonly number[])[],
    private readonly metrics: GrowthMetrics,
    private readonly placed: PlacedTrees,
  ) {
    this.simAge = new Uint32Array(trees.length);
    this.shownAge = new Uint32Array(trees.length);
    this.shownStep = new Uint32Array(trees.length);
    this.packing = new Uint32Array(trees.length);
    this.packedAge = new Uint32Array(trees.length);
    this.disturbedUntil = new Uint32Array(trees.length);
    pool.heroSource = this.heroSource;
    // An old tree's year costs many times a sapling's.
    pool.assign(trees.map((_, id) => id).sort((a, b) => trees[b].horizon - trees[a].horizon || a - b));
  }

  /** The forest the packs are placed in. Growth may start before it exists. */
  attach(renderer: GrowthRenderer): void {
    this.renderer = renderer;
  }

  /** Grows the forest to `year`: every tree to its age that year, or to
   * its horizon if that comes first. */
  growTo(year: number, mode: GrowthMode = "play"): void {
    this.target = Math.max(this.target, year);
    this.mode = mode;
    this.pump();
  }

  /** A fell, plant or prune at `(x, z)`: the trees within 25 m are shown
   * first, and every year, for the years that follow. */
  disturb(x: number, z: number, years = DISTURBED_YEARS): void {
    this.trees.forEach(({ placement }, id) => {
      if (Math.hypot(placement[0] - x, placement[2] - z) <= DISTURB_RADIUS_M) {
        this.disturbedUntil[id] = Math.max(this.disturbedUntil[id], this.year + years);
      }
    });
  }

  /** Fells tree `id`: it grows no further and its crown shades no one from
   * this year on, so its neighbours grow into the light it leaves; they are
   * shown first and every year after (`disturb`). The tree is shown as it
   * last grew, and the years it will not grow count as shown. Returns its
   * index in the forest, for the fall itself (`WebForestRenderer.fellTree`),
   * once it has sprouted. The fall may begin at once: a last year that is
   * waiting is placed before this returns where the forest can take it, and
   * one that reaches the forest later is the falling tree's own next state,
   * which the renderer refits its fall to (`updatePackedTree`). */
  fellTree(id: number): number | undefined {
    const tree = this.trees[id];
    if (!tree) throw new RangeError(`No tree ${id} among ${this.trees.length}`);
    if (!this.felled.has(id)) {
      // Where its worker stands once a year that is out has returned.
      const last = this.ageIn(id, this.year);
      this.felled.set(id, last);
      this.crowns[id] = undefined;
      this.metrics.growthStepsApplied += tree.horizon - last;
      this.disturb(tree.placement[0], tree.placement[2]);
      this.showLast(id, last);
      this.pool.rest(id);
    }
    return this.treeIds[id];
  }

  /** Brings a felled tree on screen to the year `last` its worker stands
   * at, so the tree in the forest and any Hero refined for it are the same
   * year: a Hero of another year is never placed (`discardMismatchedHeroes`). */
  private showLast(id: number, last: number): void {
    const waiting = this.ready.get(id)?.filter((pack) => pack.age === last) ?? [];
    if (waiting.length) {
      this.ready.set(id, waiting);
      // Before the fall begins, if the forest can take it this frame.
      if (this.renderer) this.show(id, this.renderer);
      return;
    }
    this.ready.delete(id);
    if (last === this.shownAge[id]) {
      // Already that year: the worker can refine it as it stands.
      this.heroWaiters.get(id)?.resolve(this.pool.refineNow(id));
      this.heroWaiters.delete(id);
      return;
    }
    this.pack(id, last, () => true);
  }

  /** Has tree `id` packed at age `year` if it is due, to wait for its frame
   * unless it is no longer `wanted`. */
  private pack(id: number, year: number, wanted: () => boolean): void {
    const request = this.packFor(id, year);
    if (!request) return;
    this.packing[id]++;
    this.pool.packYear(id, request).then((pack) => {
      this.packing[id]--;
      if (this.live && wanted()) this.waiting(id).push({ ...pack });
    }).catch((reason: unknown) => { this.error ??= reason; });
    // It stands now, and a worker holds only trees that grow.
    if (year === this.goal(id)) this.pool.rest(id);
  }

  /** Ends the growth of a valley that was reset under it. */
  stop(): void {
    this.live = false;
    for (const waiter of this.heroWaiters.values()) waiter.reject(new Error("Valley reset"));
    this.heroWaiters.clear();
    if (this.pool.heroSource === this.heroSource) this.pool.heroSource = null;
  }

  /** The age tree `id` has in forest year `year`, within its life. */
  private ageIn(id: number, year: number): number {
    const { horizon, planted = 0 } = this.trees[id];
    return Math.max(0, Math.min(year - planted, horizon));
  }

  /** The age tree `id` stops at when the growth asked for is done. */
  private goal(id: number): number {
    return this.felled.get(id) ?? this.ageIn(id, this.target);
  }

  private disturbed(id: number): boolean {
    return this.disturbedUntil[id] > 0 && this.year <= this.disturbedUntil[id];
  }

  private priority(id: number): number {
    if (this.disturbed(id)) return Infinity;
    const treeId = this.treeIds[id];
    return treeId === undefined ? Number.MAX_VALUE : this.scales[treeId] ?? 0;
  }

  private byPriority(ids: number[]): number[] {
    const rank = new Map(ids.map((id) => [id, this.priority(id)]));
    return ids.sort((a, b) => rank.get(b)! - rank.get(a)! || a - b);
  }

  /** The Hero mesh of a tree whose session is ahead of the year on screen
   * comes with the next year it shows; a settled tree is grown again for it. */
  private heroFor(id: number): Promise<HeroMesh> | undefined {
    // A felled tree's worker is at its last year; the screen may not be yet.
    const at = this.felled.has(id) ? this.shownAge[id] : this.simAge[id];
    if (!this.live || at === this.goal(id)) return undefined;
    const waiting = this.heroWaiters.get(id);
    if (waiting) return waiting.promise;
    const { promise, resolve, reject } = Promise.withResolvers<HeroMesh>();
    this.heroWaiters.set(id, { promise, resolve, reject });
    return promise;
  }

  /** The display pack tree `id` is due at age `year`, if any. */
  private packFor(id: number, year: number): PackRequest | undefined {
    const { horizon } = this.trees[id];
    const treeId = this.treeIds[id];
    const resident = treeId !== undefined && !!this.renderer?.needsHeroRefresh(treeId);
    const hero = resident || this.heroWaiters.has(id) || this.heroHold.has(id);
    if (year < this.goal(id)) {
      if (this.mode === "jump") return undefined;
      const waiting = this.packing[id] + (this.ready.get(id)?.length ?? 0) >= (hero ? 1 : MAX_WAITING);
      // A Hero the page waits for comes with the next year; a resident one
      // is refreshed at its tree's own cadence, since its mesh is the
      // costliest thing a worker builds.
      const every = this.heroWaiters.has(id) || this.disturbed(id) || treeId === undefined
        ? 1 : packInterval(this.scales[treeId] ?? 0);
      if (waiting || year - this.packedAge[id] < every) return undefined;
    }
    this.packedAge[id] = year;
    return {
      fullWood: this.trees[id].fullWood || (year <= FULL_DETAIL_YEARS && year < horizon),
      passing: year < this.goal(id), hero,
    };
  }

  /** Starts the next year once every tree has taken the last one. */
  private pump(): void {
    while (this.live && !this.error && !this.inFlight && this.year < this.target) {
      const before = this.year++;
      if (this.renderer) this.scales = this.renderer.viewScales();
      const growing = this.trees.flatMap((_, id) =>
        !this.felled.has(id) && this.ageIn(id, this.year) > this.ageIn(id, before) ? [id] : []);
      // The whole year is sent before any of it returns, so every tree
      // grows under the crowns its neighbours had the year before.
      const ranked = this.byPriority(growing);
      for (const id of ranked) {
        const { family, placement } = this.trees[id];
        const age = this.ageIn(id, this.year);
        const nearby = this.neighbors[id].filter((j) => this.crowns[j]);
        this.inFlight++;
        this.pool.stepTree(
          id, family, age,
          nearby.length
            ? [placement, nearby.map((j) => [this.trees[j].placement, this.crowns[j]!])]
            : undefined,
        ).then(({ crown }) => {
          if (!this.live) return;
          this.simAge[id] = age;
          this.metrics.growthStepsSimulated++;
          // A tree felled while its year was out keeps neither crown nor pack.
          if (!this.felled.has(id)) this.crowns[id] = crown;
          if (--this.inFlight === 0) this.pump();
        }).catch((reason: unknown) => { this.error ??= reason; });
      }
      for (const id of ranked) this.pack(id, this.ageIn(id, this.year), () => !this.felled.has(id));
    }
  }

  private waiting(id: number): Pack[] {
    let packs = this.ready.get(id);
    if (!packs) this.ready.set(id, packs = []);
    return packs;
  }

  /** Places what the workers packed, most visible first, within the
   * frame's budget. Call once a frame. */
  frame(): void {
    if (!this.live) return;
    if (this.error) throw this.error;
    const { renderer } = this;
    if (!renderer) return;
    const begin = performance.now();
    // A tree stops waiting for the page once its Hero is up, or late.
    for (const [id, until] of this.heroHold) {
      if (begin >= until || renderer.needsHeroRefresh(this.treeIds[id]!)) this.heroHold.delete(id);
    }
    for (const id of this.byPriority([...this.ready.keys()])) {
      if (performance.now() - begin >= APPLY_BUDGET_MS) break;
      this.show(id, renderer);
    }
    this.metrics.packMs += performance.now() - begin;
  }

  /** Shows the oldest waiting year of tree `id`, if it may be shown yet. */
  private show(id: number, renderer: GrowthRenderer): void {
    const packs = this.ready.get(id)!;
    const pack = packs[0];
    const taken = () => {
      packs.shift();
      if (!packs.length) this.ready.delete(id);
    };
    const { family, placement, horizon } = this.trees[id];
    const settled = pack.age === this.goal(id);
    let treeId = this.treeIds[id];
    if (treeId === undefined) {
      treeId = this.treeIds[id] = renderer.addPackedTree(pack.packed, family, ...placement);
      this.sprouted?.(id, treeId);
      if (++this.metrics.treesSprouted === 1) {
        this.metrics.firstTreeMs = performance.now() - this.started;
        performance.mark("valley-first-tree");
      }
    } else {
      // The year it shows now must reach the screen before the next.
      if (this.shownStep[id] > this.metrics.growthStepsPresented) return;
      if (this.heroHold.has(id)) return;
      const resident = renderer.needsHeroRefresh(treeId);
      if (resident && !pack.hero) {
        // A resident Hero is replaced together with its far tree. The
        // tree's next year brings both; its last year is still the
        // session's own, so the worker can refine it now.
        if (!settled) taken();
        else if (!pack.refining) this.refine(id, pack);
        return;
      }
      if (resident && pack.hero) {
        // A Hero the page is bringing in goes first.
        if (!pack.staging && this.heroHold.size) return;
        pack.staging = true;
        if (!renderer.stageHero(treeId, pack.hero)) return;
      }
      renderer.updatePackedTree(treeId, pack.packed);
      if (resident) this.metrics.heroRefreshes++;
    }
    taken();
    this.shown(id, treeId, pack.age);
    if (pack.age === horizon) this.metrics.treesMature++;
    const waiter = this.heroWaiters.get(id);
    if (!waiter || !(pack.hero || settled)) return;
    this.heroWaiters.delete(id);
    if (pack.hero) {
      waiter.resolve({ bytes: pack.hero, age: pack.age });
      this.heroHold.set(id, performance.now() + HERO_LOOKAHEAD_S * 1000);
    } else {
      waiter.resolve(this.pool.refineNow(id));
    }
  }

  private refine(id: number, pack: Pack): void {
    pack.refining = true;
    this.pool.refineNow(id).then((hero) => {
      if (hero.age !== pack.age) throw new Error("Hero and growth years diverged");
      pack.hero = hero.bytes;
    }).catch((reason: unknown) => { this.error ??= reason; });
  }

  private shown(id: number, treeId: number, age: number): void {
    const { metrics } = this;
    metrics.growthStepsApplied += age - this.shownAge[id];
    metrics.packsApplied++;
    this.shownAge[id] = age;
    this.shownStep[id] = metrics.growthStepsApplied;
    this.placed.set(treeId, { id, age });
    metrics.meanTreeAge = metrics.growthStepsApplied / this.trees.length;
    if (age > metrics.maxTreeAge) {
      if (Math.floor(age / 10) > Math.floor(metrics.maxTreeAge / 10)) {
        performance.mark(`valley-year-${Math.floor(age / 10) * 10}`);
      }
      metrics.maxTreeAge = age;
    }
  }
}

/** Grows the valley live from seed: the workers simulate every year of
 * every tree as fast as they can, and each frame shows what they packed. */
export async function growValley(
  rendererReady: Promise<WebForestRenderer>,
  pool: LandscapeWorkerPool,
  count: LandscapeDensity,
  isCurrent: () => boolean,
  onProgress: (progress: LandscapeProgress | null) => void,
  specIds: PlacedTrees,
  metrics: GrowthMetrics,
  initialLoad: boolean,
  gifts: Promise<readonly ValleyGift[]> = Promise.resolve([]),
): Promise<boolean> {
  const started = performance.now();
  for (const mark of performance.getEntriesByType("mark")) {
    if (mark.name.startsWith("valley-")) performance.clearMarks(mark.name);
  }
  onProgress({ current: 0, total: count, label: "Growing the first trees…" });
  specIds.clear();
  pool.clear();
  // Cancelling this visit can reject the floor while gifts are still loading.
  let failure: unknown;
  const floor = pool.growFloor(count).catch((reason: unknown) => { failure = reason; });
  const specs = JSON.parse(WebForestRenderer.landscapeSpecsJson(count)) as LandscapeTreeSpec[];
  const neighbors = JSON.parse(WebForestRenderer.landscapeNeighborsJson(count, 25, 8)) as number[][];
  const trees = specs.map<GrowingTree>((spec) => {
    const family = presetById(STAND_PRESET[spec.stand].presetId);
    family.skeleton.seed = spec.seed;
    family.age = spec.age;
    applySlopeRootRetraction(family, spec);
    return {
      family: wire(family), placement: [spec.x, spec.y, spec.z, spec.yaw],
      horizon: spec.age, fullWood: spec.fullWood,
    };
  });
  // Gift trees grow after the natives, from their own family, under their crowns.
  const planted = placeGifts(await gifts);
  if (!isCurrent()) return false;
  trees.push(...planted.map(({ family, placement, gift }) => ({ family, placement, horizon: gift.age })));
  neighbors.push(...giftNeighbors(planted, specs));
  const lastYear = Math.max(...trees.map((tree) => tree.horizon));
  const total = trees.reduce((sum, tree) => sum + tree.horizon, 0);
  const growth = new ForestGrowth(pool, trees, neighbors, metrics, specIds);
  // The workers start on the first years while the renderer comes up.
  growth.growTo(lastYear);
  const floorReady = Promise.all([rendererReady, floor]).then(([renderer, bytes]) => {
    if (bytes && isCurrent()) renderer.setLandscapeFloorBytes(bytes);
  }).catch((reason: unknown) => { failure = reason; });
  const abandoned = () => {
    growth.stop();
    return false;
  };
  const renderer = await rendererReady;
  if (!isCurrent()) return abandoned();
  if (!initialLoad) renderer.clear();
  reserveValleyMaterials(renderer, specs, planted);
  renderer.loadLandscapeTerrain(count);
  renderer.clearUndergrowth();
  renderer.setCinemaGrade(true);
  growth.sprouted = (id, treeId) => {
    const gift = planted[id - specs.length];
    if (gift) void carveGift(renderer, treeId, gift.gift, isCurrent);
  };
  growth.attach(renderer);
  let lastHud = started;
  while (metrics.growthStepsPresented < total) {
    await new Promise(requestAnimationFrame);
    if (!isCurrent()) return abandoned();
    if (failure) throw failure;
    growth.frame();
    const now = performance.now();
    if (now - lastHud >= 100 || metrics.growthStepsPresented === total) {
      lastHud = now;
      onProgress({
        current: metrics.growthStepsApplied, total, annual: true,
        label: `Growing the forest · Year ${metrics.maxTreeAge} / ${lastYear}`,
      });
    }
  }
  await floorReady;
  if (!isCurrent()) return abandoned();
  if (failure) throw failure;
  // Growth refilled its holes as it went; settle what is left of them once.
  renderer.compactGrowthArenas();
  metrics.compactions = renderer.growthCompactions();
  metrics.growthMs = performance.now() - started;
  performance.mark("valley-mature");
  return true;
}
