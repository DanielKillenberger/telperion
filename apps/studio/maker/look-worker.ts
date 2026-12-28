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
  const bears: boolean[] = [];
  let size = {};
  // The first two decide how much room both need.
  ask.trees.forEach((tree, at) => {
    const { bears: has, ...room } = JSON.parse(look.stand(tree));
    bears.push(has);
    if (at < 2) size = room;
  });
  return JSON.stringify({ ...size, bears });
}

scope.onmessage = ({ data }) => {
  queue = queue.then(() => done(data)).then(
    value => scope.postMessage({ id: data.id, value }, typeof value === "string" ? [] : [value.buffer as ArrayBuffer]),
    error => scope.postMessage({ id: data.id, error: String(error?.message ?? error) }));
};
