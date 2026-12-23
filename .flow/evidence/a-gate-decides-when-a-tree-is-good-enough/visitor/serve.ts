/* A Studio for one visitor's AI, without a browser: the real relay handler (workers/mcp), the real
 * Studio tools (apps/studio/fit), real trees from the package, pictures from the native stills.
 * Nothing leaves the machine and nothing can be published. Its own files go to <folder>/server.
 *
 *   node visitor/serve.bundle.mjs <port> <folder> <today|rules|check>
 *
 * POST /  one JSON-RPC message, answered as the hosted relay would, pictures included. GET /  the server's instructions and tool list, as a client receives them. */
import { execFile } from "node:child_process";
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { promisify } from "node:util";
import { handle } from "../../../../workers/mcp/src/mcp";
import { INSTRUCTIONS, TOOLS } from "../../../../workers/mcp/src/tools";
import { run, STEPS } from "../../../../apps/studio/fit/mcp-tools";
import { fakeStudio } from "../../../../apps/studio/fit/testing";
import { toFamily } from "@telperion/render/family";
import { initializeTreeCore } from "../../../../dist/telperion.js";
import { LEAF_WORDS } from "../../../../src/browser/leaf";
import { check, CHECK_INSTRUCTIONS, CHECK_TOOL, RULES_INSTRUCTIONS, type Measured } from "./check";

const [port, visit, arm] = process.argv.slice(2);
const folder = visit + "/server";
const ROOT = process.cwd();
mkdirSync(folder, { recursive: true });
const engine = await initializeTreeCore();
const sh = promisify(execFile);
const log = (row: object) => appendFileSync(folder + "/log.jsonl", JSON.stringify({ at: new Date().toISOString(), ...row }) + "\n");

const bare = (family: any, seed: number) => {
  const { id, name, note, ...rest } = structuredClone(family);
  rest.skeleton.seed = seed;
  return rest;
};
interface Built { seed: number; height_m: number; spread_m: number; leaves: number; flowers: number; buildMs: number; bounds: any }
const built = new Map<string, Built>();
function measure(params: any, seed = params.seed): Built {
  const family = bare(toFamily(params), seed);
  const key = JSON.stringify(family);
  const known = built.get(key);
  if (known) return known;
  const start = Date.now();
  const tree: any = engine.build(family, { structure: true, foliage: true, mask: false });
  const { values: v } = tree.structure;
  const min = [Infinity, Infinity, Infinity], max = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < v.length; i += 6) for (let k = 0; k < 3; k++) {
    min[k] = Math.min(min[k], v[i + k]);
    max[k] = Math.max(max[k], v[i + k]);
  }
  for (let k = 0; k < 3; k++) {
    min[k] = Math.min(min[k], tree.foliage?.bounds?.min[k] ?? Infinity);
    max[k] = Math.max(max[k], tree.foliage?.bounds?.max[k] ?? -Infinity);
  }
  const leaves = (tree.foliage?.leaves.length ?? 0) / LEAF_WORDS;
  const got = { seed, height_m: max[1] - min[1], spread_m: Math.max(max[0] - min[0], max[2] - min[2]),
    leaves, flowers: (tree.organ?.leaves.length ?? 0) / LEAF_WORDS, buildMs: Date.now() - start, bounds: { min, max } };
  built.set(key, got);
  return got;
}

/** The core's own measurements, which the browser cannot read today: trunk, crown base, leaf length. */
async function core(params: any, seed: number): Promise<Measured> {
  const m = measure(params, seed), at = `${folder}/measure-${seed}-${Date.now()}`;
  writeFileSync(at + ".json", JSON.stringify(bare(toFamily(params), seed)));
  await sh(ROOT + "/target/ci/examples/species_measure", ["--case", "s:oregon-white-oak:ordinary:" + seed, "--family", at + ".json", "--output", at + ".jsonl"]).catch(() => 0);
  const found = readFileSync(at + ".jsonl", "utf8").split("\n").filter(Boolean).map(line => JSON.parse(line).metrics).find(Boolean) ?? {};
  return { ...m, trunk_m: found.dbh_m?.value ?? 0, crown_base_m: found.crown_base_m?.value ?? 0, leaf_length_m: found.foliage_length_m?.median ?? 0 };
}

