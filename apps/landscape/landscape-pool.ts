import type { CrownSummary, PackRequest, WorkerRequest, WorkerResponse } from "./landscape-worker";

export type Placement = [x: number, y: number, z: number, yaw: number];
/** A tree's own placement, then each neighbour's placement and latest crown. */
export type Neighborhood = [Placement, [Placement, CrownSummary][]];

/** One simulated year of a tree. */
export interface GrownYear {
  readonly crown: CrownSummary;
  readonly age: number;
}

/** A tree's year packed for display, and its Hero mesh when it was asked. */
export interface PackedYear {
  readonly age: number;
  readonly packed: Uint8Array;
  readonly hero?: Uint8Array;
}

type Job<T = WorkerRequest> = T extends { jobId: number } ? Omit<T, "jobId"> : never;

export type HeroMesh = { bytes: Uint8Array; age: number };
export type PlacedTrees = Map<number, { id: number; age: number }>;

type Reply = Exclude<WorkerResponse, { type: "error" }>;
type ReplyTo<K extends Reply["type"]> = Extract<Reply, { type: K }>;

interface PendingJob {
  request: Exclude<WorkerRequest, { type: "clear" }>;
  resolve: (reply: Reply) => void;
  reject: (err: Error) => void;
}

/** Most workers a pool starts. Each is a whole Wasm instance holding its
 * trees' sessions, and the render thread shows what all of them pack. */
const MAX_WORKERS = 12;

/**
 * Pool of module Web Workers that hold every tree's `GrowthSession`: they
 * step its years, pack the years the page shows and refine its Hero mesh,
 * all off the browser render thread.
 */
export class LandscapeWorkerPool {
  private readonly workers: { worker: Worker; queue: PendingJob[] }[];
  /** Trees whose session a worker already holds: their family is not resent. */
  private readonly begun = new Set<number>();
  /** The worker each dealt tree lives on (`assign`). */
  private readonly owner = new Map<number, number>();
  private nextJobId = 1;
  private disposed = false;
  /** A growing forest answers for the Hero meshes of its unsettled trees,
   * whose sessions run ahead of the year on screen (`ForestGrowth`). */
  heroSource: ((specId: number) => Promise<HeroMesh> | undefined) | null = null;

  constructor(workerCount?: number) {
    const cores =
      typeof navigator !== "undefined" && typeof navigator.hardwareConcurrency === "number"
        ? navigator.hardwareConcurrency
        : 4;
    const count = workerCount ?? Math.min(MAX_WORKERS, Math.max(2, cores - 1));
    this.workers = Array.from({ length: count }, () => {
      const worker = new Worker(new URL("./landscape-worker.ts", import.meta.url), {
        type: "module",
      });
      const queue: PendingJob[] = [];
      worker.onmessage = (ev: MessageEvent<WorkerResponse>) => {
        const msg = ev.data;
        const job = queue[0];
        if (job?.request.jobId !== msg.jobId) return; // reply from a cleared valley
        queue.shift();
        if (queue.length) worker.postMessage(queue[0].request);
        if (msg.type === "error") job.reject(new Error(msg.message));
        else job.resolve(msg);
      };
      worker.onerror = (ev: ErrorEvent) => {
        const err = new Error(ev.message || "Tree worker crashed");
        this.cancel(err);
      };
      return { worker, queue };
    });
  }

  get size(): number {
    return this.workers.length;
  }

  private cancel(err: Error): void {
    for (const { queue } of this.workers) {
      for (const job of queue) job.reject(err);
      queue.length = 0;
    }
  }

  /** Deals trees to the workers, heaviest first and back and forth, so
   * each holds an even share of the ones that grow longest: late in a
   * forest's growth those are the only work left, and a year takes as long
   * as its busiest worker. Call before a tree's first step; a tree not dealt
   * goes by its id. */
  assign(heaviestFirst: readonly number[]): void {
    const { size } = this;
    heaviestFirst.forEach((specId, i) => {
      const turn = i % (2 * size);
      this.owner.set(specId, turn < size ? turn : 2 * size - 1 - turn);
    });
  }

  growPacked(specId: number, familyJson: string): Promise<Uint8Array> {
    return this.request<"mesh">({ type: "grow", specId, familyJson })
      .then(({ buffer }) => new Uint8Array(buffer));
  }

