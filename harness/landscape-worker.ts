import { loadModule } from "../src/browser/module";
import { WebTreeWorker } from "../src/browser/render/telperion_render.js";

export type WorkerRequest =
  | {
      readonly type: "grow";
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
      readonly type: "clear";
    };

export type WorkerResponse =
  | {
      readonly type: "mesh";
      readonly jobId: number;
      readonly buffer: ArrayBuffer;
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
      const bytes =
        msg.type === "grow"
          ? w.growCoarse(msg.specId, msg.familyJson, msg.foliagePrefix, msg.minWoodRadius)
          : w.refineHero(msg.specId);
      const transferable: ArrayBuffer =
        bytes.buffer instanceof ArrayBuffer &&
        bytes.byteOffset === 0 &&
        bytes.byteLength === bytes.buffer.byteLength
          ? bytes.buffer
          : bytes.slice().buffer;
      scope.postMessage({ type: "mesh", jobId, buffer: transferable }, [transferable]);
    })
    .catch((err: unknown) => {
      const message = err instanceof Error ? err.message : String(err);
      scope.postMessage({ type: "error", jobId, message });
    });
};
