// One tree worker on a Node worker_thread for scripts/world-growth-bench.ts:
// mirrors apps/landscape/landscape-worker.ts over packages/render/telperion-render.wasm.
import { readFileSync } from "node:fs";
import { parentPort } from "node:worker_threads";
import { initSync, WebTreeWorker } from "../packages/render/render/telperion_render.js";

initSync({
  module: readFileSync(new URL("../packages/render/telperion-render.wasm", import.meta.url)),
});
const trees = new WebTreeWorker();
const own = (bytes) => bytes.buffer;

parentPort.on("message", (msg) => {
  if (msg.type === "clear") return trees.clear();
  const { jobId } = msg;
  try {
    if (msg.type === "floor") {
      return parentPort.postMessage({ type: "mesh", jobId, buffer: new ArrayBuffer(0) });
    }
    if (msg.type === "refine") {
      const buffer = own(trees.refineHero(msg.specId));
      return parentPort.postMessage({ type: "mesh", jobId, buffer, age: trees.currentAge(msg.specId) }, [buffer]);
    }
    const crown = JSON.parse(trees.stepTreeYear(msg.specId, msg.familyJson, msg.targetAge, msg.neighborJson));
    const { pack } = msg;
    const packed = pack && own(trees.packTree(msg.specId, pack.foliagePrefix, pack.minWoodRadius, pack.fullWood));
    const hero = pack?.hero ? own(trees.refineHero(msg.specId)) : undefined;
    parentPort.postMessage(
      { type: "grown", jobId, crown, age: trees.currentAge(msg.specId), packed, hero },
      [packed, hero].filter(Boolean),
    );
  } catch (error) {
    parentPort.postMessage({ type: "error", jobId, message: String(error?.message ?? error) });
  }
});
