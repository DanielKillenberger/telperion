/* Draws the maker's looks off every canvas, so a page in the background still
 * has its pictures. */
import { WebLook } from "@telperion/render/bindings";
import { loadModule } from "@telperion/render/module";
import type { Draw, Drawn } from "./wire";

/** The size of one picture of a look (`views::TILE`). */
const WIDE = 480, TALL = 600;
const scope = globalThis as unknown as { onmessage: (event: MessageEvent<Draw>) => void; postMessage(message: Drawn, transfer?: Transferable[]): void };
const opened = loadModule().then(() => WebLook.open());
let queue: Promise<unknown> = Promise.resolve();

async function done(ask: Draw): Promise<string | Uint8Array> {
  const look = await opened;
  if (ask.type === "picture") return look.picture(ask.at, ask.family, ask.whole, ask.bare, new Float64Array(ask.camera), WIDE, TALL);
  look.clear();
  let stood = "{}";
  // The first two decide how much room both need, and the last whether it bears.
  ask.trees.forEach((tree, at) => {
    const now = JSON.parse(look.stand(tree));
    stood = JSON.stringify(at < 2 ? now : { ...JSON.parse(stood), bears: now.bears });
  });
  return stood;
}

scope.onmessage = ({ data }) => {
  queue = queue.then(() => done(data)).then(
    value => scope.postMessage({ id: data.id, value }, typeof value === "string" ? [] : [value.buffer as ArrayBuffer]),
    error => scope.postMessage({ id: data.id, error: String(error?.message ?? error) }));
};
