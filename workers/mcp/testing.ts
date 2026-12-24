import { route } from "./src/index";
import type { Created } from "./src/protocol";
import { Quota } from "./src/quota";
import { StudioSession } from "./src/session";
import type { Env, Socket, State } from "./src/types";
import { connect, type Open, type Status } from "../../apps/studio/fit/mcp-client";
import { fakeStudio } from "../../apps/studio/fit/testing";

/* For the tests: the relay, its Durable Objects and Studio's client, wired in memory: the
 * Worker routes real Requests, the object runs on a stand-in state, and
 * the tab's WebSocket is a pair of in-process ends. */

class ServerEnd implements Socket {
  closed?: number;
  deliver?: (message: string) => void;
  hangup?: (code: number) => void;
  send(message: string) { this.deliver?.(message); }
  close(code = 1000) { if (this.closed === undefined) { this.closed = code; this.hangup?.(code); } }
}

class FakeState implements State {
  data = new Map<string, unknown>();
  alarm?: number;
  sockets: ServerEnd[] = [];
  storage = {
    get: async <T>(key: string) => structuredClone(this.data.get(key)) as T | undefined,
    put: async (key: string, value: unknown) => { this.data.set(key, structuredClone(value)); },
    deleteAll: async () => { this.data.clear(); },
    setAlarm: async (time: number) => { this.alarm = time; },
  };
  acceptWebSocket(socket: Socket) { this.sockets.push(socket as ServerEnd); }
  getWebSockets() { return this.sockets.filter(s => s.closed === undefined); }
}

export function world({ limit = 10 } = {}) {
  const objects = new Map<string, { state: FakeState; object: StudioSession }>();
  let accepted: ServerEnd | null = null;
  const at = (name: string) => {
    if (!objects.has(name)) {
      const state = new FakeState();
      const object = new StudioSession(state, {}, protocol => {
        accepted = new ServerEnd();
        return { server: accepted, response: new Response(null, { headers: { "Sec-WebSocket-Protocol": protocol } }) };
      });
      objects.set(name, { state, object });
    }
    return objects.get(name)!;
  };
  const quotas = new Map<string, Quota>();
  const quota = (name: string) => {
    if (!quotas.has(name)) quotas.set(name, new Quota(new FakeState()));
    return quotas.get(name)!;
  };
  let quotaTurn: Promise<Response> = Promise.resolve(new Response());
  let used = 0;
  const env: Env = {
    SESSIONS: { idFromName: name => name, get: id => ({ fetch: request => at(id as string).object.fetch(request) }) },
    // One request after another, as the object's storage gates hold them.
    QUOTAS: { idFromName: name => name, get: id => ({ fetch: request => quotaTurn = quotaTurn.then(() => quota(id as string).fetch(request)) }) },
    CREATE_LIMIT: { limit: async () => ({ success: ++used <= limit }) },
  };
  const fetch = (path: string, init?: RequestInit) => route(new Request("https://telperion.test" + path, init), env);
  const rpc = async (method: string, params?: object, id: unknown = 1) => {
    const response = await fetch("/mcp", { method: "POST", body: JSON.stringify({ jsonrpc: "2.0", id, method, params }),
      headers: { "Content-Type": "application/json", Accept: "application/json, text/event-stream" } });
    return response.json();
  };
  const call = async (name: string, args: object) => (await rpc("tools/call", { name, arguments: args })).result;
  // The browser's WebSocket, opened through the Worker's own upgrade route.
  const open: Open = (url, protocols) => {
    const wire = {
      readyState: 0, onopen: null as (() => void) | null,
      onmessage: null as ((e: { data: unknown }) => void) | null,
      onclose: null as ((e: { code: number }) => void) | null,
      send(data: string) { void at(code).object.webSocketMessage(server!, data); },
      close(code = 1000) { server?.close(code); },
    };
    const code = url.match(/sessions\/([^/]+)\/ws/)![1];
    let server: ServerEnd | null = null;
    void route(new Request(url.replace(/^ws/, "http"), {
      headers: { Upgrade: "websocket", "Sec-WebSocket-Protocol": protocols.join(", ") },
    }), env).then(response => {
      if (!response.ok) { wire.readyState = 3; wire.onclose?.({ code: 1006 }); return; }
      server = accepted!;
      server.deliver = data => wire.onmessage?.({ data });
      server.hangup = code => { wire.readyState = 3; wire.onclose?.({ code }); };
      wire.readyState = 1;
      wire.onopen?.();
    });
    return wire;
  };
  return { env, fetch, rpc, call, open, objects, at };
}

export const studio = (image?: string) => fakeStudio(image ? { image } : {});

export const text = (result: { content: { type: string; text?: string }[] }) => result.content[0].text!;
export const state = (result: { content: { type: string; text?: string }[] }) => JSON.parse(text(result));

export async function live(w: ReturnType<typeof world>, tab = studio()) {
  const created: Created = await (await w.fetch("/api/mcp/sessions", { method: "POST" })).json();
  return { created, ...await joined(w, created, tab), ...tab };
}

/** A tab once its socket stands: the upgrade hashes the token on WebCrypto, which can take several turns. */
export async function joined(w: ReturnType<typeof world>, created: Created, tab = studio()) {
  const statuses: Status[] = [], stands = Promise.withResolvers<void>();
  const link = connect(created, tab.host, s => { statuses.push(s); if (s.kind === "waiting") stands.resolve(); }, w.open);
  await stands.promise;
  return { statuses, link };
}
