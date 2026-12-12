import type { CrownSummary, WorkerRequest, WorkerResponse } from "./landscape-worker";

export type Placement = [x: number, y: number, z: number, yaw: number];
type Neighborhood = [Placement, [Placement, CrownSummary][]];

export interface GrowthMesh {
  readonly bytes: Uint8Array;
  readonly crown: CrownSummary;
}

type Job<T = WorkerRequest> = T extends { jobId: number } ? Omit<T, "jobId"> : never;

export type HeroMesh = { bytes: Uint8Array; age: number };
export type PlacedTrees = Map<number, { id: number; age: number }>;

type WorkerMesh = { bytes: Uint8Array; age?: number; crown: CrownSummary | null };

interface PendingJob {
  request: Exclude<WorkerRequest, { type: "clear" }>;
  resolve: (mesh: WorkerMesh) => void;
  reject: (err: Error) => void;
}

/**
 * Pool of module Web Workers that run `GrowthSession` coarse generation and
 * retained-session Hero refinement off the browser render thread.
 */
export class LandscapeWorkerPool {
  private readonly workers: { worker: Worker; queue: PendingJob[] }[];
  private nextJobId = 1;
  private disposed = false;

  constructor(workerCount?: number) {
    const cores =
      typeof navigator !== "undefined" && typeof navigator.hardwareConcurrency === "number"
        ? navigator.hardwareConcurrency
        : 4;
    const count = workerCount ?? Math.min(6, Math.max(2, cores - 1));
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
        if (msg.type === "mesh") {
          job.resolve({ bytes: new Uint8Array(msg.buffer), crown: msg.crown, age: msg.age });
        } else {
          job.reject(new Error(msg.message));
        }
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

  growCoarse(
    specId: number,
    familyJson: string,
    foliagePrefix: number,
    minWoodRadius: number,
  ): Promise<Uint8Array> {
    return this.request({ type: "grow", specId, familyJson, foliagePrefix, minWoodRadius })
      .then(({ bytes }) => bytes);
  }

  async advanceTreeCoarse(
    specId: number,
    familyJson: string,
    targetAge: number,
    foliagePrefix: number,
    minWoodRadius: number,
    neighborhood?: Neighborhood,
  ): Promise<GrowthMesh> {
    const { bytes, crown } = await this.request({
      type: "grow", specId, familyJson, targetAge, foliagePrefix, minWoodRadius,
      neighborJson: JSON.stringify(neighborhood),
    });
    if (!crown) throw new Error("Missing growth crown");
    return { bytes, crown };
  }

  async refineHero(specId: number): Promise<HeroMesh> {
    const { bytes, age } = await this.request({ type: "refine", specId });
    if (age === undefined) throw new Error("Missing Hero age");
    return { bytes, age };
  }

  growFloor(count: number): Promise<Uint8Array> {
    return this.request({ type: "floor", count }).then(({ bytes }) => bytes);
  }

  private request(job: Job): Promise<WorkerMesh> {
    if (this.disposed) return Promise.reject(new Error("Worker pool disposed"));
    const jobId = this.nextJobId++;
    return new Promise((resolve, reject) => {
      const id = job.type === "floor" ? 0 : job.specId;
      const { worker, queue } = this.workers[id % this.size];
      // Only the head has crossed the worker boundary. Pass waiting years
      // of other trees, keeping same-session dependencies and Hero order.
      let at = queue.length;
      if (job.type === "refine") {
        while (at > 1) {
          const before = queue[at - 1].request;
          if (before.type !== "grow" || before.specId === id) break;
          at--;
        }
      }
      queue.splice(at, 0, { request: { ...job, jobId }, resolve, reject });
      if (at === 0) worker.postMessage(queue[0].request);
    });
  }

  clear(): void {
    if (this.disposed) return;
    this.cancel(new Error("Valley reset"));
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
