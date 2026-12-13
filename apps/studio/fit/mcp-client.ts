/* Studio's end of the hosted MCP relay (workers/mcp): one WebSocket from
 * this tab to the session's Durable Object. Every call runs through the Fit
 * session's own tools, so an AI client's edits share the timeline, the
 * citation guard and the export with manual and OpenRouter edits. */

import { PRESETS } from "telperion";
import type { Submitted, View } from "@telperion/render";
import { presetToParams } from "@telperion/render/family";
import { normalizeAge, SEED_MAX, type GrowerParams } from "@telperion/render/params";
import {
  base64Bytes, byteLength, CALL_TIMEOUT_MS, JSON_MAX, KEEPALIVE_MS, SCREENSHOT_MAX, SUBPROTOCOL,
  type Call, type Created, type Image, type Reply,
} from "../../../workers/mcp/src/protocol";
import { sourceTree } from "../trees";
import { applyPatch, changes, execute, type Step, type Tools } from "./tools";

export interface Host {
  tools: Tools;
  live(): { steps: Step[]; head: number; stats: Submitted | null; paired: boolean };
  view(): View;
  setView(view: View): void;
  /** Frames the camera on the next tree, as a preset or age change does by hand. */
  reframe(): void;
  notes(): string;
  /** False while the tab is hidden, where the browser pauses drawing. */
  visible(): boolean;
}

export type Status =
  | { kind: "connecting" }
  | { kind: "waiting" }
  | { kind: "working"; tool: Call["tool"] }
  | { kind: "applied"; step: number }
  | { kind: "offline"; reason: "disconnected" | "expired" | "replaced" };

const LOCAL = ["localhost", "127.0.0.1"];

/**
 * The MCP URL a visitor gives their AI client: the configured relay (its base
 * or its `/mcp` URL, e.g. the Worker's workers.dev host), else this origin's
 * `/mcp` (a Pages proxy), else the local `wrangler dev` relay.
 */
export function mcpUrl(configured: string | undefined, origin: string, hostname: string) {
  const base = configured?.trim().replace(/\/+$/, "");
  if (base) return base.endsWith("/mcp") ? base : base + "/mcp";
  return LOCAL.includes(hostname) ? "http://localhost:8787/mcp" : origin + "/mcp";
}

export async function startSession(mcp: string, signal?: AbortSignal): Promise<Created> {
  const response = await fetch(new URL("/api/mcp/sessions", mcp), { method: "POST", credentials: "omit", signal });
  const body = await response.json().catch(() => ({}));
  if (!response.ok) throw Error(body.error ?? `Could not start a live session (${response.status})`);
  // Connect to the relay that answered: behind a proxy or `wrangler dev`,
  // the Worker may name its route's host instead.
  const socket = new URL(`/api/mcp/sessions/${body.sessionCode}/ws`, mcp);
  socket.protocol = socket.protocol === "https:" ? "wss:" : "ws:";
  return { ...body, wsUrl: socket.href } as Created;
}

export function prompt(code: string, url: string, notes: string) {
  return [
    `Help me fit a tree in Telperion Tree Studio. Use the Telperion MCP server at ${url}`,
    `(add it as a custom connector or MCP server if you don't have it yet).`,
    `My live session code is ${code}. Start with telperion_get_tree, find trait paths with`,
    `telperion_search_traits, change a few rows at a time with telperion_patch_tree and`,
    `check each new screenshot. Cite a real source from my notes for any /traits/wood/ row;`,
    `never invent one.`,
    ...(notes.trim() ? ["", "My research notes:", notes.trim()] : []),
  ].join("\n");
}

/** A bounded WebP of the canvas, JPEG where WebP is not encoded. */
export function encode(canvas: HTMLCanvasElement) {
  for (const side of [1024, 768, 512]) {
    const scale = Math.min(1, side / Math.max(canvas.width, canvas.height));
    const small = canvas.ownerDocument.createElement("canvas");
    small.width = Math.max(1, Math.round(canvas.width * scale));
    small.height = Math.max(1, Math.round(canvas.height * scale));
    small.getContext("2d")!.drawImage(canvas, 0, 0, small.width, small.height);
    for (const type of ["image/webp", "image/jpeg"]) {
      const url = small.toDataURL(type, 0.8);
      if (url.startsWith(`data:${type};base64,`) && base64Bytes(url.slice(url.indexOf(",") + 1)) <= SCREENSHOT_MAX) return url;
    }
  }
  throw Error("capture-too-large");
}

