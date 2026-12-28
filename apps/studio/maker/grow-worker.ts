/* Grows one tree after another and measures each: one of the maker's hands. */
import init, { grown } from "./wasm/telperion_maker_wasm.js";
import type { Grow, Grown } from "./wire";

const scope = globalThis as unknown as { onmessage: (event: MessageEvent) => void; postMessage(message: Grown): void };
let ready: Promise<unknown>;
scope.onmessage = async ({ data }: MessageEvent<WebAssembly.Module | Grow>) => {
  if (data instanceof WebAssembly.Module) { ready = init({ module_or_path: data }); return; }
  try {
    await ready;
    scope.postMessage({ id: data.id, measures: grown(data.tree, data.sparing) ?? null });
  } catch { scope.postMessage({ id: data.id, measures: null, broken: true }); }
};
