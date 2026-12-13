/* The MCP endpoint: JSON-RPC 2.0 over Streamable HTTP, answered with JSON.
 * Stateless: every live tool names its Studio session code, so any client,
 * restarted or not, can drive the tab. */

import { listPresets } from "./catalogue";
import { buildEngineGapDraft, extractLiveSnapshot, getPrompt, PROMPTS, type StudioSnapshot, validateEngineGapArgs } from "./engine-gap";
import { normalizeCode, type LiveTool } from "./protocol";
import type { Outcome } from "./session";
import { INSTRUCTIONS, TOOLS } from "./tools";
import type { Env } from "./types";

const VERSIONS = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const ERRORS: Record<string, string> = {
  session_offline: "The Studio tab for this session is not connected. Ask the user to keep Tree Studio open on the AI Fit tab and press Reconnect.",
  unknown_session: "No live session has this code; it may have expired after 30 quiet minutes. Ask the user to press Start live session in Studio's AI Fit tab and give you the new code.",
  timeout: "The tab did not answer within 25 seconds; it may still be growing the tree. Call get_studio_state again in a moment.",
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

function formatRelayError(raw: string): string {
  const [kind] = raw.split(":");
  return ERRORS[kind] ? `${kind}: ${ERRORS[kind]}` : raw;
}

async function draftEngineGap(env: Env, args: Record<string, unknown>) {
  const validated = validateEngineGapArgs(args);
  if (!validated.ok) return failure(validated.message);
  let snapshot: StudioSnapshot | undefined;
  const rawCode = validated.data.session_code;
  if (rawCode !== undefined) {
    const code = normalizeCode(rawCode);
    if (!code) {
      snapshot = {
        status: "unavailable",
        session_code: rawCode,
        error: "invalid session_code format; expected XXXX-XXXX from Studio's AI Fit tab",
      };
    } else {
      try {
        const outcome = await relay(env, code, "get_studio_state", {});
        snapshot = outcome.ok
          ? extractLiveSnapshot(code, outcome.result)
          : { status: "unavailable", session_code: code, error: formatRelayError(outcome.error) };
      } catch (err) {
        snapshot = {
          status: "unavailable",
          session_code: code,
          error: (err as Error)?.message || "relay request failed",
        };
      }
    }
  }
  const draft = buildEngineGapDraft(validated.data, snapshot);
  return { content: [{ type: "text", text: JSON.stringify(draft) }] as Content[] };
}

async function callTool(env: Env, name: string, args: Record<string, unknown>) {
  if (name === "draft_engine_gap_issue") return draftEngineGap(env, args);
  const { session_code, ...rest } = args;
  // Official presets need no tab; community trees come from the tab's own site.
  if (name === "list_presets" && session_code === undefined) {
    if (rest.include_community) return failure("include_community needs a session_code: community trees are read by the Studio tab.");
    try { return { content: [{ type: "text", text: JSON.stringify(listPresets(rest)) }] as Content[] }; }
    catch (error) { return failure((error as Error).message); }
  }
  const code = normalizeCode(session_code);
  if (!code) return failure("session_code must look like K7M4-Q2P9: eight letters and digits from Studio's AI Fit tab.");
  const outcome = await relay(env, code, name as LiveTool, rest);
  if (!outcome.ok) return failure(formatRelayError(outcome.error));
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
        capabilities: { tools: { listChanged: false }, prompts: { listChanged: false } },
        serverInfo: { name: "telperion", title: "Telperion Tree Studio", version: "1.0.0" },
        instructions: INSTRUCTIONS,
      } });
    }
    case "ping": return reply(id, { result: {} });
    case "prompts/list": return reply(id, { result: { prompts: PROMPTS } });
    case "prompts/get": {
      const prompt = getPrompt(params?.name, params?.arguments);
      if (!prompt.ok) return error(id, -32602, prompt.message);
      return reply(id, { result: prompt.result });
    }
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
