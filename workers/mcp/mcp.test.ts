import { afterEach, describe, expect, it, vi } from "vitest";
import { route } from "./src/index";
import { StudioSession } from "./src/session";
import { CALL_TIMEOUT_MS, SESSION_TTL_MS, type Created } from "./src/protocol";
import type { Env, Socket, State } from "./src/types";
import { connect, type Open, type Status } from "../../apps/studio/fit/mcp-client";
import { fakeStudio } from "../../apps/studio/fit/testing";

/* The relay, its Durable Object and Studio's client, wired in memory: the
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

function world({ limit = 10 } = {}) {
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
  let used = 0;
  const env: Env = {
    SESSIONS: { idFromName: name => name, get: id => ({ fetch: request => at(id as string).object.fetch(request) }) },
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

const studio = (image?: string) => fakeStudio(image ? { image } : {});

const text = (result: { content: { type: string; text?: string }[] }) => result.content[0].text!;
const state = (result: { content: { type: string; text?: string }[] }) => JSON.parse(text(result));

async function live(w: ReturnType<typeof world>, tab = studio()) {
  const created: Created = await (await w.fetch("/api/mcp/sessions", { method: "POST" })).json();
  const statuses: Status[] = [];
  const link = connect(created, tab.host, s => statuses.push(s), w.open);
  // The upgrade hashes the token on WebCrypto, which can take several turns.
  await vi.waitFor(() => expect(statuses).toContainEqual({ kind: "waiting" }));
  return { created, statuses, link, ...tab };
}

afterEach(() => vi.useRealTimers());

describe("MCP endpoint", () => {
  it("initializes, lists six tools and answers the catalogue without a tab", async () => {
    const w = world();
    const init = await w.rpc("initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "t", version: "1" } });
    expect(init.result.protocolVersion).toBe("2025-06-18");
    expect(init.result.capabilities.tools).toBeDefined();
    expect(init.result.instructions).toContain("call only get_studio_state");
    expect(init.result.instructions).toContain("wait for the user's next message");
    expect(init.result.instructions).toContain("/supernatural/enabled");
    expect(init.result.instructions).toContain("floret_instances");
    expect((await w.rpc("initialize", { protocolVersion: "1999-01-01" })).result.protocolVersion).toBe("2025-11-25");
    const note = await w.fetch("/mcp", { method: "POST", body: JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" }) });
    expect(note.status).toBe(202);
    expect((await w.rpc("ping")).result).toEqual({});
    const { tools } = (await w.rpc("tools/list")).result;
    expect(tools.map((t: { name: string }) => t.name)).toEqual(["get_studio_state", "list_presets", "get_dials", "get_timeline",
      "select_preset", "set_tree_basics", "apply_patch", "revert_to_step", "add_research", "remove_research",
      "set_view", "set_scene", "capture_view", "set_tree_metadata", "get_publish_payload", "publish_to_library"]);
    expect(tools.filter((t: { inputSchema: { required?: string[] } }) => !t.inputSchema.required?.includes("session_code"))
      .map((t: { name: string }) => t.name)).toEqual(["list_presets"]);

    const { presets } = state(await w.call("list_presets", {}));
    expect(presets).toHaveLength(8);
    expect(presets[0]).toEqual({ id: "ordinary", name: "Ordinary", summary: "Natural baseline", tier: "official" });
    expect(state(await w.call("list_presets", { query: "spruce" })).presets.map((p: { id: string }) => p.id)).toEqual(["norway-spruce"]);
    expect(text(await w.call("list_presets", { include_community: true }))).toMatch(/needs a session_code/);
  });

  it("refuses malformed messages, unknown methods and oversized bodies", async () => {
    const w = world();
    expect((await w.fetch("/mcp")).status).toBe(405);
    expect((await w.fetch("/mcp", { method: "DELETE" })).status).toBe(405);
    const broken = await w.fetch("/mcp", { method: "POST", body: "{" });
    expect(broken.status).toBe(400);
    expect((await broken.json()).error.code).toBe(-32700);
    expect((await w.rpc("resources/list")).error.code).toBe(-32601);
    expect((await w.rpc("tools/call", { name: "nope" })).error.code).toBe(-32602);
    const big = await w.fetch("/mcp", { method: "POST", body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "ping", params: { pad: "x".repeat(70_000) } }) });
    expect(big.status).toBe(413);
    expect((await w.call("get_studio_state", { session_code: "nope" })).isError).toBe(true);
    const post = (body: string) => w.fetch("/mcp", { method: "POST", body });
    const wrongMethod = await post('{"jsonrpc":"2.0","id":1,"method":42}');
    expect(wrongMethod.status).toBe(400);
    expect(await wrongMethod.json()).toMatchObject({ id: 1, error: { code: -32600 } });
    expect((await (await post('{"jsonrpc":"2.0","id":{},"method":"ping"}')).json()).error.code).toBe(-32600);
    expect((await post('{"jsonrpc":"2.0","id":7,"result":{}}')).status).toBe(202);
    for (const params of ["42", "null", "[1]"]) {
      expect((await (await post(`{"jsonrpc":"2.0","id":2,"method":"ping","params":${params}}`)).json()).error.code).toBe(-32602);
    }
  });

  it("refuses a non-finite number before it can reach the tab as null", async () => {
    const w = world();
    const { created, steps } = await live(w);
    const body = `{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"apply_patch","arguments":
      {"session_code":"${created.sessionCode}","note":"x","set":{"/supernatural/material/leafFrontRed":1e400}}}}`;
    const response = await w.fetch("/mcp", { method: "POST", body });
    expect(response.status).toBe(400);
    expect((await response.json()).error.message).toContain("finite");
    expect(steps).toHaveLength(1);
  });
});

describe("Live round trip", () => {
  it("fits a species and publishes it end to end through MCP", async () => {
    const w = world();
    const { created, statuses, steps, log, scene } = await live(w);
    expect(created.sessionCode).toMatch(/^[0-9A-HJKMNP-TV-Z]{4}-[0-9A-HJKMNP-TV-Z]{4}$/);
    expect(created.wsUrl).toBe(`wss://telperion.test/api/mcp/sessions/${created.sessionCode}/ws`);
    expect(created.mcpUrl).toBe("https://telperion.test/mcp");
    expect(statuses.at(-1)).toEqual({ kind: "waiting" });
    const code = created.sessionCode.toLowerCase().replace("-", "");
    const use = async (tool: string, args: object = {}) => {
      const result = await w.call(tool, { session_code: code, ...args });
      if (result.isError) throw Error(text(result));
      return result;
    };
    const read = async (tool: string, args: object = {}) => state(await use(tool, args));

    // Inspect and discover.
    expect(await read("get_studio_state")).toMatchObject({ session_code: created.sessionCode,
      tree: { name: "European beech", draft_name: null, base_preset: "european-beech" },
      step: 0, view: "whole", metrics: { height_m: 12.5, foliage_instances: 1200, floret_instances: 0 }, publish: { ready: false } });
    expect(statuses).toContainEqual({ kind: "working", tool: "get_studio_state" });
    expect(statuses.at(-1)).toEqual({ kind: "connected" });
    expect((await read("list_presets", { include_community: true })).community[0].id).toBe("hedge-oak-1");
    expect((await read("get_dials", { filter: "/traits/form/" })).total).toBeGreaterThan(5);

    // Select, regrow, patch with a citation, revert.
    expect(await read("select_preset", { id: "norway-spruce" })).toMatchObject({ step: 1, tree: { preset: "norway-spruce" } });
    expect(await read("set_tree_basics", { age: 30, seed: 7 })).toMatchObject({ step: 2, age: 30, seed: 7 });
    const shoot = "/traits/form/shootMaxM", wood = "/traits/wood/rhoDry";
    expect(await read("apply_patch", { set: { [shoot]: 1 }, note: "longer shoots" })).toMatchObject({ step: 3 });
    expect(statuses.at(-1)).toEqual({ kind: "applied", step: 3 });
    const unknown = await w.call("apply_patch", { session_code: code, set: { "/traits/form/nope": 1 } });
    expect(text(unknown)).toBe("unknown-row · /traits/form/nope. Find valid paths with get_dials.");
    const uncited = await w.call("apply_patch", { session_code: code, set: { [wood]: 600 } });
    expect(text(uncited)).toMatch(/^unsourced · \/traits\/wood\/rhoDry\. Pass source or citations/);
    await use("apply_patch", { set: { [wood]: 600 }, citations: { [wood]: "Wood Handbook, table 5-3a" }, note: "denser" });
    const timeline = (await read("get_timeline")).steps;
    expect(timeline.at(-1)).toMatchObject({ step: 4, parent: 3, note: "AI · denser", citations: { [wood]: "Wood Handbook, table 5-3a" } });
    expect(await read("revert_to_step", { step: 3 })).toMatchObject({ step: 3 });
    await use("revert_to_step", { step: 4 });
    expect((await w.call("revert_to_step", { session_code: code, step: 99 })).isError).toBe(true);

    // Look: view, camera, scene, screenshot.
    expect(await read("set_view", { view: "bare", camera: "back" })).toMatchObject({ view: "bare", camera: { distance: 20 } });
    await use("set_scene", { wind: 0.5, sky_horizon: [0.7, 0.8, 0.9] });
    expect(scene).toMatchObject({ windStrength: 0.5, skyHorizonRed: 0.7 });
    const shot = await use("capture_view", { camera: "closeup_crown" });
    expect(shot.content.at(-1)).toEqual({ type: "image", mimeType: "image/webp", data: "A".repeat(4000) });
    expect(steps).toHaveLength(5);

    // Research, names, preview, publish.
    await use("add_research", { notes: "Spruce on a north slope", sources: ["https://example.org/spruce"] });
    await use("remove_research", { url: "https://example.org/spruce" });
    await use("add_research", { sources: ["https://example.org/spruce-2"] });
    expect(text(await w.call("add_research", { session_code: code, sources: ["javascript:alert(1)"] })))
      .toBe("invalid-research · Invalid reference URL");
    await use("set_tree_metadata", { common_name: "North-slope spruce", scientific_name: "Picea abies", author: "ada" });
    const preview = await read("get_publish_payload");
    expect(preview).toMatchObject({ ready: false, missing_fields: ["licence"], payload: { common_name: "North-slope spruce",
      age: 30, seed: 7, provenance: { sources: ["https://example.org/spruce-2"], citations: { [wood]: "Wood Handbook, table 5-3a" } } } });
    expect(await read("publish_to_library", { licence: "CC BY 4.0", confirm: true }))
      .toEqual({ session_code: created.sessionCode, status: "published", id: "tree-1", url: "https://telperion.test/?tree=tree-1" });
    expect(log.sent[0]).toMatchObject({ common_name: "North-slope spruce", licence: "CC BY 4.0", notes: "Spruce on a north slope" });
  });

  it("drops an oversized screenshot and says why", async () => {
    const w = world();
    const big = "data:image/webp;base64," + "A".repeat(Math.ceil(256 * 1024 * 4 / 3) + 8);
    const { created } = await live(w, studio(big));
    const result = await w.call("capture_view", { session_code: created.sessionCode });
    expect(result.isError).toBeUndefined();
    expect(result.content.some((c: { type: string }) => c.type === "image")).toBe(false);
    expect(result.content[1].text).toContain("screenshot_too_large");
  });

  it("forwards only a valid image and counts its other fields against the cap", async () => {
    const w = world();
    const { created } = await live(w);
    const { object, state: s } = w.at(created.sessionCode);
    const server = s.sockets[0];
    for (const [image, note] of [[{ mimeType: ["image/png"], data: "AAAA" }, "screenshot_invalid"],
      [{ mimeType: "text/html", data: "AAAA" }, "screenshot_invalid"],
      [{ mimeType: "image/png", data: "AAAA", pad: "x".repeat(70_000) }, "reply_too_large"],
      [{ mimeType: "x".repeat(70_000), data: "AAAA" }, "reply_too_large"]] as const) {
      server.deliver = message => {
        const { id } = JSON.parse(message);
        object.webSocketMessage(server, JSON.stringify({ type: "result", id, ok: true, result: { step: 0 }, image }));
      };
      const result = await w.call("capture_view", { session_code: created.sessionCode });
      expect(result.content.some((c: { type: string }) => c.type === "image")).toBe(false);
      expect(result.content.map((c: { text?: string }) => c.text).join("\n")).toContain(note);
    }
    server.deliver = message => {
      const { id } = JSON.parse(message);
      object.webSocketMessage(server, JSON.stringify({ type: "result", id, ok: true, result: {}, pad: "x".repeat(70_000) }));
    };
    expect(text(await w.call("capture_view", { session_code: created.sessionCode }))).toContain("reply_too_large");
  });

  it("refuses a reply over 64 KiB", async () => {
    const w = world();
    const { created } = await live(w);
    const { object, state: s } = w.at(created.sessionCode);
    const server = s.sockets[0];
    server.deliver = message => {
      const { id } = JSON.parse(message);
      object.webSocketMessage(server, JSON.stringify({ type: "result", id, ok: true, result: { pad: "x".repeat(70_000) } }));
    };
    const result = await w.call("capture_view", { session_code: created.sessionCode });
    expect(text(result)).toContain("reply_too_large");
  });

  it("guards the host socket: wrong token, takeover, offline and expiry", async () => {
    const w = world();
    const { created, statuses, link } = await live(w);
    const wrong = await w.fetch(`/api/mcp/sessions/${created.sessionCode}/ws`, {
      headers: { Upgrade: "websocket", "Sec-WebSocket-Protocol": "telperion.v1, not-the-token" } });
    expect(wrong.status).toBe(403);
    const unknown = await w.fetch(`/api/mcp/sessions/ZZZZ-ZZZZ/ws`, {
      headers: { Upgrade: "websocket", "Sec-WebSocket-Protocol": "telperion.v1, " + created.hostToken } });
    expect(unknown.status).toBe(404);
    expect(statuses.at(-1)).toEqual({ kind: "waiting" });

    const second: Status[] = [];
    connect(created, studio().host, s => second.push(s), w.open);
    await vi.waitFor(() => expect(second.at(-1)).toEqual({ kind: "waiting" }));
    expect(statuses.at(-1)).toEqual({ kind: "offline", reason: "replaced" });

    w.at(created.sessionCode).state.getWebSockets().forEach(s => s.close(1000));
    const offline = await w.call("capture_view", { session_code: created.sessionCode });
    expect(offline.isError).toBe(true);
    expect(text(offline)).toMatch(/^session_offline: .*keep Tree Studio open/);
    link.close();

    const { state: s, object } = w.at(created.sessionCode);
    expect(s.alarm).toBeGreaterThan(Date.now() + SESSION_TTL_MS - 5000);
    await object.alarm();
    expect(s.data.size).toBe(0);
    expect(text(await w.call("capture_view", { session_code: created.sessionCode }))).toMatch(/^unknown_session: /);
  });

  it("times out a tab that never answers", async () => {
    const w = world();
    const { created } = await live(w);
    w.at(created.sessionCode).state.sockets[0].deliver = () => {};
    vi.useFakeTimers();
    const pending = w.call("capture_view", { session_code: created.sessionCode });
    await vi.advanceTimersByTimeAsync(CALL_TIMEOUT_MS + 1000);
    expect(text(await pending)).toMatch(/^timeout: /);
  });

  it("rate limits session creation per address and refuses without the binding", async () => {
    const w = world({ limit: 2 });
    for (const status of [201, 201, 429]) {
      expect((await w.fetch("/api/mcp/sessions", { method: "POST", headers: { "CF-Connecting-IP": "203.0.113.9" } })).status).toBe(status);
    }
    delete w.env.CREATE_LIMIT;
    expect((await w.fetch("/api/mcp/sessions", { method: "POST" })).status).toBe(500);
    expect((await w.fetch("/api/mcp/sessions", { method: "OPTIONS" })).headers.get("Access-Control-Allow-Origin")).toBe("*");
  });
});