const HINTS: Record<string, string> = {
  "unknown-row": "Find valid paths with telperion_search_traits.",
  "brief-row": "Change age and seed with telperion_set_view.",
  "wrong-kind": "Switch rows take true or false, count rows whole numbers, real rows numbers.",
  "out-of-bounds": "Keep the value inside the bounds telperion_search_traits gives.",
  "unsourced": "Pass citations: {\"<path>\": \"<source the user gave>\"}. Never invent one; ask the user for a source.",
  "empty-patch": "Give at least one path in patch.",
  "no-iteration": "Pick a step from telperion_get_tree's timeline.",
  "build-refused": "The generator refused this tree; revert or choose other values.",
  "stale-step": "The tree changed while this ran; call telperion_get_tree and try again.",
  "still-growing": "Studio is still growing this tree, or is on its Blend tab. An edit becomes a new step when its build finishes; call telperion_get_tree in a moment and do not send it again.",
  "pending": "An earlier edit is still growing; call telperion_get_tree in a moment.",
  "studio-hidden": "The Studio tab is in the background, where the browser pauses its drawing. Ask the user to keep Tree Studio visible, for example beside this chat, then try again.",
};

function explain(error: unknown) {
  const text = error instanceof Error ? error.message : String(error);
  const hint = HINTS[text.split(" ")[0]];
  return hint ? `${text.replace(/\.$/, "")}. ${hint}` : text;
}

const VIEWS: View[] = ["whole", "bare", "leaf"];

function describe(host: Host) {
  const { steps, head, stats } = host.live();
  const params = host.tools.params();
  const tree = sourceTree(params);
  return {
    species: params.library?.name ?? tree?.name ?? "Custom tree",
    preset: tree?.id ?? null,
    age: params.family.age,
    seed: params.seed,
    view: host.view(),
    step: head,
    edited: changes({ ...params, family: params.preset }, params),
    citations: steps[head]?.rows ?? {},
    metrics: stats && {
      heightM: Math.round((stats.bounds.max[1] - stats.bounds.min[1]) * 100) / 100,
      foliageInstances: stats.foliageInstances,
    },
    notes: host.notes().slice(0, 8000) || null,
    timeline: steps.slice(-8).map(({ iter, parent, note, set = {} }) => {
      const count = Object.keys(set).length;
      return { step: iter, parent, note, changed: count > 12 ? `${count} rows` : set };
    }),
  };
}

function view(host: Host, args: Record<string, unknown>) {
  const { preset, age, seed, view } = args;
  if ([preset, age, seed, view].every(v => v === undefined)) throw Error("empty-view · Give preset, age, seed or view");
  const current = host.tools.params();
  let next: GrowerParams = current;
  if (preset !== undefined) {
    const tree = PRESETS.find(p => p.id === preset);
    if (!tree) throw Error("unknown-preset · " + String(preset) + ". Use a slug from telperion_list_presets");
    next = { ...presetToParams(tree), seed: next.seed };
  }
  if (age !== undefined) {
    const years = typeof age === "number" ? normalizeAge(String(age)) : null;
    if (years === null) throw Error("bad-age · Age is a whole number of years from 1");
    next = { ...next, family: { ...next.family, age: years } };
  }
  if (seed !== undefined) {
    if (!Number.isInteger(seed) || (seed as number) < 0 || (seed as number) > SEED_MAX) throw Error("bad-seed · Seed is a whole number from 0 to " + SEED_MAX);
    next = { ...next, seed: seed as number };
  }
  if (view !== undefined && !VIEWS.includes(view as View)) throw Error("bad-view · View is whole, bare or leaf");
  return { next: next === current ? null : next, view: view as View | undefined, reframe: preset !== undefined || age !== undefined };
}