  /** Grows tree `specId` to `targetAge` under its neighbours' crowns. */
  async stepTree(
    specId: number,
    familyJson: string,
    targetAge: number,
    neighborhood?: Neighborhood,
  ): Promise<GrownYear> {
    const known = this.begun.has(specId);
    this.begun.add(specId);
    const { crown, age } = await this.request<"grown">({
      type: "step", specId, targetAge,
      familyJson: known ? "" : familyJson,
      neighborJson: neighborhood && JSON.stringify(neighborhood),
    });
    return { crown, age };
  }

  /** Packs the year tree `specId` stands at once the steps already asked of
   * it are done. A step asked later waits for the pack. */
  async packYear(specId: number, pack: PackRequest): Promise<PackedYear> {
    const { age, packed, hero } = await this.request<"packed">({ type: "pack", specId, pack });
    return { age, packed: new Uint8Array(packed), hero: hero && new Uint8Array(hero) };
  }

  /** The full mesh of the year tree `specId` shows. */
  refineHero(specId: number): Promise<HeroMesh> {
    return this.heroSource?.(specId) ?? this.refineNow(specId);
  }

  /** The full mesh of the year the worker's session stands at. */
  async refineNow(specId: number): Promise<HeroMesh> {
    const { buffer, age } = await this.request<"mesh">({ type: "refine", specId });
    if (age === undefined) throw new Error("Missing Hero age");
    return { bytes: new Uint8Array(buffer), age };
  }

  growFloor(count: number): Promise<Uint8Array> {
    return this.request<"mesh">({ type: "floor", count })
      .then(({ buffer }) => new Uint8Array(buffer));
  }

  private request<K extends Reply["type"]>(job: Job): Promise<ReplyTo<K>> {
    if (this.disposed) return Promise.reject(new Error("Worker pool disposed"));
    const jobId = this.nextJobId++;
    return new Promise<Reply>((resolve, reject) => {
      const id = job.type === "floor" ? 0 : job.specId;
      const { worker, queue } = this.workers[this.owner.get(id) ?? id % this.size];
      // Only the head has crossed the worker boundary. Pass waiting years
      // of other trees, keeping same-session dependencies and Hero order.
      let at = queue.length;
      if (job.type === "refine") {
        while (at > 1) {
          const before = queue[at - 1].request;
          const passes = before.type !== "floor" && before.type !== "refine";
          if (!passes || before.specId === id) break;
          at--;
        }
      }
      queue.splice(at, 0, { request: { ...job, jobId }, resolve, reject });
      if (at === 0) worker.postMessage(queue[0].request);
    }) as Promise<ReplyTo<K>>;
  }

  clear(): void {
    if (this.disposed) return;
    this.cancel(new Error("Valley reset"));
    this.begun.clear();
    this.owner.clear();
    this.heroSource = null;
    const req: WorkerRequest = { type: "clear" };
    for (const { worker } of this.workers) {
      worker.postMessage(req);
    }
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    this.cancel(new Error("Worker pool disposed"));
    for (const { worker } of this.workers) {
      worker.terminate();
    }
  }
}

export const HERO_SPACING_MS = 45;
export const HERO_LOOKAHEAD_S = 0.8;

// A prewarm may be too small to displace any resident indefinitely.
// Let it hold the decoder only for the prediction window, then drain
// one result even if the entire ready queue belongs to the old view.
export function nextHeroIndex(
  ready: readonly { treeId: number }[],
  renderer: { hasPendingHeroes(): boolean; wantedHeroes(): Uint32Array },
  elapsedMs: number,
  movingUploadCostMs = 0,
): number {
  if (!ready.length || elapsedMs < HERO_SPACING_MS) return -1;
  // During motion, budget a tenth of main-thread time for decoding and
  // drawing new meshes. Always allow progress by the next prediction.
  if (elapsedMs < HERO_LOOKAHEAD_S * 1000 &&
      (elapsedMs < movingUploadCostMs * 10 || renderer.hasPendingHeroes())) return -1;
  const nearest = renderer.wantedHeroes().find(id => ready.some(m => m.treeId === id));
  return Math.max(0, ready.findIndex(m => m.treeId === nearest));
}

// The worker can be one summer ahead of the displayed tree, or the
// displayed tree can advance while a result waits for upload budget.
export function discardMismatchedHeroes(
  ready: { treeId: number; age: number }[], placed: PlacedTrees,
) {
  for (let i = ready.length - 1; i >= 0; i--) {
    if (placed.get(ready[i].treeId)?.age !== ready[i].age) ready.splice(i, 1);
  }
}