const studio = fakeStudio();
const { host } = studio;
const stats = () => {
  const m = measure(host.tools.params());
  return { foliageInstances: m.leaves, floretInstances: m.flowers, bounds: m.bounds, buildMs: m.buildMs } as any;
};
const live = host.live;
// An edit the core refuses never becomes a step, as in Studio (session.ts, apply).
const apply = host.tools.apply;
host.tools.apply = async (params: any, ...rest: any[]) => { measure(params); return (apply as any)(params, ...rest); };
host.live = () => ({ ...live(), stats: stats() });
// The camera frames this tree, as the stage does.
const framed = () => {
  if (host.view() === "leaf") return { target: [0, 0, 0], yaw: .4, elevation: .3, distance: .3, closest: .05, furthest: 2 } as any;
  const { min, max } = measure(host.tools.params()).bounds;
  const reach = Math.max(max[1] - min[1], max[0] - min[0], max[2] - min[2]);
  return { target: [0, (max[1] + min[1]) / 2, 0], yaw: .4, elevation: .12, distance: reach * 1.6, closest: Math.max(.6, reach * .05), furthest: reach * 8 } as any;
};
host.frame = () => host.look(framed());
host.reframe = () => host.look(framed());
host.reframe();

let shot = 0;
/** One still, through the graphics lock, as the bytes the relay hands on. */
async function draw() {
  const params: any = host.tools.params();
  const family = bare(toFamily(params), params.seed);
  const orbit: any = host.camera();
  const n = ++shot, at = `${folder}/shot-${String(n).padStart(2, "0")}`;
  writeFileSync(at + ".json", JSON.stringify(family));
  const { min, max } = measure(params).bounds;
  const height = max[1] - min[1];
  const leaf = host.view() === "leaf";
  const camera = leaf ? {} : { azimuth: ((orbit.yaw * 180 / Math.PI) % 360 + 360) % 360, elevation: Math.min(80, Math.max(0, orbit.elevation * 180 / Math.PI)),
    distance: orbit.distance, targetHeight: Math.min(1, Math.max(0, (orbit.target[1] - min[1]) / height)) };
  await sh("flock", ["/tmp/telperion-gpu.lock", ROOT + "/target/ci/examples/headless", "--preset", "ordinary", "--seed", String(params.seed), "--family", at + ".json",
    "--out", at + ".png", "--size", "768x768", "--camera", JSON.stringify(camera), ...(host.view() === "whole" ? [] : ["--view", host.view()]), "--no-figure"], { timeout: 1_800_000, maxBuffer: 1 << 26 });
  await sh("magick", [at + ".png", "-quality", "85", at + ".jpg"]);
  return readFileSync(at + ".jpg").toString("base64");
}

let looked: string[] = [];
const session = { idFromName: (name: string) => name, get: () => ({ async fetch(request: Request) {
  const { tool, args } = await request.json() as any;
  try {
    const before = live().head;
    const { result, image } = await run(host, tool, args);
    if ((STEPS as readonly string[]).includes(tool) && live().head !== before) looked = [];
    if (tool === "capture_view" || tool === "set_view") looked.push(typeof args.camera === "string" ? args.camera : args.view ?? "own camera");
    return Response.json(image ? { ok: true, result, image: { mimeType: "image/jpeg", data: await draw() } } : { ok: true, result });
  } catch (error) { return Response.json({ ok: false, error: (error as Error).message }); }
} }) };

const instructions = arm === "rules" ? INSTRUCTIONS + RULES_INSTRUCTIONS : arm === "check" ? INSTRUCTIONS + CHECK_INSTRUCTIONS : INSTRUCTIONS;
const tools = (arm === "check" ? [...TOOLS, CHECK_TOOL] : TOOLS).filter((t: any) => t.name !== "publish_to_library");

createServer(async (request, response) => {
  if (request.method === "GET") return response.end(JSON.stringify({ instructions, tools }, null, 1));
  let body = "";
  for await (const part of request) body += part;
  const message = JSON.parse(body);
  const { name, arguments: args } = message.params ?? {};
  let answer: any;
  if (name === "check_tree" && arm === "check") {
    try {
      const params: any = host.tools.params();
      const measured = await Promise.all([params.seed, params.seed + 1, params.seed + 2].map(seed => core(params, seed)));
      answer = { jsonrpc: "2.0", id: message.id, result: { content: [{ type: "text", text: JSON.stringify(check(args ?? {}, measured, looked, params)) }] } };
    } catch (error) { answer = { jsonrpc: "2.0", id: message.id, result: { isError: true, content: [{ type: "text", text: (error as Error).message }] } }; }
  } else if (name === "publish_to_library") {
    answer = { jsonrpc: "2.0", id: message.id, result: { isError: true, content: [{ type: "text", text: "Publishing is switched off in this Studio." }] } };
  } else answer = await (await handle({ SESSIONS: session } as any, message)).json();
  const size = Buffer.byteLength(JSON.stringify(answer));
  log({ tool: name, args, bytes: size, error: answer.result?.isError ? answer.result.content[0].text : undefined, head: live().head });
  writeFileSync(folder + "/tree.json", JSON.stringify({ family: bare(toFamily(host.tools.params()), (host.tools.params() as any).seed), draft: host.draft() }));
  response.end(JSON.stringify(answer));
}).listen(+port, "127.0.0.1", () => console.log("ready", port, arm));
