/* The two maps a bark or a leaf is drawn with up close, baked off the page's
 * own thread. */
import type { BakeAnswer, BakeRequest } from "./bake";
import { compiledCore } from "./core";

/** Two RGBA8 maps `edge` texels a side, each with its mips one after the other
 * down to one texel. A bark's first holds its slope across and along, its
 * height and its cavity, a leaf's its slope, its relief and its depth of
 * tissue; the second holds what tints them. */
export interface BakedMaps { edge: number; maps: [Uint8Array, Uint8Array] }

interface Job { request: BakeRequest; done(maps: BakedMaps): void; failed(error: Error): void }
const jobs: Job[] = [];
let worker: Worker | undefined;

/** Bakes the maps `inputs` describe (`TreeOutput.maps`) in a worker, one pair
 * after another; the worker and its memory go when none is left to bake. */
export function bakeMaps(inputs: readonly number[], edge: number): Promise<BakedMaps> {
  return new Promise((done, failed) => {
    jobs.push({ request: { inputs, edge, module: compiledCore() }, done, failed });
    if (jobs.length === 1) next();
  });
}

function next(): void {
  const [job] = jobs;
  if (!job) {
    worker?.terminate();
    worker = undefined;
    return;
  }
  const settle = (answer: BakeAnswer) => {
    jobs.shift();
    if ("error" in answer) job.failed(Error(`Baking a tree's maps failed: ${answer.error}`));
    else job.done(answer);
    next();
  };
  try {
    // The literal names the file for a consumer's bundler, as the core's Wasm is named.
    worker ??= new Worker(new URL("./bake.ts", import.meta.url), { type: "module" });
    worker.onmessage = ({ data }: MessageEvent<BakeAnswer>) => settle(data);
    worker.onerror = event => {
      worker = undefined;
      settle({ error: event.message || "its worker did not start" });
    };
    worker.postMessage(job.request);
  } catch (error) {
    settle({ error: error instanceof Error ? error.message : String(error) });
  }
}
