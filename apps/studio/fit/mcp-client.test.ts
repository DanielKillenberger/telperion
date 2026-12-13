import { afterEach, describe, expect, it, vi } from "vitest";
import { OPENING_PARAMS, type GrowerParams } from "@telperion/render/params";
import type { View } from "@telperion/render";
import { answer, connect, encode, mcpUrl, prompt, type Host, type Open, type Status } from "./mcp-client";
import { branch, type Step } from "./tools";
import type { Call, Created } from "../../../workers/mcp/src/protocol";

afterEach(() => vi.useRealTimers());

function host({ paired = false, capture = async () => "data:image/jpeg;base64,QUJD", visible = true, delay = 5 } = {}) {
  let head = 0;
  let view: View = "whole";
  const steps: Step[] = [branch([], 0, OPENING_PARAMS, "Starting tree")];
  const order: string[] = [];
  const tab: Host = {
    tools: {
      head: () => head,
      params: () => steps[head].params,
      async apply(params: GrowerParams, rows, note) {
        order.push("apply " + note);
        await new Promise(resolve => setTimeout(resolve, delay));
        steps.push(branch(steps, head, params, note ?? "Fit", rows));
        head = steps.length - 1;
      },
      async revert(step) { head = step; },
      capture,
    },
    live: () => ({ steps, head, stats: null, paired }),
    view: () => view,
    setView: next => { view = next; },
    reframe: () => order.push("reframe"),
    notes: () => "",
    visible: () => visible,
  };
  return { tab, steps, order };
}

const call = (tool: Call["tool"], args: Record<string, unknown> = {}): Call => ({ type: "call", id: "1", tool, args });

