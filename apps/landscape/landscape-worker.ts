import { startModule } from "@telperion/render/module";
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
      /** What the tree's last pack left for this one (`takeWidths`). */
      readonly widths?: Float64Array;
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
      /** The page's compiled module, before anything runs. */
      readonly type: "module";
      readonly module?: WebAssembly.Module;
    }
  | {
      /** Answered once the module runs. */
      readonly type: "start";
      readonly jobId: number;
    }
  | {
      /** Hands a tree over whenever `to` names one, and keeps it. */
      readonly type: "lend";
      readonly to: MessagePort;
    }
  | {
      /** Fetches these trees from the worker whose place this one takes. */
      readonly type: "take";
      readonly jobId: number;
      readonly specIds: readonly number[];
      readonly from: MessagePort;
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
      readonly widths?: Float64Array;
    }
  | {
      readonly type: "grown";
      readonly jobId: number;
      readonly crown: CrownSummary;
      readonly age: number;
      readonly spare: number;
    }
  | {
      readonly type: "packed";
      readonly jobId: number;
      readonly age: number;
      readonly packed: ArrayBuffer;
      readonly hero?: ArrayBuffer;
      readonly widths?: Float64Array;
      /** Bytes of the worker's memory beyond the trees it holds. */
      readonly spare: number;
    }
  | {
      readonly type: "released";
      readonly jobId: number;
    }
  | {
      readonly type: "started" | "taken";
      readonly jobId: number;
    }
  | {
      readonly type: "error";
      readonly jobId: number;
      readonly message: string;
      /** The tree that could not be handed over. */
      readonly specId?: number;
    };

interface WorkerScope {
  onmessage: ((ev: MessageEvent<WorkerRequest>) => void) | null;
  postMessage(message: WorkerResponse, transfer?: Transferable[]): void;
}

const scope = globalThis as unknown as WorkerScope;

let workerPromise: Promise<WebTreeWorker> | null = null;
let compiled: (module?: WebAssembly.Module) => void;
const module = new Promise<WebAssembly.Module | undefined>(resolve => { compiled = resolve; });

function ensureWorker(): Promise<WebTreeWorker> {
  workerPromise ??= module.then(startModule).then(() => new WebTreeWorker());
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

/** The family of each tree this worker holds. */
const families = new Map<number, string>();

type RequestOf<K extends WorkerRequest["type"]> = Extract<WorkerRequest, { type: K }>;

/** Grows a tree that stood through every year it took, as it took them. */
function growAgain(w: WebTreeWorker, specId: number, { familyJson, years }: TreeHistory): void {
  for (const { targetAge, neighborJson } of years) {
    w.growYearAgain(specId, familyJson, targetAge, neighborJson);
  }
}

function step(w: WebTreeWorker, msg: RequestOf<"step">): void {
  const family = msg.familyJson || msg.again?.familyJson;
  if (family) families.set(msg.specId, family);
  if (msg.again) growAgain(w, msg.specId, msg.again);
  const crown = JSON.parse(
    w.stepTreeYear(msg.specId, msg.familyJson, msg.targetAge, msg.neighborJson),
  ) as CrownSummary;
  const age = w.currentAge(msg.specId) ?? msg.targetAge;
  scope.postMessage({ type: "grown", jobId: msg.jobId, crown, age, spare: w.spare() });
}

function pack(w: WebTreeWorker, { jobId, specId, pack, again }: RequestOf<"pack">): void {
  if (again) growAgain(w, specId, again);
  const packed = transferable(w.packTree(specId, pack.fullWood, pack.passing, pack.hero));
  const refined = w.takeHero(), widths = w.takeWidths();
  const hero = refined && transferable(refined);
  const age = w.currentAge(specId);
  if (age === undefined) throw new Error(`Tree ${specId} was packed without a session`);
  if (again) w.release(specId);
  const spare = w.spare();
  scope.postMessage({ type: "packed", jobId, age, packed, hero, widths, spare }, hero ? [packed, hero] : [packed]);
}

/** A tree whole, or why it cannot go; no state where the worker lacks it. */
type Lent = { state?: ArrayBuffer; familyJson: string } | { refused: string };
const reason = (err: unknown) => err instanceof Error ? err.message : String(err);

function lend(w: WebTreeWorker, to: MessagePort): void {
  to.onmessage = ({ data: specId }: MessageEvent<number>) => {
    try {
      const bytes = w.carryTree(specId), state = bytes && transferable(bytes);
      const lent: Lent = { state, familyJson: families.get(specId) ?? "" };
      to.postMessage(lent, state ? [state] : []);
    } catch (err) {
      to.postMessage({ refused: reason(err) } satisfies Lent);
    }
  };
}

async function take(w: WebTreeWorker, { jobId, specIds, from }: RequestOf<"take">): Promise<void> {
  for (const specId of specIds) {
    try {
      const lent = await new Promise<Lent>(resolve => {
        from.onmessage = ({ data }: MessageEvent<Lent>) => resolve(data);
        from.postMessage(specId);
      });
      if ("refused" in lent) throw new Error(lent.refused);
      if (!lent.state) continue;
      w.takeTree(specId, lent.familyJson, new Uint8Array(lent.state));
      families.set(specId, lent.familyJson);
    } catch (err) {
      return scope.postMessage({ type: "error", jobId, message: reason(err), specId });
    }
  }
  scope.postMessage({ type: "taken", jobId });
}

scope.onmessage = (ev: MessageEvent<WorkerRequest>) => {
  const msg = ev.data;
  if (msg.type === "module") return compiled(msg.module);
  if (msg.type === "clear") {
    void ensureWorker().then((w) => w.clear());
    return;
  }
  if (msg.type === "lend") {
    void ensureWorker().then((w) => lend(w, msg.to));
    return;
  }
  const jobId = msg.jobId;
  void ensureWorker()
    .then((w) => {
      if (msg.type === "step") return step(w, msg);
      if (msg.type === "pack") return pack(w, msg);
      if (msg.type === "release") {
        w.release(msg.specId);
        families.delete(msg.specId);
        return scope.postMessage({ type: "released", jobId });
      }
      if (msg.type === "start") return scope.postMessage({ type: "started", jobId });
      if (msg.type === "take") return take(w, msg);
      let bytes: Uint8Array;
      let age: number | undefined, widths: Float64Array | undefined;
      if (msg.type === "floor") {
        bytes = WebForestRenderer.landscapeFloorBytes(msg.count);
      } else if (msg.type === "refine") {
        if (msg.again) growAgain(w, msg.specId, msg.again);
        bytes = w.refineHero(msg.specId, msg.widths);
        age = w.currentAge(msg.specId);
        if (msg.again) w.release(msg.specId);
      } else {
        bytes = w.growPacked(msg.specId, msg.familyJson);
        widths = w.takeWidths();
        families.set(msg.specId, msg.familyJson);
      }
      const buffer = transferable(bytes);
      scope.postMessage({ type: "mesh", jobId, age, widths, buffer }, [buffer]);
    })
    .catch((err: unknown) => {
      scope.postMessage({ type: "error", jobId, message: reason(err) });
    });
};
