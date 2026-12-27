/* The tree core on the server, which opens the trees the database holds. */
import core from "../src/browser/telperion.wasm";
import { TreeEngine } from "../src/browser/core";

let engine: TreeEngine | undefined;

/** The core, started by the first request that opens a tree. */
export async function opener(): Promise<TreeEngine> {
  return engine ??= await TreeEngine.create(core);
}