describe("MCP client", () => {
  it("resolves the MCP URL and writes a prompt with the code and notes", () => {
    const site = ["https://telperion.killenberger.com", "telperion.killenberger.com"] as const;
    expect(mcpUrl("https://relay.example/mcp", ...site)).toBe("https://relay.example/mcp");
    expect(mcpUrl("https://telperion-mcp.example.workers.dev/", ...site)).toBe("https://telperion-mcp.example.workers.dev/mcp");
    expect(mcpUrl(undefined, "https://telperion.killenberger.com", "telperion.killenberger.com")).toBe("https://telperion.killenberger.com/mcp");
    expect(mcpUrl("", "http://localhost:5173", "localhost")).toBe("http://localhost:8787/mcp");
    const text = prompt("K7M4-Q2P9", "https://telperion.killenberger.com/mcp", "  Beech in a hedgerow, https://example.org  ");
    expect(text).toContain("K7M4-Q2P9");
    expect(text).toContain("https://telperion.killenberger.com/mcp");
    expect(text).toMatch(/My research notes:\nBeech in a hedgerow, https:\/\/example.org$/);
    expect(prompt("K7M4-Q2P9", "u", " ")).not.toContain("research notes");
  });

  it("validates view changes and keeps the view out of the timeline", async () => {
    const { tab, steps, order } = host();
    for (const [args, refusal] of [[{}, "empty-view"], [{ preset: "baobab" }, "unknown-preset"], [{ age: 0 }, "bad-age"],
      [{ age: 2.5 }, "bad-age"], [{ seed: -1 }, "bad-seed"], [{ view: "clay" }, "bad-view"]] as const) {
      const reply = await answer(tab, call("telperion_set_view", args));
      expect(reply.ok ? "" : reply.error).toMatch(new RegExp("^" + refusal));
    }
    const viewed = await answer(tab, call("telperion_set_view", { view: "leaf" }));
    expect(viewed).toMatchObject({ ok: true, result: { view: "leaf", step: 0 } });
    expect(steps).toHaveLength(1);
    const birch = await answer(tab, call("telperion_set_view", { preset: "silver-birch", seed: 7 }));
    expect(birch).toMatchObject({ ok: true, result: { species: "Silver birch", seed: 7, step: 1 } });
    expect(order).toEqual(["reframe", "apply AI · preset silver-birch, seed 7"]);
  });

  it("answers without an image when the canvas cannot be captured, and refuses while paired", async () => {
    const { tab } = host({ capture: async () => { throw Error("capture-unavailable"); } });
    const reply = await answer(tab, call("telperion_get_tree"));
    expect(reply).toMatchObject({ ok: true, result: { screenshot: "unavailable: capture-unavailable" } });
    expect("image" in reply).toBe(false);
    const paired = await answer(host({ paired: true }).tab, call("telperion_get_tree"));
    expect(paired.ok ? "" : paired.error).toMatch(/^paired · /);
    const patched = await answer(tab, call("telperion_patch_tree", { patch: {}, note: "x" }));
    expect(patched.ok ? "" : patched.error).toBe("empty-patch. Give at least one path in patch.");
  });

  it("asks for a visible tab before an edit, and reports a slow build as still growing", async () => {
    const hidden = host({ visible: false });
    const patch = await answer(hidden.tab, call("telperion_patch_tree", { patch: { "/traits/form/shootMaxM": 1 }, note: "a" }));
    expect(patch.ok ? "" : patch.error).toMatch(/^studio-hidden\. The Studio tab is in the background/);
    expect(hidden.steps).toHaveLength(1);
    const look = await answer(hidden.tab, call("telperion_get_tree"));
    expect(look).toMatchObject({ ok: true, result: { step: 0, screenshot: expect.stringMatching(/^unavailable: studio-hidden/) } });
    expect("image" in look).toBe(false);

    vi.useFakeTimers();
    const slow = host({ delay: 60_000 });
    const pending = answer(slow.tab, call("telperion_patch_tree", { patch: { "/traits/form/shootMaxM": 1 }, note: "a" }));
    await vi.advanceTimersByTimeAsync(23_000);
    const reply = await pending;
    expect(reply.ok ? "" : reply.error).toMatch(/^still-growing\. .*becomes a new step when its build finishes/);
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
    const { tab, order } = host();
    const sent: string[] = [];
    let wire!: ReturnType<Open>;
    const open: Open = () => (wire = { readyState: 1, send: data => { sent.push(data); }, close() {},
      onopen: null, onmessage: null, onclose: null });
    const statuses: Status[] = [];
    const created: Created = { sessionCode: "K7M4-Q2P9", hostToken: "t", wsUrl: "wss://x/ws", mcpUrl: "https://x/mcp", expiresAt: 0 };
    connect(created, tab, s => statuses.push(s), open);
    wire.onopen!();
    const path = "/traits/form/shootMaxM";
    wire.onmessage!({ data: JSON.stringify({ ...call("telperion_patch_tree", { patch: { [path]: 1 }, note: "a" }), id: "a" }) });
    wire.onmessage!({ data: JSON.stringify({ ...call("telperion_patch_tree", { patch: { [path]: 2 }, note: "b" }), id: "b" }) });
    wire.onmessage!({ data: "pong" });
    await new Promise(resolve => setTimeout(resolve, 40));
    expect(order).toEqual(["apply AI · a", "apply AI · b"]);
    expect(sent.map(s => JSON.parse(s)).map(r => [r.id, r.result.step])).toEqual([["a", 1], ["b", 2]]);
    expect(statuses).toEqual([{ kind: "connecting" }, { kind: "waiting" }, { kind: "working", tool: "telperion_patch_tree" },
      { kind: "applied", step: 1 }, { kind: "working", tool: "telperion_patch_tree" }, { kind: "applied", step: 2 }]);
    wire.onclose!({ code: 4000 });
    expect(statuses.at(-1)).toEqual({ kind: "offline", reason: "expired" });
  });

  it("drops queued calls and late status once the session closes", async () => {
    const { tab, order } = host({ delay: 20 });
    let wire!: ReturnType<Open>;
    const sent: string[] = [];
    const open: Open = () => (wire = { readyState: 1, send: data => { sent.push(data); }, close() {},
      onopen: null, onmessage: null, onclose: null });
    const statuses: Status[] = [];
    const created: Created = { sessionCode: "K7M4-Q2P9", hostToken: "t", wsUrl: "wss://x/ws", mcpUrl: "https://x/mcp", expiresAt: 0 };
    const link = connect(created, tab, s => statuses.push(s), open);
    wire.onopen!();
    const path = "/traits/form/shootMaxM";
    wire.onmessage!({ data: JSON.stringify({ ...call("telperion_patch_tree", { patch: { [path]: 1 }, note: "a" }), id: "a" }) });
    wire.onmessage!({ data: JSON.stringify({ ...call("telperion_patch_tree", { patch: { [path]: 2 }, note: "b" }), id: "b" }) });
    await new Promise(resolve => setTimeout(resolve, 5));
    wire.onclose!({ code: 1006 });
    link.close();
    await new Promise(resolve => setTimeout(resolve, 60));
    expect(order).toEqual(["apply AI · a"]);
    expect(sent.filter(s => s !== "ping")).toEqual([]);
    expect(statuses.at(-1)).toEqual({ kind: "offline", reason: "disconnected" });
  });
});
