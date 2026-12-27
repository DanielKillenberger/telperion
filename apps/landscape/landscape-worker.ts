import { loadModule } from "@telperion/render/module";
import { WebForestRenderer, WebTreeWorker } from "@telperion/render/bindings";

export interface CrownSummary {
  readonly center: [number, number, number];
  readonly radius: number;
  readonly half_height: number;
  readonly leaf_area: number;
  readonly extinction_k: number;
}

/** How a tree's year is packed for display. */
export interface PackRequest {
  /** Every twig is far wood, as a sapling's is. */
  readonly fullWood: boolean;
  /** Another year soon takes its place: a share of its leaves will do. */
  readonly passing: boolean;
  /** Also refine the year's full Hero mesh. */
  readonly hero: boolean;
}

/** One year of a tree: the age it took it to, and its neighbourhood then. */
export interface TreeYear {
  readonly targetAge: number;
  readonly neighborJson?: string;
}

/** All a tree's growth depends on: its family, and every year it took. */
export interface TreeHistory {
  readonly familyJson: string;
  readonly years: readonly TreeYear[];
}

export type WorkerRequest =
  | {
      /** The whole tree at once, as a coarse mesh (the one-shot valley). */
      readonly type: "grow";
      readonly jobId: number;
      readonly specId: number;
      readonly familyJson: string;
    }
  | {
      /** One simulated year. */
      readonly type: "step";
      readonly jobId: number;
      readonly specId: number;
      /** Empty once the worker holds the tree's session. */
      readonly familyJson: string;
      readonly targetAge: number;
      readonly neighborJson?: string;
      /** Grown again first: the tree stood, and no worker holds it. */
      readonly again?: TreeHistory;
    }
  | {
      /** The year the tree's session stands at, packed for display. */
      readonly type: "pack";
      readonly jobId: number;
      readonly specId: number;
      readonly pack: PackRequest;
      /** Grown again for this pack only: the tree stands. */
      readonly again?: TreeHistory;
    }
  | {
      readonly type: "refine";
      readonly jobId: number;
      readonly specId: number;
      /** Grown again for this mesh only: the tree stands. */
      readonly again?: TreeHistory;
    }
  | {
      /** The tree stands, or left the forest: its session goes. */
      readonly type: "release";
      readonly jobId: number;
      readonly specId: number;
    }
  | {
      readonly type: "floor";
      readonly jobId: number;
      readonly count: number;
    }
  | {
      readonly type: "clear";
    };

export type WorkerResponse =
  | {
      readonly type: "mesh";
      readonly jobId: number;
      readonly buffer: ArrayBuffer;
      readonly age?: number;
    }
  | {
      readonly type: "grown";
      readonly jobId: number;
      readonly crown: CrownSummary;
      readonly age: number;
    }
  | {
      readonly type: "packed";
      readonly jobId: number;
      readonly age: number;
      readonly packed: ArrayBuffer;
      readonly hero?: ArrayBuffer;
    }
  | {
      readonly type: "released";
      readonly jobId: number;
    }
  | {
      readonly type: "error";
      readonly jobId: number;
      readonly message: string;
    };

interface WorkerScope {
  onmessage: ((ev: MessageEvent<WorkerRequest>) => void) | null;
  postMessage(message: WorkerResponse, transfer?: Transferable[]): void;
}

const scope = globalThis as unknown as WorkerScope;

let workerPromise: Promise<WebTreeWorker> | null = null;

function ensureWorker(): Promise<WebTreeWorker> {
  workerPromise ??= loadModule().then(() => new WebTreeWorker());
  return workerPromise;
}

/** The bytes' own buffer when they fill it, so the reply moves them. */
function transferable(bytes: Uint8Array): ArrayBuffer {
  return bytes.buffer instanceof ArrayBuffer &&
    bytes.byteOffset === 0 &&
    bytes.byteLength === bytes.buffer.byteLength
    ? bytes.buffer
    : bytes.slice().buffer;
}

type RequestOf<K extends WorkerRequest["type"]> = Extract<WorkerRequest, { type: K }>;

/** Grows a tree that stood through every year it took, as it took them. */
function growAgain(w: WebTreeWorker, specId: number, { familyJson, years }: TreeHistory): void {
  for (const { targetAge, neighborJson } of years) {
    w.stepTreeYear(specId, familyJson, targetAge, neighborJson);
  }
}

function step(w: WebTreeWorker, msg: RequestOf<"step">): void {
  if (msg.again) growAgain(w, msg.specId, msg.again);
  const crown = JSON.parse(
    w.stepTreeYear(msg.specId, msg.familyJson, msg.targetAge, msg.neighborJson),
  ) as CrownSummary;
  const age = w.currentAge(msg.specId) ?? msg.targetAge;
  scope.postMessage({ type: "grown", jobId: msg.jobId, crown, age });
}

function pack(w: WebTreeWorker, { jobId, specId, pack, again }: RequestOf<"pack">): void {
  if (again) growAgain(w, specId, again);
  const packed = transferable(w.packTree(specId, pack.fullWood, pack.passing, pack.hero));
  const refined = w.takeHero();
  const hero = refined && transferable(refined);
  const age = w.currentAge(specId);
  if (age === undefined) throw new Error(`Tree ${specId} was packed without a session`);
  if (again) w.release(specId);
  scope.postMessage({ type: "packed", jobId, age, packed, hero }, hero ? [packed, hero] : [packed]);
}

scope.onmessage = (ev: MessageEvent<WorkerRequest>) => {
  const msg = ev.data;
  if (msg.type === "clear") {
    void ensureWorker().then((w) => w.clear());
    return;
  }
  const jobId = msg.jobId;
  void ensureWorker()
    .then((w) => {
      if (msg.type === "step") return step(w, msg);
      if (msg.type === "pack") return pack(w, msg);
      if (msg.type === "release") {
        w.release(msg.specId);
        return scope.postMessage({ type: "released", jobId });
      }
      let bytes: Uint8Array;
      let age: number | undefined;
      if (msg.type === "floor") {
        bytes = WebForestRenderer.landscapeFloorBytes(msg.count);
      } else if (msg.type === "refine") {
        if (msg.again) growAgain(w, msg.specId, msg.again);
        bytes = w.refineHero(msg.specId);
        age = w.currentAge(msg.specId);
        if (msg.again) w.release(msg.specId);
      } else {
        bytes = w.growPacked(msg.specId, msg.familyJson);
      }
      const buffer = transferable(bytes);
      scope.postMessage({ type: "mesh", jobId, age, buffer }, [buffer]);
    })
    .catch((err: unknown) => {
      const message = err instanceof Error ? err.message : String(err);
      scope.postMessage({ type: "error", jobId, message });
    });
};
