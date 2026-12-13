/* The MCP endpoint: JSON-RPC 2.0 over Streamable HTTP, answered with JSON.
 * Stateless: every live tool names its Studio session code, so any client,
 * restarted or not, can drive the tab. */

import { groups, listPresets, searchTraits } from "./catalogue";
import { normalizeCode, type LiveTool } from "./protocol";
import type { Outcome } from "./session";
import type { Env } from "./types";

const VERSIONS = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS = `Telperion grows trees botanically in the user's browser. The user opens Tree Studio, starts a live session in the AI Fit tab and gives you a code like K7M4-Q2P9.
1. Call telperion_get_tree with that code to see the tree, its edited traits, notes and a screenshot.
2. Find real trait paths with telperion_search_traits; never guess a path.
3. Change a few rows at a time with telperion_patch_tree and look at the new screenshot before the next change.
4. Rows under /traits/wood/ need a citation from a real source the user gave; never invent one.
5. telperion_revert_tree returns to any earlier step; telperion_set_view switches preset, age, seed or view.`;

const code = { type: "string", description: "The live session code shown in Studio's AI Fit tab, e.g. K7M4-Q2P9." };
const TOOLS = [
  {
    name: "telperion_search_traits",
    title: "Search tree traits",
    description: "Search Telperion's parameter catalogue for the trait paths telperion_patch_tree accepts, with bounds, unit, meaning and where each row lies dormant.",
    inputSchema: { type: "object", properties: {
      query: { type: "string", description: "Words to match, e.g. 'leaf colour' or 'trunk lean'." },
      group: { type: "string", enum: groups, description: "Limit to one panel group." },
      limit: { type: "integer", minimum: 1, maximum: 40, description: "Rows to return, 10 by default." },
    } },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "telperion_list_presets",
    title: "List species presets",
    description: "List the built-in species presets a Studio tree can start from.",
    inputSchema: { type: "object", properties: {} },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "telperion_get_tree",
    title: "Inspect the live tree",
    description: "Read the user's live Studio tree: species, age, seed, view, edited traits, metrics, research notes, recent timeline steps and, by default, a screenshot of the WebGPU viewport.",
    inputSchema: { type: "object", required: ["session_code"], properties: {
      session_code: code,
      include_screenshot: { type: "boolean", description: "Attach a viewport screenshot; true by default." },
    } },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "telperion_patch_tree",
    title: "Edit the live tree",
    description: "Set trait rows on the live tree. Studio validates every path and value, regrows the tree on screen, adds a reversible timeline step and returns the new state and screenshot. Rows under /traits/wood/ need a citation.",
    inputSchema: { type: "object", required: ["session_code", "patch", "note"], properties: {
      session_code: code,
      patch: { type: "object", additionalProperties: { type: ["number", "boolean", "null"] },
        description: "Trait paths from telperion_search_traits to values, e.g. {\"/traits/form/shootMaxM\": 0.6}. null clears an optional row." },
      note: { type: "string", description: "One short line for the timeline saying why." },
      citations: { type: "object", additionalProperties: { type: "string" },
        description: "Source per /traits/wood/ path, taken from the user's research; never invented." },
    } },
    annotations: { readOnlyHint: false, destructiveHint: false, idempotentHint: false, openWorldHint: false },
  },
  {
    name: "telperion_set_view",
    title: "Switch preset, age, seed or view",
    description: "Start from another species preset, or change the tree's age, seed or the drawn view (whole, bare, leaf), and return the newly rendered screenshot. A preset, age or seed change is a timeline step. Old trees take longer to grow.",
    inputSchema: { type: "object", required: ["session_code"], properties: {
      session_code: code,
      preset: { type: "string", description: "A slug from telperion_list_presets." },
      age: { type: "integer", minimum: 1, description: "Age in whole years." },
      seed: { type: "integer", minimum: 0, maximum: 4294967295, description: "Specimen seed." },
      view: { type: "string", enum: ["whole", "bare", "leaf"], description: "whole tree, bare wood, or one leaf." },
    } },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "telperion_revert_tree",
    title: "Revert to a timeline step",
    description: "Return the live tree to an earlier timeline step (see telperion_get_tree's timeline) and return the state and screenshot. Later steps stay in the timeline.",
    inputSchema: { type: "object", required: ["session_code", "step"], properties: {
      session_code: code,
      step: { type: "integer", minimum: 0, description: "Timeline step number." },
    } },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
];

const ERRORS: Record<string, string> = {
  session_offline: "The Studio tab for this session is not connected. Ask the user to keep Tree Studio open on the AI Fit tab and press Reconnect.",
  unknown_session: "No live session has this code; it may have expired after 30 quiet minutes. Ask the user to press Start live session in Studio's AI Fit tab and give you the new code.",
  timeout: "The tab did not answer within 25 seconds; it may still be growing the tree. Call telperion_get_tree again in a moment.",
};

type Content = { type: "text"; text: string } | { type: "image"; data: string; mimeType: string };
const failure = (text: string) => ({ content: [{ type: "text", text }] as Content[], isError: true });

async function relay(env: Env, code: string, tool: LiveTool, args: Record<string, unknown>): Promise<Outcome> {
  const stub = env.SESSIONS.get(env.SESSIONS.idFromName(code));
  const response = await stub.fetch(new Request("https://session/call", {
    method: "POST", body: JSON.stringify({ tool, args }),
  }));
  return response.json();
}

async function callTool(env: Env, name: string, args: Record<string, unknown>) {
  try {
    if (name === "telperion_search_traits") return { content: [{ type: "text", text: JSON.stringify(searchTraits(args)) }] };
    if (name === "telperion_list_presets") return { content: [{ type: "text", text: JSON.stringify(listPresets()) }] };
  } catch (error) {
    return failure((error as Error).message);
  }
  const { session_code, ...rest } = args;
  const code = normalizeCode(session_code);
  if (!code) return failure("session_code must look like K7M4-Q2P9: eight letters and digits from Studio's AI Fit tab.");
  const outcome = await relay(env, code, name as LiveTool, rest);
  if (!outcome.ok) {
    const [kind] = outcome.error.split(":");
    return failure(ERRORS[kind] ? `${kind}: ${ERRORS[kind]}` : outcome.error);
  }
  const content: Content[] = [{ type: "text", text: JSON.stringify({ session_code: code, ...outcome.result }) }];
  if (outcome.note) content.push({ type: "text", text: outcome.note });
  if (outcome.image) content.push({ type: "image", ...outcome.image });
  return { content };
}

interface Message { jsonrpc?: unknown; id?: unknown; method?: unknown; params?: Record<string, unknown> }
const reply = (id: unknown, body: object) => Response.json({ jsonrpc: "2.0", id, ...body });
const error = (id: unknown, code: number, message: string, status = 200) =>
  Response.json({ jsonrpc: "2.0", id, error: { code, message } }, { status });

/** One JSON-RPC message in, one response out; notifications get 202. */
export async function handle(env: Env, message: Message): Promise<Response> {
  if (!message || typeof message !== "object" || Array.isArray(message) || message.jsonrpc !== "2.0") {
    return error(null, -32600, "Invalid Request: send one JSON-RPC 2.0 object", 400);
  }
  const { id, method, params } = message;
  // A response from the client needs no answer; a notification gets none.
  if (method === undefined && ("result" in message || "error" in message)) return new Response(null, { status: 202 });
  const named = typeof id === "string" || typeof id === "number";
  if (typeof method !== "string") return error(named ? id : null, -32600, "Invalid Request: method must be a string", 400);
  if (id === undefined) return new Response(null, { status: 202 });
  if (!named) return error(null, -32600, "Invalid Request: id must be a string or number", 400);
  if (params !== undefined && (typeof params !== "object" || params === null || Array.isArray(params))) {
    return error(id, -32602, "Invalid params: params must be an object");
  }
  switch (method) {
    case "initialize": {
      const asked = params?.protocolVersion;
      return reply(id, { result: {
        protocolVersion: VERSIONS.includes(asked as string) ? asked : VERSIONS[0],
        capabilities: { tools: { listChanged: false } },
        serverInfo: { name: "telperion", title: "Telperion Tree Studio", version: "1.0.0" },
        instructions: INSTRUCTIONS,
      } });
    }
    case "ping": return reply(id, { result: {} });
    case "tools/list": return reply(id, { result: { tools: TOOLS } });
    case "tools/call": {
      const name = params?.name;
      const args = params?.arguments ?? {};
      if (typeof name !== "string" || !TOOLS.some(t => t.name === name)) return error(id, -32602, `Unknown tool: ${String(name)}`);
      if (typeof args !== "object" || Array.isArray(args)) return error(id, -32602, "arguments must be an object");
      return reply(id, { result: await callTool(env, name, args as Record<string, unknown>) });
    }
    default: return error(id, -32601, `Method not found: ${method}`);
  }
}
