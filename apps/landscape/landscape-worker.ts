import { loadModule } from "../src/browser/module";
import { WebForestRenderer, WebTreeWorker } from "../src/browser/render/telperion_render.js";

export interface CrownSummary {
  readonly center: [number, number, number];
  readonly radius: number;
  readonly half_height: number;
  readonly leaf_area: number;
  readonly extinction_k: number;
}

export type WorkerRequest =
  | {
      readonly type: "grow";
      readonly targetAge?: number;
      readonly neighborJson?: string;
      readonly jobId: number;
      readonly specId: number;
      readonly familyJson: string;
      readonly foliagePrefix: number;
      readonly minWoodRadius: number;
    }
  | {
      readonly type: "refine";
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
      readonly crown: CrownSummary | null;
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

scope.onmessage = (ev: MessageEvent<WorkerRequest>) => {
  const msg = ev.data;
  if (msg.type === "clear") {
    void ensureWorker().then((w) => w.clear());
    return;
  }
  const jobId = msg.jobId;
  void ensureWorker()
    .then((w) => {
      let bytes: Uint8Array;
      let age: number | undefined;
      let crown: CrownSummary | null = null;
      if (msg.type === "floor") {
        bytes = WebForestRenderer.landscapeFloorBytes(msg.count);
      } else if (msg.type === "refine") {
        bytes = w.refineHero(msg.specId);
        age = w.currentAge(msg.specId);
      } else if (msg.targetAge === undefined) {
        bytes = w.growCoarse(msg.specId, msg.familyJson, msg.foliagePrefix, msg.minWoodRadius);
      } else {
        bytes = w.advanceTreeCoarse(
          msg.specId, msg.familyJson, msg.targetAge, msg.foliagePrefix,
          msg.minWoodRadius, msg.neighborJson,
        );
        crown = JSON.parse(w.takeCrownJson() ?? "null") as CrownSummary | null;
      }
      const transferable: ArrayBuffer =
        bytes.buffer instanceof ArrayBuffer &&
        bytes.byteOffset === 0 &&
        bytes.byteLength === bytes.buffer.byteLength
          ? bytes.buffer
          : bytes.slice().buffer;
      scope.postMessage({ type: "mesh", jobId, crown, age, buffer: transferable }, [transferable]);
    })
    .catch((err: unknown) => {
      const message = err instanceof Error ? err.message : String(err);
      scope.postMessage({ type: "error", jobId, message });
    });
};
