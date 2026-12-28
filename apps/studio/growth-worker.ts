import { loadModule } from "@telperion/render/module";
import { phonePreview } from "./explore/phone-memory";
import init, { WebStudioWorker } from "@telperion/render/bindings";
import type { CutOutcome } from "@telperion/render/environment";
import {
  validateGrowthRequest,
  type GrowthWorkerRequest,
  type GrowthWorkerResponse,
} from "./growth-protocol";

/* ------------------------------------------------------------------ *
 * STUDIO GROWTH WEB WORKER
 *
 * Runs all CPU botanical growth, environment pruning cuts, mass grid
 * binning, and wind limb-map construction off the main WebGPU render
 * thread, transferring packed STP1 / WPK1 buffers zero-copy.
 * ------------------------------------------------------------------ */

interface WorkerScope {
  name: string;
  onmessage: ((ev: MessageEvent<unknown>) => void) | null;
  postMessage(message: GrowthWorkerResponse, transfer?: Transferable[]): void;
}

const scope = globalThis as unknown as WorkerScope;

let workerPromise: Promise<WebStudioWorker> | null = null;
let chain: Promise<void> = Promise.resolve();

async function start() {
  if (scope.name !== "phone-preview") return loadModule();
  const response = await fetch(new URL("../../packages/render/telperion-render.wasm", import.meta.url));
  if (!response.ok) throw Error("Could not load the phone preview module");
  await init({ module_or_path: phonePreview(new Uint8Array(await response.arrayBuffer())) });
}

function ensureWorker(): Promise<WebStudioWorker> {
  workerPromise ??= start().then(
    () => new WebStudioWorker(),
    (error) => {
      workerPromise = null;
      throw error;
    },
  );
  return workerPromise;
}

function transferable(bytes: Uint8Array): ArrayBuffer {
  return bytes.buffer instanceof ArrayBuffer &&
    bytes.byteOffset === 0 &&
    bytes.byteLength === bytes.buffer.byteLength
    ? bytes.buffer
    : bytes.slice().buffer;
}

function handle(worker: WebStudioWorker, msg: GrowthWorkerRequest): void {
  if (msg.type === "release") {
    worker.release();
    return;
  }
  const { requestId } = msg;
  try {
    switch (msg.type) {
      case "build": {
        const bytes = worker.build(msg.familyWire, msg.includeWindMaps);
        const buffer = transferable(bytes);
        scope.postMessage({ type: "packet", requestId, buffer }, [buffer]);
        return;
      }
      case "measure": {
        scope.postMessage({ type: "measured", requestId, metricsJson: worker.measure(msg.familyWire) });
        return;
      }
      case "glimpse": {
        scope.postMessage({ type: "measured", requestId, metricsJson: worker.glimpse(msg.familyWire) });
        return;
      }
      case "beginGrowth": {
        const horizon = worker.beginGrowth(msg.familyWire);
        scope.postMessage({ type: "begun", requestId, horizon });
        return;
      }
      case "setObstacles": {
        worker.setObstacles(msg.obstaclesJson);
        scope.postMessage({ type: "ok", requestId });
        return;
      }
      case "growTo": {
        const committed = worker.growTo(msg.age);
        scope.postMessage({ type: "ok", requestId, committed });
        return;
      }
      case "cut": {
        const outcome = JSON.parse(worker.cut(msg.regionJson)) as CutOutcome;
        scope.postMessage({ type: "cut", requestId, outcome });
        return;
      }
      case "step": {
        const bytes = worker.step(
          msg.at,
          msg.unfolding,
          msg.includeWindMaps,
          msg.includePickWood,
        );
        const buffer = transferable(bytes);
        const committed = worker.committed();
        const horizon = worker.horizon();
        const rawPick = msg.includePickWood ? worker.takePickWood() : undefined;
        const pickBuffer = rawPick ? transferable(rawPick) : undefined;
        const transfer: Transferable[] = pickBuffer ? [buffer, pickBuffer] : [buffer];
        scope.postMessage(
          {
            type: "packet",
            requestId,
            buffer,
            committed,
            horizon,
            ...(pickBuffer !== undefined && { pickBuffer }),
          },
          transfer,
        );
        return;
      }
    }
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    // A trap leaves the module broken; anything else is the generator's own answer.
    scope.postMessage({ type: "error", requestId, message, ...(error instanceof WebAssembly.RuntimeError && { fault: true }) });
  }
}

scope.onmessage = (ev: MessageEvent<unknown>) => {
  const msg = validateGrowthRequest(ev.data);
  if (msg === null) {
    const raw = ev.data as { requestId?: unknown } | null;
    if (typeof raw?.requestId === "number" && Number.isSafeInteger(raw.requestId) && raw.requestId >= 1) {
      scope.postMessage({
        type: "error",
        requestId: raw.requestId,
        message: "Malformed studio growth worker request.",
      });
    }
    return;
  }
  // Serialize execution on one promise chain so messages arriving while Wasm
  // initializes always execute strictly in arrival order.
  chain = chain.then(async () => {
    try {
      const worker = await ensureWorker();
      handle(worker, msg);
    } catch (error) {
      if (msg.type === "release") return;
      const message = error instanceof Error ? error.message : String(error);
      scope.postMessage({ type: "error", requestId: msg.requestId, message, fault: true });
    }
  });
};
