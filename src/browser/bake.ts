/* The worker `bakeMaps` (`./maps`) runs: one core of its own, which draws one
 * bark or leaf after another and hands each pair of maps back. */
import { TreeEngine } from "./core";
import type { BakedMaps } from "./maps";

/** What the worker is asked: the inputs, the maps' edge in texels, and the
 * core's module where the page has compiled it already. */
export interface BakeRequest { inputs: readonly number[]; edge: number; module?: WebAssembly.Module }
export type BakeAnswer = BakedMaps | { error: string };

const worker = self as unknown as { onmessage: (event: { data: BakeRequest }) => void; postMessage(answer: BakeAnswer, moved?: ArrayBuffer[]): void };
let engine: Promise<TreeEngine> | undefined;

worker.onmessage = async ({ data: { inputs, edge, module } }) => {
  try {
    const baked = (await (engine ??= TreeEngine.create(module))).bake(inputs, edge);
    worker.postMessage(baked, baked.maps.map(map => map.buffer as ArrayBuffer));
  } catch (error) {
    worker.postMessage({ error: error instanceof Error ? error.message : String(error) });
  }
};
