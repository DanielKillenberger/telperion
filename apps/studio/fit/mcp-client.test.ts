import { afterEach, describe, expect, it, vi } from "vitest";
import type { View } from "@telperion/render";
import type { Orbit } from "@telperion/render/orbit";
import { publish, publishing } from "../publish";
import { captureStageThumbnail, type ThumbnailStage } from "../thumbnail";
import { createPublishLifecycle, pill } from "./Live";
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
    expect(text).toContain("Connect to Telperion Tree Studio using the MCP server at https://telperion.killenberger.com/mcp.");
    expect(text).toContain("Add it if needed. My live session code is K7M4-Q2P9.");
    expect(text).toContain("Use get_studio_state to verify the connection, confirm you’re connected, then wait for my next message. Leave Studio unchanged.");
    expect(text).not.toContain("apply_patch");
    expect(text).not.toContain("publish_to_library");
    expect(text).toMatch(/Saved research notes \(for when I ask to fit\):\nBeech in a hedgerow, https:\/\/example.org$/);
    expect(prompt("K7M4-Q2P9", "u", " ")).not.toContain("research notes");
    expect(pill({ kind: "waiting" })).toBe("Waiting for AI…");
    expect(pill({ kind: "connected" })).toBe("AI connected");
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

    // A committed edit whose follow-up capture rejects with capture-blank preserves the committed step and metrics.
    const blankAfterEdit = fakeStudio({ capture: async () => { throw Error("capture-blank"); } });
    const edited = await answer(blankAfterEdit.host, call("apply_patch", { set: { [path]: 1.1 }, note: "keep step" }));
    expect(edited).toMatchObject({
      ok: true,
      result: {
        step: 1,
        metrics: { height_m: 12.5, foliage_instances: 1200, floret_instances: 0 },
        screenshot: "unavailable: capture-blank. The captured frame was empty; keep Tree Studio visible in the foreground and retry capture_view only.",
      },
    });
    expect("image" in edited).toBe(false);
    expect(blankAfterEdit.steps).toHaveLength(2);
    expect(blankAfterEdit.host.tools.head()).toBe(1);

    // Pending build returns null metrics on get_studio_state and waits for submission before resolving camera bounds on capture_view.
    let settled = false;
    let waitCalls = 0;
    const pendingHost = fakeStudio({
      capture: async () => "data:image/webp;base64," + "A".repeat(4000),
    });
    pendingHost.host.tools.wait = async () => {
      waitCalls++;
      settled = true;
    };
    const origLive = pendingHost.host.live;
    pendingHost.host.live = () => {
      const current = origLive();
      return { ...current, stats: settled ? current.stats : null };
    };
    const whileBuilding = await answer(pendingHost.host, call("get_studio_state"));
    expect(whileBuilding).toMatchObject({ ok: true, result: { metrics: null } });
    const afterCapture = await answer(pendingHost.host, call("capture_view", { camera: "front" }));
    expect(waitCalls).toBe(1);
    expect(pendingHost.log.frames).toBe(1);
    expect(afterCapture).toMatchObject({
      ok: true,
      image: { mimeType: "image/webp" },
      result: {
        view: "whole",
        camera: { yaw: 22.92, distance: 20 },
        metrics: { height_m: 12.5, foliage_instances: 1200, floret_instances: 0 },
      },
    });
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

  it("shrinks the capture to a bounded WebP, falls back to JPEG, rejects blank frames, and refuses what cannot fit", () => {
    const variedPixels = new Uint8ClampedArray([120, 180, 220, 255, 60, 90, 40, 255]);
    const canvas = (types: Record<string, number>, pixels: Uint8ClampedArray = variedPixels) => {
      const sizes: number[] = [];
      const made = {
        width: 2400, height: 1600,
        ownerDocument: { createElement: () => ({
          width: 0, height: 0,
          getContext: () => ({
            drawImage: () => {},
            getImageData: () => ({ data: pixels }),
          }),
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
    // All-transparent RGBA(0,0,0,0) and solid single-color frames are rejected as capture-blank.
    expect(() => encode(canvas({ "image/webp": 5000 }, new Uint8ClampedArray([0, 0, 0, 0, 0, 0, 0, 0])).canvas)).toThrow("capture-blank");
    expect(() => encode(canvas({ "image/webp": 5000 }, new Uint8ClampedArray([0, 0, 0, 255, 0, 0, 0, 255])).canvas)).toThrow("capture-blank");
  });

  it("answers calls one at a time, latches connected on the first successful call, and reports expiry", async () => {
    const { host, log } = fakeStudio({ delay: 5 });
    const { sent, open, wire } = wired();
    const statuses: Status[] = [];
    connect(created, host, s => statuses.push(s), open);
    wire().onopen!();
    // A failed call before any success keeps status on waiting.
    wire().onmessage!({ data: JSON.stringify(call("apply_patch", { set: {} }, "fail0")) });
    // First successful read transitions waiting -> connected and never reverts to waiting.
    wire().onmessage!({ data: JSON.stringify(call("get_studio_state", {}, "init")) });
    wire().onmessage!({ data: JSON.stringify(call("apply_patch", { set: { [path]: 1 }, note: "a" }, "a")) });
    wire().onmessage!({ data: JSON.stringify(call("get_studio_state", {}, "b")) });
    wire().onmessage!({ data: JSON.stringify(call("apply_patch", { set: {} }, "fail1")) });
    wire().onmessage!({ data: JSON.stringify(call("apply_patch", { set: { [path]: 2 }, note: "c" }, "c")) });
    wire().onmessage!({ data: "pong" });
    await vi.waitFor(() => expect(sent).toHaveLength(6));
    expect(log.order).toEqual(["apply AI · a", "apply AI · c"]);
    expect(sent.map(s => JSON.parse(s)).filter(r => r.ok).map(r => [r.id, r.result.step])).toEqual([["init", 0], ["a", 1], ["b", 1], ["c", 2]]);
    expect(statuses).toEqual([
      { kind: "connecting" }, { kind: "waiting" },
      { kind: "working", tool: "apply_patch" }, { kind: "waiting" },
      { kind: "working", tool: "get_studio_state" }, { kind: "connected" },
      { kind: "working", tool: "apply_patch" }, { kind: "applied", step: 1 },
      { kind: "working", tool: "get_studio_state" }, { kind: "connected" },
      { kind: "working", tool: "apply_patch" }, { kind: "connected" },
      { kind: "working", tool: "apply_patch" }, { kind: "applied", step: 2 },
    ]);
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

  it("aborts an in-flight publish on unexpected offline disconnect, restores stage, prevents upload, and releases the lock (S6)", async () => {
    const { host } = fakeStudio();
    const { open, wire } = wired();
    const lifecycle = createPublishLifecycle();
    const statuses: Status[] = [];

    const userOrbit: Orbit = { target: [0, 2, 0], yaw: 1.2, elevation: 0.2, distance: 6, closest: 0.5, furthest: 80 };
    const heroOrbit: Orbit = { target: [0, 6, 0], yaw: 0.4, elevation: 0.3, distance: 20, closest: 1, furthest: 160 };
    let orbit: Orbit | null = userOrbit;
    let view: View = "bare";
    let resolveCapture: (() => void) | null = null;
    const fakeCanvas = {
      width: 1200,
      height: 800,
      ownerDocument: {
        createElement: () => ({
          width: 0,
          height: 0,
          getContext: () => ({
            imageSmoothingEnabled: false,
            imageSmoothingQuality: "low",
            globalCompositeOperation: "source-over",
            fillStyle: "",
            drawImage: () => {},
            getImageData: () => ({ data: new Uint8ClampedArray([120, 180, 220, 255, 60, 90, 40, 255]) }),
            fillRect: () => {},
          }),
          toBlob: (cb: (b: Blob | null) => void, type: string) => cb(new Blob([new Uint8Array(12_000)], { type })),
        }),
      },
    } as unknown as HTMLCanvasElement;

    const stage: ThumbnailStage = {
      orbit: () => orbit,
      look: next => { orbit = next; },
      frame: () => { orbit = heroOrbit; },
      setView: next => { view = next; },
      capture: async <T>(read: (c: HTMLCanvasElement) => T) =>
        await new Promise<T>(resolve => {
          resolveCapture = () => resolve(read(fakeCanvas));
        }),
    };

    const job = vi.fn(async () => ({ buildMs: 30 })) as unknown as typeof import("../trees").libraryJob;
    const upload = vi.fn(async () => new Response(JSON.stringify({ id: "t-1", url: "/?tree=t-1" }), {
      status: 201,
      headers: { "content-type": "application/json" },
    })) as unknown as typeof fetch;

    host.send = fields => lifecycle.run(signal =>
      publish(host.tools.params(), fields, "", signal, {
        capture: async captureSignal => ({
          blob: await captureStageThumbnail(stage, {
            canvas: fakeCanvas,
            currentView: view,
            signal: captureSignal,
            visibility: null,
          }),
          buildMs: 35,
        }),
        job,
        send: upload,
        origin: "https://telperion.test",
      }),
    );

    lifecycle.connect(created, host, s => statuses.push(s), open);
    wire().onopen!();
    wire().onmessage!({
      data: JSON.stringify(call("publish_to_library", {
        common_name: "Beech", author: "ada", licence: "CC0", confirm: true,
      }, "pub-1")),
    });

    await vi.waitFor(() => expect(resolveCapture).not.toBeNull());
    expect(publishing()).toBe(true);
    expect(view).toBe("whole");

    // Unexpected WebSocket drop transitions to offline mid-capture.
    wire().onclose!({ code: 1006 });

    await vi.waitFor(() => expect(publishing()).toBe(false));
    expect(statuses.at(-1)).toEqual({ kind: "offline", reason: "disconnected" });
    expect(view).toBe("bare");
    expect(orbit).toEqual(userOrbit);

    // Late frame after disconnect does not trigger validation or upload.
    resolveCapture!();
    await new Promise(resolve => setTimeout(resolve, 10));
    expect(job).not.toHaveBeenCalled();
    expect(upload).not.toHaveBeenCalled();
  });
});
