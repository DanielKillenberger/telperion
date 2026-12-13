import { afterEach, describe, expect, it, vi } from "vitest";
import { answer, connect, encode, mcpUrl, prompt, type Open, type Status } from "./mcp-client";
import { fakeStudio } from "./testing";
import type { Call, Created } from "../../../workers/mcp/src/protocol";

afterEach(() => vi.useRealTimers());

const call = (tool: Call["tool"], args: Record<string, unknown> = {}, id = "1"): Call => ({ type: "call", id, tool, args });
const created: Created = { sessionCode: "K7M4-Q2P9", hostToken: "t", wsUrl: "wss://x/ws", mcpUrl: "https://x/mcp", expiresAt: 0 };
const path = "/traits/form/shootMaxM";

function wired() {
  const sent: string[] = [];
  let wire!: ReturnType<Open>;
  const open: Open = () => (wire = { readyState: 1, send: data => { sent.push(data); }, close() {},
    onopen: null, onmessage: null, onclose: null });
  return { sent, open, wire: () => wire };
}

describe("MCP client", () => {
  it("resolves the MCP URL and writes a prompt with the code and notes", () => {
    const site = ["https://telperion.killenberger.com", "telperion.killenberger.com"] as const;
    expect(mcpUrl("https://relay.example/mcp", ...site)).toBe("https://relay.example/mcp");
    expect(mcpUrl("https://telperion-mcp.example.workers.dev/", ...site)).toBe("https://telperion-mcp.example.workers.dev/mcp");
    expect(mcpUrl(undefined, ...site)).toBe("https://telperion.killenberger.com/mcp");
    expect(mcpUrl("", "http://localhost:5173", "localhost")).toBe("http://localhost:8787/mcp");
    const text = prompt("K7M4-Q2P9", "https://telperion.killenberger.com/mcp", "  Beech in a hedgerow, https://example.org  ");
    expect(text).toContain("K7M4-Q2P9");
    expect(text).toContain("get_studio_state");
    expect(text).toContain("publish_to_library");
    expect(text).toMatch(/My research notes:\nBeech in a hedgerow, https:\/\/example.org$/);
    expect(prompt("K7M4-Q2P9", "u", " ")).not.toContain("research notes");
  });

  it("attaches a screenshot only to capture_view, and says why when there is none", async () => {
    const { host } = fakeStudio();
    const state = await answer(host, call("get_studio_state"));
    expect(state.ok && "image" in state).toBe(false);
    const shot = await answer(host, call("capture_view"));
    expect(shot).toMatchObject({ ok: true, image: { mimeType: "image/webp", data: "A".repeat(4000) },
      result: { view: "whole", step: 0, metrics: { height_m: 12.5, foliage_instances: 1200 } } });
    const broken = fakeStudio({ capture: async () => { throw Error("capture-unavailable"); } });
    const none = await answer(broken.host, call("capture_view"));
    expect(none).toMatchObject({ ok: true, result: { screenshot: "unavailable: capture-unavailable" } });
    expect("image" in none).toBe(false);
  });

  it("explains refusals with the next step, and refuses while paired", async () => {
    const { host } = fakeStudio();
    const empty = await answer(host, call("apply_patch", { set: {} }));
    expect(empty.ok ? "" : empty.error).toBe("empty-patch. Give at least one path in set.");
    const age = await answer(host, call("apply_patch", { set: { "/age": 30 } }));
    expect(age.ok ? "" : age.error).toBe("brief-row · /age. Change age and seed with set_tree_basics.");
    const paired = await answer(fakeStudio({ paired: true }).host, call("get_studio_state"));
    expect(paired.ok ? "" : paired.error).toMatch(/^paired · /);
  });

  it("refuses every tool while the Two Trees hold the canvas, and changes nothing", async () => {
    const studio = fakeStudio({ occupied: true });
    const before = JSON.stringify([studio.host.view(), studio.host.camera(), studio.scene, studio.host.draft()]);
    const calls = [["get_studio_state", {}], ["capture_view", {}], ["set_view", { view: "leaf" }], ["set_scene", { sunElevation: 60 }],
      ["apply_patch", { set: { [path]: 1 } }], ["set_tree_metadata", { common_name: "Beech" }]] as const;
    for (const [tool, args] of calls) {
      const reply = await answer(studio.host, call(tool, args));
      expect(reply.ok ? "" : reply.error).toMatch(/^two-trees\. Studio is showing the Two Trees .* Back to Studio/);
    }
    expect(JSON.stringify([studio.host.view(), studio.host.camera(), studio.scene, studio.host.draft()])).toBe(before);
    expect(studio.steps).toHaveLength(1);
  });

  it("asks for a visible tab before drawing, and reports a slow build as still growing", async () => {
    const hidden = fakeStudio({ visible: false });
    for (const tool of ["apply_patch", "select_preset", "set_tree_basics", "revert_to_step", "set_view", "capture_view"] as const) {
      const reply = await answer(hidden.host, call(tool, { set: { [path]: 1 } }));
      expect(reply.ok ? "" : reply.error).toMatch(/^studio-hidden\. The Studio tab is in the background/);
    }
    expect(hidden.steps).toHaveLength(1);
    expect(await answer(hidden.host, call("set_tree_metadata", { common_name: "Beech" }))).toMatchObject({ ok: true });

    vi.useFakeTimers();
    const slow = fakeStudio({ delay: 60_000 });
    const pending = answer(slow.host, call("apply_patch", { set: { [path]: 1 } }));
    await vi.advanceTimersByTimeAsync(23_000);
    const reply = await pending;
    expect(reply.ok ? "" : reply.error).toMatch(/^still-growing\. .*becomes a new step when its build finishes/);
  });

  it("keeps the newest timeline steps when the whole timeline passes 64 KiB", async () => {
    const { host, steps } = fakeStudio();
    for (let i = 1; i <= 40; i++) {
      await host.tools.apply({ ...host.tools.params(), seed: i }, {}, "x".repeat(3000));
    }
    const reply = await answer(host, call("get_timeline"));
    if (!reply.ok) throw Error(reply.error);
    const kept = reply.result.steps as { step: number }[];
    expect(kept.at(-1)!.step).toBe(40);
    expect(reply.result.omitted).toBe(steps.length - kept.length);
    expect(JSON.stringify(reply.result).length).toBeLessThan(64 * 1024);
  });

  it("shrinks the capture to a bounded WebP, falls back to JPEG, and refuses what cannot fit", () => {
    const canvas = (types: Record<string, number>) => {
      const sizes: number[] = [];
      const made = {
        width: 2400, height: 1600,
        ownerDocument: { createElement: () => ({
          width: 0, height: 0,
          getContext: () => ({ drawImage: () => {} }),
          toDataURL(type: string) {
            sizes.push(this.width);
            const bytes = types[type];
            return bytes === undefined ? "data:image/png;base64,AAAA" : `data:${type};base64,` + "A".repeat(Math.ceil(bytes * 4 / 3));
          },
        }) },
      };
      return { canvas: made as unknown as HTMLCanvasElement, sizes };
    };
    const webp = canvas({ "image/webp": 90_000 });
    expect(encode(webp.canvas)).toMatch(/^data:image\/webp;base64,/);
    expect(webp.sizes).toEqual([1024]);
    expect(encode(canvas({ "image/jpeg": 90_000 }).canvas)).toMatch(/^data:image\/jpeg;base64,/);
    const huge = canvas({ "image/webp": 300_000, "image/jpeg": 300_000 });
    expect(() => encode(huge.canvas)).toThrow("capture-too-large");
    expect(huge.sizes).toEqual([1024, 1024, 768, 768, 512, 512]);
  });

  it("answers calls one at a time and reports status and expiry", async () => {
    const { host, log } = fakeStudio({ delay: 5 });
    const { sent, open, wire } = wired();
    const statuses: Status[] = [];
    connect(created, host, s => statuses.push(s), open);
    wire().onopen!();
    wire().onmessage!({ data: JSON.stringify(call("apply_patch", { set: { [path]: 1 }, note: "a" }, "a")) });
    wire().onmessage!({ data: JSON.stringify(call("get_studio_state", {}, "b")) });
    wire().onmessage!({ data: JSON.stringify(call("apply_patch", { set: { [path]: 2 }, note: "c" }, "c")) });
    wire().onmessage!({ data: "pong" });
    await vi.waitFor(() => expect(sent).toHaveLength(3));
    expect(log.order).toEqual(["apply AI · a", "apply AI · c"]);
    expect(sent.map(s => JSON.parse(s)).map(r => [r.id, r.result.step])).toEqual([["a", 1], ["b", 1], ["c", 2]]);
    expect(statuses).toEqual([{ kind: "connecting" }, { kind: "waiting" },
      { kind: "working", tool: "apply_patch" }, { kind: "applied", step: 1 },
      { kind: "working", tool: "get_studio_state" }, { kind: "waiting" },
      { kind: "working", tool: "apply_patch" }, { kind: "applied", step: 2 }]);
    wire().onclose!({ code: 4000 });
    expect(statuses.at(-1)).toEqual({ kind: "offline", reason: "expired" });
  });

  it("drops queued calls and late status once the session closes", async () => {
    const { host, log } = fakeStudio({ delay: 20 });
    const { sent, open, wire } = wired();
    const statuses: Status[] = [];
    const link = connect(created, host, s => statuses.push(s), open);
    wire().onopen!();
    wire().onmessage!({ data: JSON.stringify(call("apply_patch", { set: { [path]: 1 } }, "a")) });
    wire().onmessage!({ data: JSON.stringify(call("apply_patch", { set: { [path]: 2 } }, "b")) });
    await new Promise(resolve => setTimeout(resolve, 5));
    wire().onclose!({ code: 1006 });
    link.close();
    await new Promise(resolve => setTimeout(resolve, 60));
    expect(log.order).toEqual(["apply AI · edit"]);
    expect(sent.filter(s => s !== "ping")).toEqual([]);
    expect(statuses.at(-1)).toEqual({ kind: "offline", reason: "disconnected" });
  });
});
