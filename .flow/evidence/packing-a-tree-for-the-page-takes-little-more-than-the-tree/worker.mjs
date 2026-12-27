// The worker's Wasm memory, step by step, for one tree:
//   node worker.mjs <rows.json> [module directory]
// The steps are the page's: glimpse, then build of the same text. Prints MiB of
// Wasm memory after each, the packet's size and its digest.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const [tree, dir = 'packages/render/render'] = process.argv.slice(2);
const at = pathToFileURL(`${resolve(dir)}/`);
const glue = await import(new URL('telperion_render.js', at));
const { memory } = await glue.default({ module_or_path: readFileSync(new URL('telperion_render_bg.wasm', at)) });
const mib = () => +(memory.buffer.byteLength / 2 ** 20).toFixed(1);

const text = readFileSync(tree, 'utf8');
const worker = new glue.WebStudioWorker(), out = { tree, start: mib() };
let since = performance.now();
const seen = JSON.parse(worker.glimpse(text));
out.glimpsed = mib();
out.glimpseMs = Math.round(performance.now() - since);
since = performance.now();
const packet = worker.build(text, false);
out.packed = mib();
out.packMs = Math.round(performance.now() - since);
out.packet = +(packet.byteLength / 2 ** 20).toFixed(1);
out.ratio = +((out.packed - out.glimpsed) / out.packet).toFixed(2);
out.sha = createHash('sha256').update(packet).digest('hex').slice(0, 16);
if (process.env.SEEN) out.seen = seen;
console.log(JSON.stringify(out));
