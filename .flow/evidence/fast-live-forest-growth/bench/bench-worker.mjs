// One tree worker on a node thread: the step handler of
// apps/landscape/landscape-worker.ts over the same Wasm module, and the old
// path's year (`advance`: step, mesh and wire) to measure it against.
import { readFileSync } from "node:fs";
import { parentPort } from "node:worker_threads";
import { initSync, WebTreeWorker } from "../../../../packages/render/render/telperion_render.js";

initSync({
  module: readFileSync(new URL("../../../../packages/render/telperion-render.wasm", import.meta.url)),
});
const trees = new WebTreeWorker();
const own = (bytes) => bytes.buffer;

parentPort.on("message", (msg) => {
  if (msg.type === "clear") return trees.clear();
  const { jobId } = msg;
  try {
    // The valley floor is no part of growth; the counting forest drops it.
    if (msg.type === "floor") {
      return parentPort.postMessage({ type: "mesh", jobId, buffer: new ArrayBuffer(0) });
    }
    if (msg.type === "refine") {
      const buffer = own(trees.refineHero(msg.specId));
      return parentPort.postMessage({ type: "mesh", jobId, buffer, age: trees.currentAge(msg.specId) }, [buffer]);
    }
    if (msg.type === "advance") {
      const full = msg.targetAge <= 12;
      const buffer = own(trees.advanceTreeCoarse(
        msg.specId, msg.familyJson, msg.targetAge, full ? 1 : 0.3, full ? 0 : 0.014, msg.neighborJson,
      ));
      const crown = JSON.parse(trees.takeCrownJson());
      return parentPort.postMessage({ type: "mesh", jobId, buffer, crown }, [buffer]);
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
