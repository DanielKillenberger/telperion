/* Studio's end of the hosted MCP relay (workers/mcp): one WebSocket from
 * this tab to the session's Durable Object. The tools themselves run in
 * mcp-tools.ts, through the Fit session, the stage and the draft. */

import {
  base64Bytes, byteLength, CALL_TIMEOUT_MS, JSON_MAX, KEEPALIVE_MS, SCREENSHOT_MAX, SUBPROTOCOL,
  type Call, type Created, type Image, type Reply,
} from "../../../workers/mcp/src/protocol";
import { run, STEPS, type Host } from "./mcp-tools";

export type { Host } from "./mcp-tools";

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
    `Help me fit a tree in Telperion Tree Studio and publish it. Use the Telperion MCP server at ${url}`,
    `(add it as a custom connector or MCP server if you don't have it yet).`,
    `My live session code is ${code}. Start with get_studio_state and capture_view, read rows with`,
    `get_dials, change a few rows at a time with apply_patch and capture_view after each change.`,
    `Record sources with add_research and cite a real source from my notes for any /traits/wood/ row;`,
    `never invent one. Name the tree with set_tree_metadata and publish with publish_to_library.`,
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
  "unknown-row": "Find valid paths with get_dials.",
  "brief-row": "Change age and seed with set_tree_basics.",
  "wrong-kind": "Switch rows take true or false, count rows whole numbers, real rows numbers.",
  "out-of-bounds": "Keep the value inside the bounds get_dials gives.",
  "unsourced": "Pass source or citations: {\"<path>\": \"<source the user gave>\"}. Never invent one; ask the user for a source.",
  "empty-patch": "Give at least one path in set.",
  "no-iteration": "Pick a step from get_timeline.",
  "build-refused": "The generator refused this tree; revert or choose other values.",
  "stale-step": "The tree changed while this ran; call get_studio_state and try again.",
  "still-growing": "Studio is still growing this tree, or is on its Blend tab. An edit becomes a new step when its build finishes; call get_studio_state in a moment and do not send it again.",
  "still-publishing": "Studio is still drawing the portrait and posting the tree; call get_studio_state in a moment, where publish.published shows the link. Do not publish again.",
  "pending": "An earlier edit or publication is still running; call get_studio_state in a moment.",
  "two-trees": "Studio is showing the Two Trees in place of the tree being fitted. Ask the user to press Back to Studio, then try again.",
  "studio-hidden": "The Studio tab is in the background, where the browser pauses its drawing. Ask the user to keep Tree Studio visible, for example beside this chat, then try again.",
  "not-ready": "Set the missing names with set_tree_metadata and cite guarded rows with add_research, then publish again.",
};

function explain(error: unknown) {
  const text = error instanceof Error ? error.message : String(error);
  const hint = HINTS[text.split(" ")[0]];
  return hint ? `${text.replace(/\.$/, "")}. ${hint}` : text;
}

function deadline<T>(work: Promise<T>, ms: number, late: string) {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const lapse = new Promise<never>((_, reject) => { timer = setTimeout(() => reject(Error(late)), ms); });
  return Promise.race([work, lapse]).finally(() => clearTimeout(timer));
}

/** One relay call answered from the live session. */
export async function answer(host: Host, call: Call): Promise<Reply> {
  try {
    // Answer before the relay gives up, so a stuck build cannot hold the queue.
    const late = call.tool === "publish_to_library" ? "still-publishing" : "still-growing";
    const { result, image: shoot } = await deadline(run(host, call.tool, call.args), CALL_TIMEOUT_MS - 2000, late);
    const reply: Record<string, unknown> = { ...result };
    let image: Image | undefined;
    if (shoot) {
      try {
        const url = await deadline(host.tools.capture(encode), 5000, "still-growing");
        image = { mimeType: url.slice(5, url.indexOf(";")), data: url.slice(url.indexOf(",") + 1) };
      } catch (error) {
        reply.screenshot = "unavailable: " + explain(error);
      }
    }
    if (Array.isArray(reply.steps) && byteLength(JSON.stringify(reply)) > JSON_MAX) {
      // A long timeline keeps its newest steps.
      const steps = [...reply.steps];
      while (steps.length && byteLength(JSON.stringify({ ...reply, steps })) > JSON_MAX - 128) steps.shift();
      Object.assign(reply, { steps, omitted: (reply.steps as unknown[]).length - steps.length });
    }
    return { type: "result", id: call.id, ok: true, result: reply, ...(image && { image }) };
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
      const edits = STEPS.includes(call.tool) && reply.ok;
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