async function run(host: Host, call: Call) {
  const { tools } = host;
  const args = call.args;
  if (host.live().paired) throw Error("paired · Studio is paired with the local CLI bridge; ask the user to disconnect it");
  if (call.tool === "telperion_get_tree") return args.include_screenshot !== false;
  if (!host.visible()) throw Error("studio-hidden");
  switch (call.tool) {
    case "telperion_patch_tree": {
      const { citations } = args;
      if (citations !== undefined && (typeof citations !== "object" || !citations || Array.isArray(citations))) {
        throw Error("citations must be an object of path to source");
      }
      const note = typeof args.note === "string" && args.note.trim() ? args.note.trim().slice(0, 200) : "edit";
      const { params, rows } = applyPatch(tools.params(), args.patch as never, citations as never);
      await tools.apply(params, rows, "AI · " + note);
      return true;
    }
    case "telperion_set_view": {
      const change = view(host, args);
      if (change.reframe) host.reframe();
      if (change.next) {
        const said = Object.entries(args).filter(([k]) => k !== "view").map(([k, v]) => `${k} ${v}`).join(", ");
        await tools.apply(change.next, {}, "AI · " + said);
      }
      if (change.view) host.setView(change.view);
      return true;
    }
    case "telperion_revert_tree":
      await execute({ tool: "revert_to_step", step: args.step as number }, tools, tools.head());
      return true;
    default: throw Error("unknown-tool");
  }
}

function deadline<T>(work: Promise<T>, ms: number) {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const late = new Promise<never>((_, reject) => { timer = setTimeout(() => reject(Error("still-growing")), ms); });
  return Promise.race([work, late]).finally(() => clearTimeout(timer));
}

/** One relay call answered from the live session. */
export async function answer(host: Host, call: Call): Promise<Reply> {
  try {
    // Answer before the relay gives up, so a stuck build cannot hold the queue.
    const shoot = await deadline(run(host, call), CALL_TIMEOUT_MS - 2000);
    let image: Image | undefined;
    let missing = "";
    if (shoot && !host.visible()) missing = "unavailable: " + explain(Error("studio-hidden"));
    else if (shoot) {
      try {
        const url = await deadline(host.tools.capture(encode), 5000);
        image = { mimeType: url.slice(5, url.indexOf(";")), data: url.slice(url.indexOf(",") + 1) };
      } catch (error) {
        missing = "unavailable: " + explain(error);
      }
    }
    // Described after the capture's frames, so a new view has reached the props.
    const result: Record<string, unknown> = describe(host);
    if (missing) result.screenshot = missing;
    if (byteLength(JSON.stringify(result)) > JSON_MAX) result.timeline = "trimmed to fit 64 KiB";
    return { type: "result", id: call.id, ok: true, result, ...(image && { image }) };
  } catch (error) {
    return { type: "result", id: call.id, ok: false, error: explain(error) };
  }
}

interface Wire {
  readyState: number;
  send(data: string): void;
  close(code?: number): void;
  onopen: (() => void) | null;
  onmessage: ((event: { data: unknown }) => void) | null;
  onclose: ((event: { code: number }) => void) | null;
}

export type Open = (url: string, protocols: string[]) => Wire;
const browser: Open = (url, protocols) => new WebSocket(url, protocols) as unknown as Wire;

/** Connects this tab to its session; `close` ends it without a reconnect. */
export function connect(created: Created, host: Host, status: (status: Status) => void, open = browser) {
  status({ kind: "connecting" });
  const socket = open(created.wsUrl, [SUBPROTOCOL, created.hostToken]);
  let queue = Promise.resolve();
  let keepalive: ReturnType<typeof setInterval> | undefined;
  // Set once the socket closes either way: queued calls and late status stop.
  let ended = false;
  socket.onopen = () => {
    status({ kind: "waiting" });
    keepalive = setInterval(() => { if (socket.readyState === 1) socket.send("ping"); }, KEEPALIVE_MS);
  };
  socket.onmessage = ({ data }) => {
    if (typeof data !== "string" || data === "pong") return;
    let call: Call;
    try { call = JSON.parse(data); } catch { return; }
    if (call?.type !== "call") return;
    queue = queue.then(async () => {
      if (ended) return;
      status({ kind: "working", tool: call.tool });
      const reply = await answer(host, call);
      if (ended || socket.readyState !== 1) return;
      socket.send(JSON.stringify(reply));
      const edits = call.tool !== "telperion_get_tree" && reply.ok;
      status(edits ? { kind: "applied", step: host.live().head } : { kind: "waiting" });
    });
  };
  socket.onclose = ({ code }) => {
    clearInterval(keepalive);
    if (ended) return;
    ended = true;
    status({ kind: "offline", reason: code === 4000 ? "expired" : code === 4001 ? "replaced" : "disconnected" });
  };
  return {
    close() {
      ended = true;
      clearInterval(keepalive);
      socket.close(1000);
    },
  };
}
