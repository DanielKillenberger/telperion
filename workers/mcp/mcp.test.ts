import { spawnSync } from "node:child_process";
import { afterEach, describe, expect, it, vi } from "vitest";
import { PRESETS } from "../../src/browser/presets";
import { route } from "./src/index";
import { MAX_GITHUB_URL_LENGTH } from "./src/engine-gap";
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
  it("initializes, lists tools and prompts, and answers the catalogue without a tab", async () => {
    const w = world();
    const init = await w.rpc("initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "t", version: "1" } });
    expect(init.result.protocolVersion).toBe("2025-06-18");
    expect(init.result.capabilities.tools).toEqual({ listChanged: false });
    expect(init.result.capabilities.prompts).toEqual({ listChanged: false });
    expect(init.result.instructions).toContain("call only get_studio_state");
    expect(init.result.instructions).toContain("wait for the user's next message");
    expect(init.result.instructions).toContain("/supernatural/enabled");
    expect(init.result.instructions).toContain("/bloom/flowering");
    expect(init.result.instructions).toContain("/bloom/axillaryShare");
    expect(init.result.instructions).toContain("floret_instances");
    expect(init.result.instructions).toMatch(/Find rows with search_parameters[^]*do not page through get_parameters/);
    expect(init.result.instructions).toMatch(/select_preset keeps the draft names and research[^]*call set_tree_metadata straight away/);
    expect(init.result.instructions).toContain("report-engine-gap");
    expect(init.result.instructions).toContain("draft_engine_gap_issue");
    expect((await w.rpc("initialize", { protocolVersion: "1999-01-01" })).result.protocolVersion).toBe("2025-11-25");
    const note = await w.fetch("/mcp", { method: "POST", body: JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" }) });
    expect(note.status).toBe(202);
    expect((await w.rpc("ping")).result).toEqual({});
    const { tools } = (await w.rpc("tools/list")).result;
    expect(tools.map((t: { name: string }) => t.name)).toEqual(["get_studio_state", "list_presets", "get_parameters", "search_parameters", "get_timeline",
      "select_preset", "set_tree_basics", "apply_patch", "revert_to_step", "add_research", "remove_research",
      "set_view", "set_scene", "capture_view", "set_tree_metadata", "get_publish_payload", "publish_to_library",
      "draft_engine_gap_issue"]);
    expect(tools).toHaveLength(18);
    const search = tools.find((t: { name: string }) => t.name === "search_parameters");
    expect(search.annotations).toEqual({ readOnlyHint: true, openWorldHint: false });
    expect(search.inputSchema.required).toEqual(["session_code"]);
    expect(search.inputSchema.additionalProperties).toBe(false);
    expect(search.inputSchema.properties.group.enum).toBeUndefined();
    expect(search.inputSchema.properties).toMatchObject({ query: { type: "string", maxLength: 200 },
      changed_only: { type: "boolean" }, active_only: { type: "boolean" }, limit: { type: "integer", minimum: 1, maximum: 60 } });
    expect(tools.filter((t: { inputSchema: { required?: string[] } }) => !t.inputSchema.required?.includes("session_code"))
      .map((t: { name: string }) => t.name)).toEqual(["list_presets", "draft_engine_gap_issue"]);

    const { presets } = state(await w.call("list_presets", {}));
    expect(presets).toHaveLength(PRESETS.length);
    expect(presets).toHaveLength(11);
    expect(presets.map((p: { id: string }) => p.id)).not.toContain("ordinary");
    expect(presets[0]).toMatchObject({ id: "oregon-white-oak", name: "Oregon white oak", tier: "official" });
    expect(state(await w.call("list_presets", { query: "ordinary" })).presets).toEqual([]);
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
    expect((await read("get_parameters", { filter: "/traits/form/" })).total).toBeGreaterThan(5);
    const found = await read("search_parameters", { query: "Peeling BARK", limit: 3 });
    expect(found).toMatchObject({ session_code: created.sessionCode, returned: 3 });
    expect(found.rows[0]).toMatchObject({ path: "/material/peelCurl", group: "bark" });
    expect(statuses).toContainEqual({ kind: "working", tool: "search_parameters" });
    expect(text(await w.call("search_parameters", { session_code: code, query: "x".repeat(201) }))).toMatch(/^bad-argument · query/);

    // Select, regrow, patch with a citation, revert.
    expect(await read("select_preset", { id: "norway-spruce" })).toMatchObject({ step: 1, tree: { preset: "norway-spruce" } });
    expect(await read("set_tree_basics", { age: 30, seed: 7 })).toMatchObject({ step: 2, age: 30, seed: 7 });
    const shoot = "/traits/form/shootMaxM", wood = "/traits/wood/rhoDry";
    expect(await read("apply_patch", { set: { [shoot]: 1 }, note: "longer shoots" })).toMatchObject({ step: 3 });
    expect(statuses.at(-1)).toEqual({ kind: "applied", step: 3 });
    const unknown = await w.call("apply_patch", { session_code: code, set: { "/traits/form/nope": 1 } });
    expect(text(unknown)).toBe("unknown-row · /traits/form/nope. Find valid paths with search_parameters.");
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

function sampleGapArgs(overrides: Record<string, unknown> = {}) {
  return {
    target_species: "Weeping willow (Salix babylonica)",
    missing_capability: "Sustained pendulous shoot droop under gravity",
    dials_checked: [
      {
        path: "/traits/form/tropism",
        bounds_or_behavior: "-1.0 .. 1.0 | dimensionless",
        why_insufficient: "At -1.0, higher-order shoots only tilt mildly downward and do not form vertical hanging curtains.",
      },
      {
        path: "/traits/form/shootMaxM",
        bounds_or_behavior: "0.05 .. 2.0 m",
        why_insufficient: "Extending shoot length enlarges branches radially instead of producing flexible hanging whips.",
      },
    ],
    boundary_attempts: [
      {
        preset: "european-beech",
        age: 35,
        seed: 7,
        patch: { "/traits/form/shootMaxM": 1.2 },
        observed_result: "Height 12.5 m, foliage_instances 1200, floret_instances 0; crown widened laterally with no hanging curtain.",
      },
    ],
    why_unreachable: "Current shoot tropism lacks progressive flexural droop along slender terminal whips, so no valid parameter combination bends distal shoots past horizontal into hanging curtains.",
    proposed_continuous_fix: "Add a continuous flexural droop trait (e.g. /traits/form/shootDroop, dormant at 0 so existing presets stay identical) applied inside the grow stage proportional to slenderness; acceptance check: 0 matches baseline and > 0 yields downward terminal tangent angles without pops across a walk.",
    references: [
      {
        title: "Hallé, Oldeman & Tomlinson (1978) — Tropical Trees and Forests",
        url: "https://example.org/halle-1978",
        excerpt: "Pendulous shoots under Troll/Champagnat architectural variations.",
      },
    ],
    ...overrides,
  };
}

describe("Engine-gap prompts and issue drafter", () => {
  it("lists and serves the report-engine-gap prompt with optional args and rejects bad requests with -32602", async () => {
    const w = world();
    const listed = await w.rpc("prompts/list");
    expect(listed.result.prompts).toHaveLength(1);
    expect(listed.result.prompts[0]).toMatchObject({
      name: "report-engine-gap",
      arguments: [
        { name: "target_species", required: false },
        { name: "observed_limitation", required: false },
      ],
    });

    const plain = await w.rpc("prompts/get", { name: "report-engine-gap" });
    expect(plain.result.messages).toHaveLength(1);
    const plainText: string = plain.result.messages[0].content.text;
    expect(plainText).toContain("get_parameters");
    expect(plainText).toContain("apply_patch + capture_view + get_studio_state");
    expect(plainText).toContain("dormant at 0");
    expect(plainText).toContain("draft_engine_gap_issue");
    expect(plainText).toContain("NEVER auto-post");
    expect(plainText).toContain("draft_engine_gap_issue tool (tools/call)");
    expect(plainText).toContain("report-engine-gap MCP prompt (prompts/get), not a callable tool");
    expect(plainText).not.toContain("--label");

    const init = await w.rpc("initialize", {});
    expect(init.result.instructions).toContain("report-engine-gap MCP prompt (fetch it with prompts/get; it is a prompt, not a tool");
    expect(init.result.instructions).toContain("call the draft_engine_gap_issue tool with tools/call");
    const tools: { name: string; description: string }[] = (await w.rpc("tools/list")).result.tools;
    expect(tools.map(t => t.name)).not.toContain("report-engine-gap");
    expect(tools.find(t => t.name === "draft_engine_gap_issue")!.description)
      .toContain("the callable tool that follows the report-engine-gap MCP prompt (prompts/get)");
    expect(plainText).not.toContain("Context (user-supplied data");

    const filled = await w.rpc("prompts/get", {
      name: "report-engine-gap",
      arguments: { target_species: "Banyan fig (Ficus benghalensis)", observed_limitation: "No aerial prop roots" },
    });
    const filledText: string = filled.result.messages[0].content.text;
    expect(filledText).toContain("Banyan fig (Ficus benghalensis)");
    expect(filledText).toContain("No aerial prop roots");

    expect((await w.rpc("prompts/get", { name: "does-not-exist" })).error.code).toBe(-32602);
    expect((await w.rpc("prompts/get", { name: { toString: null } })).error.code).toBe(-32602);
    expect((await w.rpc("prompts/get", { name: "report-engine-gap", arguments: null })).error.code).toBe(-32602);
    expect((await w.rpc("prompts/get", { name: "report-engine-gap", arguments: [] })).error.code).toBe(-32602);
    expect((await w.rpc("prompts/get", { name: "report-engine-gap", arguments: { unknown: "x" } })).error.code).toBe(-32602);
    expect((await w.rpc("prompts/get", { name: "report-engine-gap", arguments: { target_species: 42 } })).error.code).toBe(-32602);
  });

  it("refuses incomplete or unproven engine-gap drafts with actionable guidance", async () => {
    const w = world();
    const empty = await w.call("draft_engine_gap_issue", {});
    expect(empty.isError).toBe(true);
    const emptyMsg = text(empty);
    expect(emptyMsg).toContain("target_species");
    expect(emptyMsg).toContain("dials_checked");
    expect(emptyMsg).toContain("boundary_attempts");
    expect(emptyMsg).toContain("why_unreachable");
    expect(emptyMsg).toContain("proposed_continuous_fix");
    expect(emptyMsg).toContain("get_parameters");

    const emptyArrays = await w.call("draft_engine_gap_issue", sampleGapArgs({
      dials_checked: [],
      boundary_attempts: [],
      why_unreachable: "   \n  ",
    }));
    expect(emptyArrays.isError).toBe(true);
    expect(text(emptyArrays)).toContain("dials_checked");
    expect(text(emptyArrays)).toContain("boundary_attempts");
    expect(text(emptyArrays)).toContain("why_unreachable");

    const badAttempt = await w.call("draft_engine_gap_issue", sampleGapArgs({
      boundary_attempts: [{ preset: "european-beech", age: 0, seed: -1, patch: {}, observed_result: "none" }],
    }));
    expect(badAttempt.isError).toBe(true);
    expect(text(badAttempt)).toContain("boundary_attempts[0].patch");
    expect(text(badAttempt)).toContain("boundary_attempts[0].age");
    expect(text(badAttempt)).toContain("boundary_attempts[0].seed");

    // JSON.parse('{"__proto__":1}') must never silently drop its property and pass as an empty patch.
    const protoAttempt = await w.call("draft_engine_gap_issue", sampleGapArgs({
      boundary_attempts: [{ preset: "european-beech", age: 20, seed: 1, patch: JSON.parse('{"__proto__":1}'), observed_result: "none" }],
    }));
    expect(protoAttempt.isError).toBe(true);
    expect(text(protoAttempt)).toContain("boundary_attempts[0].patch");

    const badRef = await w.call("draft_engine_gap_issue", sampleGapArgs({
      references: [{ title: "Bad", url: "javascript:alert(1)" }],
    }));
    expect(badRef.isError).toBe(true);
    expect(text(badRef)).toContain("http or https");
  });

  it("produces standardized Markdown, 1-click GitHub URL, and shell-safe gh CLI command", async () => {
    const w = world();
    const res = await w.call("draft_engine_gap_issue", sampleGapArgs());
    expect(res.isError).toBeUndefined();
    const draft = state(res);
    expect(draft.title).toBe("[engine-gap] Weeping willow (Salix babylonica): Sustained pendulous shoot droop under gravity");
    expect(draft.labels).toEqual(["engine-gap"]);
    expect(draft.approval_required).toBe(true);
    expect(draft.github_url_truncated).toBe(false);
    expect(draft.note).toContain("No GitHub issue has been created");
    expect(draft.studio_snapshot).toBeUndefined();

    expect(draft.markdown_body).toContain("## Target Species / Form");
    expect(draft.markdown_body).toContain("## Dials Audited");
    expect(draft.markdown_body).toContain("| `/traits/form/tropism` | -1.0 .. 1.0 \\| dimensionless |");
    expect(draft.markdown_body).toContain("## Boundary Experiments");
    expect(draft.markdown_body).toContain("## Proof of Unreachability");
    expect(draft.markdown_body).toContain("## Proposed Continuous Tree-Space Fix");
    expect(draft.markdown_body).toContain("## References");
    expect(draft.markdown_body).toContain("[Hallé, Oldeman & Tomlinson (1978) — Tropical Trees and Forests](https://example.org/halle-1978)");

    const parsedUrl = new URL(draft.github_new_issue_url);
    expect(parsedUrl.origin + parsedUrl.pathname).toBe("https://github.com/DanielKillenberger/telperion/issues/new");
    expect(parsedUrl.searchParams.get("labels")).toBe("engine-gap");
    expect(parsedUrl.searchParams.get("title")).toBe(draft.title);
    expect(parsedUrl.searchParams.get("body")).toBe(draft.markdown_body);

    expect(draft.gh_cli_command).toContain("gh issue create --repo DanielKillenberger/telperion --title ");
    expect(draft.gh_cli_command).not.toContain("--label");
    expect(draft.note).toContain("labels is the recommended label only: gh_cli_command adds none");
    expect(draft.gh_cli_command).toContain("--body-file - <<'TELPERION_GAP_BODY'\n");
    expect(draft.gh_cli_command.endsWith("\nTELPERION_GAP_BODY")).toBe(true);
  });

  it("neutralizes shell metacharacters, NUL bytes, and heredoc delimiter collisions in gh_cli_command", async () => {
    const w = world();
    const res = await w.call("draft_engine_gap_issue", sampleGapArgs({
      target_species: "O'Connor's $(rm -rf /) `id` oak",
      missing_capability: "Prop roots \"$HOME\" ; echo pwned",
      why_unreachable: "Line 1\nTELPERION_GAP_BODY\u0000\n$(whoami)\n`uname -a`",
    }));
    const draft = state(res);
    expect(draft.markdown_body).not.toContain("\u0000");
    expect(draft.gh_cli_command).not.toContain("\u0000");
    expect(draft.gh_cli_command).toContain("--title '[engine-gap] O'\\''Connor'\\''s $(rm -rf /) `id` oak: Prop roots \"$HOME\" ; echo pwned'");
    expect(draft.gh_cli_command).toContain("--body-file - <<'TELPERION_GAP_BODY_1'\n");
    expect(draft.gh_cli_command.endsWith("\nTELPERION_GAP_BODY_1")).toBe(true);
  });

  it("files with gh on a repository that has no engine-gap label (issue #215)", async () => {
    const w = world();
    const draft = state(await w.call("draft_engine_gap_issue", sampleGapArgs({
      target_species: "O'Connor's $(whoami) `id` oak",
      why_unreachable: "Line 1\nTELPERION_GAP_BODY\n$(whoami)\n`uname -a`\n'quoted' \\ \"dq\" $HOME !bang",
    })));
    expect(spawnSync("bash", ["-n"], { input: draft.gh_cli_command }).status).toBe(0);

    // A stand-in gh that, like GitHub, refuses a label the repository lacks. A shell
    // function outranks PATH, so the real, possibly signed-in gh is never reached.
    const fakeGh = [
      "gh() {",
      "  for a in \"$@\"; do",
      "    if [ \"$a\" = --label ]; then echo \"could not add label: 'engine-gap' not found\" >&2; return 1; fi",
      "  done",
      "  printf '%s\\0' \"$@\"; cat",
      "}",
    ].join("\n");
    const run = spawnSync("bash", ["-c", `${fakeGh}\n${draft.gh_cli_command}`], { encoding: "utf8" });
    expect(run.stderr).toBe("");
    expect(run.status).toBe(0);
    const fields = run.stdout.split("\0");
    expect(fields.slice(0, -1)).toEqual(["issue", "create", "--repo", "DanielKillenberger/telperion", "--title", draft.title, "--body-file", "-"]);
    expect(fields.at(-1)).toBe(draft.markdown_body + "\n");
  });

  it("truncates oversized github_new_issue_url cleanly while preserving full markdown_body", async () => {
    const w = world();
    const hugeProof = ("Structural droop limitation — 🌳 ".repeat(400)).trim();
    const res = await w.call("draft_engine_gap_issue", sampleGapArgs({ why_unreachable: hugeProof }));
    const draft = state(res);
    expect(draft.github_url_truncated).toBe(true);
    expect(draft.github_new_issue_url.length).toBeLessThanOrEqual(MAX_GITHUB_URL_LENGTH);
    expect(draft.markdown_body).toContain(hugeProof);
    const parsedUrl = new URL(draft.github_new_issue_url);
    expect(parsedUrl.searchParams.get("labels")).toBe("engine-gap");
    expect(parsedUrl.searchParams.get("body")).toContain("Truncated to fit GitHub URL length limit");
    expect(draft.note).toContain("truncated");
  });

  it("enriches draft with live Studio snapshot when session_code is online and falls back gracefully when offline or malformed", async () => {
    const w = world();
    const { created } = await live(w);
    const code = created.sessionCode.toLowerCase().replace("-", "");
    await w.call("apply_patch", { session_code: code, set: { "/traits/form/shootMaxM": 1.1 }, note: "boundary" });

    const online = state(await w.call("draft_engine_gap_issue", sampleGapArgs({ session_code: code })));
    expect(online.studio_snapshot).toMatchObject({
      status: "live",
      session_code: created.sessionCode,
      base_preset: "european-beech",
      step: 1,
      changed_rows: 1,
      metrics: { height_m: 12.5, foliage_instances: 1200, floret_instances: 0, flowering_enabled: false },
      active_overrides: { "/traits/form/shootMaxM": 1.1 },
    });
    expect(online.markdown_body).toContain("## Live Studio Snapshot");
    expect(online.markdown_body).toContain("foliage_instances 1200, floret_instances 0");
    expect(online.markdown_body).toContain("\"/traits/form/shootMaxM\": 1.1");
    // Live session_code is a live tab credential and must never appear in public filing outputs.
    expect(online.markdown_body).not.toContain(created.sessionCode);
    expect(online.github_new_issue_url).not.toContain(created.sessionCode);
    expect(online.gh_cli_command).not.toContain(created.sessionCode);

    // When > 40 rows changed, Studio returns a placeholder string; flag incomplete overrides explicitly.
    const { object, state: s } = w.at(created.sessionCode);
    const server = s.sockets[0];
    const originalDeliver = server.deliver;
    server.deliver = message => {
      const { id } = JSON.parse(message);
      object.webSocketMessage(server, JSON.stringify({
        type: "result", id, ok: true,
        result: {
          tree: { name: "European beech", draft_name: null, base_preset: "european-beech", changed_rows: 41, edited: "41 rows; see get_timeline" },
          age: 40, seed: 7, step: 5, view: "whole",
          metrics: { height_m: 12.5, foliage_instances: 1200, floret_instances: 0, flowering: { enabled: false } },
        },
      }));
    };
    const truncatedOverrides = state(await w.call("draft_engine_gap_issue", sampleGapArgs({ session_code: created.sessionCode })));
    server.deliver = originalDeliver;
    expect(truncatedOverrides.studio_snapshot).toMatchObject({
      status: "live", changed_rows: 41, active_overrides: null, active_overrides_omitted: true,
    });
    expect(truncatedOverrides.markdown_body).toContain("Incomplete snapshot");
    expect(truncatedOverrides.markdown_body).not.toContain("see get_timeline");
    expect(truncatedOverrides.note).toContain("41 rows changed");

    // Take the Studio tab offline: draft must still succeed, keep the user's proof, and never leak the code.
    w.at(created.sessionCode).state.getWebSockets().forEach(sock => sock.close(1000));
    const offline = await w.call("draft_engine_gap_issue", sampleGapArgs({ session_code: created.sessionCode }));
    expect(offline.isError).toBeUndefined();
    const offlineDraft = state(offline);
    expect(offlineDraft.studio_snapshot).toMatchObject({ status: "unavailable", session_code: created.sessionCode });
    expect(offlineDraft.studio_snapshot.error).toContain("session_offline");
    expect(offlineDraft.markdown_body).toContain("Live Studio snapshot unavailable");
    expect(offlineDraft.markdown_body).toContain("Weeping willow (Salix babylonica)");
    expect(offlineDraft.markdown_body).not.toContain(created.sessionCode);
    expect(offlineDraft.github_new_issue_url).not.toContain(created.sessionCode);
    expect(offlineDraft.gh_cli_command).not.toContain(created.sessionCode);
    expect(offlineDraft.note).toContain("could not be attached");

    // Malformed or unknown session_code also degrades gracefully without discarding proof or leaking input.
    const malformed = await w.call("draft_engine_gap_issue", sampleGapArgs({ session_code: "secret-code" }));
    expect(malformed.isError).toBeUndefined();
    expect(state(malformed).studio_snapshot).toMatchObject({ status: "unavailable", session_code: "secret-code" });
    expect(state(malformed).studio_snapshot.error).toContain("invalid session_code format");
    expect(state(malformed).markdown_body).not.toContain("secret-code");

    const unknown = await w.call("draft_engine_gap_issue", sampleGapArgs({ session_code: "ZZZZ-ZZZZ" }));
    expect(unknown.isError).toBeUndefined();
    expect(state(unknown).studio_snapshot).toMatchObject({ status: "unavailable", session_code: "ZZZZ-ZZZZ" });
    expect(state(unknown).studio_snapshot.error).toContain("unknown_session");
    expect(state(unknown).markdown_body).not.toContain("ZZZZ-ZZZZ");
  });
});
