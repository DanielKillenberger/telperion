/* The Telperion MCP relay: `/mcp` for AI clients, `/api/mcp/sessions` for
 * the Studio tab. Served from its own workers.dev host, or reached through
 * the Pages site's forwarding functions (docs/remote-mcp-deploy.md). */

import { fileGap, type Gap, type Proof } from "./gap";
import { judge, type Case } from "./judge";
import { handle } from "./mcp";
import { ASK_MAX, byteLength, JSON_MAX, newCode, type Created } from "./protocol";
import { Quota } from "./quota";
import { sha256, StudioSession } from "./session";
import type { Env } from "./types";

export { Quota, StudioSession };

const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "POST, GET, OPTIONS",
  "Access-Control-Allow-Headers": "Content-Type, Accept, Authorization, Mcp-Session-Id, MCP-Protocol-Version",
};

const json = (body: unknown, status: number) => Response.json(body, { status });
const rpcError = (code: number, message: string, status: number) =>
  json({ jsonrpc: "2.0", id: null, error: { code, message } }, status);

async function mcp(request: Request, env: Env) {
  if (request.method !== "POST") {
    return new Response("This MCP endpoint takes JSON-RPC over POST.", { status: 405, headers: { Allow: "POST" } });
  }
  if (Number(request.headers.get("Content-Length") ?? 0) > JSON_MAX) return rpcError(-32600, "Request body over 64 KiB", 413);
  const text = await request.text();
  if (byteLength(text) > JSON_MAX) return rpcError(-32600, "Request body over 64 KiB", 413);
  // 1e400 parses to Infinity and would reach the tab as null, which clears an optional row.
  let finite = true;
  let message;
  try {
    message = JSON.parse(text, (_, value) => {
      if (typeof value === "number" && !Number.isFinite(value)) finite = false;
      return value;
    });
  } catch { return rpcError(-32700, "Parse error", 400); }
  if (!finite) return rpcError(-32600, "Invalid Request: numbers must be finite", 400);
  return handle(env, message);
}

function token() {
  const bytes = crypto.getRandomValues(new Uint8Array(32));
  return btoa(String.fromCharCode(...bytes)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

async function create(request: Request, env: Env) {
  if (request.method !== "POST") return json({ error: "Use POST" }, 405);
  if (!env.CREATE_LIMIT) return json({ error: "CREATE_LIMIT rate-limit binding missing; see docs/remote-mcp-deploy.md" }, 500);
  const address = request.headers.get("CF-Connecting-IP") ?? "unknown";
  if (!(await env.CREATE_LIMIT.limit({ key: address })).success) {
    return json({ error: "Too many new sessions from this address. Wait a minute and try again." }, 429);
  }
  const url = new URL(request.url);
  const hostToken = token();
  const tokenHash = await sha256(hostToken);
  for (let attempt = 0; attempt < 3; attempt++) {
    const sessionCode = newCode();
    const stub = env.SESSIONS.get(env.SESSIONS.idFromName(sessionCode));
    const response = await stub.fetch(new Request("https://session/create", {
      method: "POST", body: JSON.stringify({ tokenHash }),
    }));
    if (response.status === 409) continue;
    const { expiresAt } = await response.json() as { expiresAt: number };
    const ws = (url.protocol === "https:" ? "wss://" : "ws://") + url.host;
    return json({
      sessionCode, hostToken, expiresAt,
      wsUrl: `${ws}/api/mcp/sessions/${sessionCode}/ws`,
      mcpUrl: `${url.origin}/mcp`,
    } satisfies Created, 201);
  }
  return json({ error: "Could not allocate a session code" }, 503);
}

/** What only this server may do for a tab: ask the judge, or file a gap. The
 *  tab shows its host token, which no AI client ever sees. */
async function ask(request: Request, env: Env, code: string, what: "judge" | "gap") {
  if (request.method !== "POST") return json({ error: "Use POST" }, 405);
  const token = request.headers.get("Authorization")?.replace(/^Bearer /, "") ?? "";
  const session = env.SESSIONS.get(env.SESSIONS.idFromName(code));
  const { allowed } = await (await session.fetch(new Request("https://session/allow", {
    method: "POST", body: JSON.stringify({ token }),
  }))).json() as { allowed: boolean };
  if (!allowed) return json({ error: "Wrong host token" }, 403);
  const address = request.headers.get("CF-Connecting-IP") ?? "unknown";
  if (!(await env.CREATE_LIMIT?.limit({ key: "ask " + address }))?.success) return json({ error: "Too many requests. Wait a minute and try again." }, 429);
  if (Number(request.headers.get("Content-Length") ?? 0) > ASK_MAX) return json({ error: "Request body over 2 MiB" }, 413);
  const text = await request.text();
  if (byteLength(text) > ASK_MAX) return json({ error: "Request body over 2 MiB" }, 413);
  const who = await sha256(address);
  try {
    const body = JSON.parse(text);
    return json(what === "judge" ? await judge(env, body as Case, who)
      : await fileGap(env, (body as { gap: Gap }).gap, (body as { proof: Proof }).proof, who), 200);
  } catch (error) {
    console.error(error);
    return json({ error: "The request could not be read" }, 400);
  }
}

export async function route(request: Request, env: Env): Promise<Response> {
  const path = new URL(request.url).pathname.replace(/\/$/, "");
  const socket = path.match(/^\/api\/mcp\/sessions\/([0-9A-Z]{4}-[0-9A-Z]{4})\/ws$/);
  if (socket) return env.SESSIONS.get(env.SESSIONS.idFromName(socket[1])).fetch(request);
  if (request.method === "OPTIONS") return new Response(null, { status: 204, headers: CORS });
  const asked = path.match(/^\/api\/mcp\/sessions\/([0-9A-Z]{4}-[0-9A-Z]{4})\/(judge|gap)$/);
  const response = asked ? await ask(request, env, asked[1], asked[2] as "judge" | "gap") : path === "/mcp" ? await mcp(request, env)
    : path === "/api/mcp/sessions" ? await create(request, env)
    : json({ error: "Not found" }, 404);
  const headers = new Headers(response.headers);
  for (const [name, value] of Object.entries(CORS)) headers.set(name, value);
  return new Response(response.body, { status: response.status, headers });
}

export default { fetch: route };
