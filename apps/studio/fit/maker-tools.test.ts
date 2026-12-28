import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { OPENING_PARAMS } from "@telperion/render/params";
import type { LiveTool } from "../../../workers/mcp/src/protocol";
import { TreeMaker, unable } from "../maker/maker";
import type { Answer, Ask, Told } from "../maker/wire";
import { Easel } from "./maker-tools";
import { answer } from "./mcp-client";
import { Reins } from "./reins";
import { fakeStudio, type Options } from "./testing";

const tree = OPENING_PARAMS.family;
const LOOK: Answer = { text: "Look.\n", tree, from: tree, season: "leaf", picture: { mimeType: "image/webp", data: "AAAA" },
  measures: { height_m: { is: 14, range: [13, 18], met: true }, sky: { is: 0.2, range: [0.07, 0.11], met: false } } };
const START = { species: "Paper birch", scientific_name: "Betula papyrifera", from: { "silver-birch": 1 }, seen: {}, fruit: { none: "season" },
  sizes: { height_m: { low: 13, high: 18, source: "a garden's page" } } };

/** A maker whose worker answers by hand. */
function crew() {
  const asked: Ask[] = [];
  let told: (told: Told) => void = () => {};
  const worker = {
    postMessage: (ask: Ask) => { asked.push(ask); },
    terminate: vi.fn(),
    set onmessage(hear: (event: { data: Told }) => void) { told = data => hear({ data }); },
  };
  const tell = async (given: Answer) => {
    const last = asked.findLast(ask => ask.type === "step")!;
    told({ type: "answer", id: (last as { id: number }).id, answer: given });
    await new Promise(resolve => setTimeout(resolve));
  };
  return { asked, tell, tree: new TreeMaker(() => {}, () => worker as unknown as Worker), terminate: worker.terminate };
}

function studio(options: Options = {}) {
  const made = fakeStudio(options), workers = crew(), reins = new Reins(), base = made.host.tools;
  let seen = true;
  Object.defineProperty(made.host, "tools", { get: () => reins.held(base) });
  const easel = new Easel(() => made.host.tools, () => seen);
  Object.assign(made.host, { reins, maker: { tree: workers.tree, easel } });
  const call = (tool: LiveTool, args = {}) => answer(made.host, { type: "call", id: "1", tool, args });
  const take = () => { reins.take(); easel.clear(); workers.tree.halt(Error("taken-over")); };
  const started = async () => {
    const reply = call("start_tree", START);
    await vi.waitFor(() => expect(workers.asked.some(ask => ask.type === "step")).toBe(true));
    await workers.tell({ ...LOOK, look: 1 });
    return reply;
  };
  return { ...made, ...workers, maker: workers.tree, reins, easel, call, take, started, look: (on: boolean) => { seen = on; } };
}
const notes = (steps: { note?: string }[]) => steps.map(step => step.note);

beforeEach(() => {
  vi.stubGlobal("navigator", { hardwareConcurrency: 8, gpu: { requestAdapter: async () => ({}) } });
  vi.stubGlobal("matchMedia", () => ({ matches: false }));
  vi.stubGlobal("OffscreenCanvas", class {});
});
afterEach(() => vi.unstubAllGlobals());

describe("a tree an AI makes in the page", () => {
  it("tells the page each look with its sentence, picture, measures and tree", async () => {
    const { maker, started, call, tell, host } = studio();
    expect(await started()).toMatchObject({ ok: true, result: { look: 1, text: "Look.\nThe Studio shows it in summer leaf." }, image: { data: "AAAA" } });
    const reply = call("improve_tree", { why: "The top is a thin spire.", moves: [] });
    expect(maker.state).toMatchObject({ species: "Paper birch", doing: "growing", said: "The top is a thin spire." });
    await tell({ ...LOOK, look: 2 });
    await reply;
    expect(maker.state!.looks).toMatchObject([{ n: 1, met: 1, asked: 2 }, { n: 2, said: "The top is a thin spire.", picture: "data:image/webp;base64,AAAA", tree: { family: tree } }]);
    expect(maker.state!.facts).toEqual([{ name: "height_m", low: 13, high: 18, source: "a garden's page" }]);
    const end = call("finish_tree", {});
    await tell({ text: "Done.\n", tree, from: tree, look: 2, belief: "second look", stands: { bark: "off" }, gaps: ["no curling bark"], left: [] });
    await end;
    expect(maker.state).toMatchObject({ doing: "finished", finish: { look: 2, belief: "second look", gaps: ["no curling bark"] } });
    expect(host.draft()).toMatchObject({ common_name: "Paper birch", scientific_name: "Betula papyrifera", notes: "height 13 to 18 m: a garden's page" });
  });

  it("puts every look made while the tab was hidden on the timeline", async () => {
    const { started, call, tell, steps, easel, look } = studio();
    look(false);
    await started();
    const reply = call("improve_tree", { why: "Its limbs hang too little.", moves: [] });
    await tell({ ...LOOK, look: 2 });
    await reply;
    expect(steps).toHaveLength(1);
    look(true);
    await easel.turn();
    expect(notes(steps)).toEqual(["Starting tree", "AI · Paper birch, look 1", "AI · look 2: Its limbs hang too little."]);
  });

  it("keeps the names of the user's own tree until another is begun", async () => {
    const { host, started } = studio();
    host.setDraft({ ...host.draft(), common_name: "Old oak", author: "ada", tags: ["oak"], notes: "of the oak" });
    await started();
    expect(host.draft()).toMatchObject({ common_name: "Paper birch", author: "ada", tags: [] });
    expect(host.draft().notes).not.toContain("oak");
  });

  it("is refused in plain words on a phone and without WebGPU, before anything is loaded", async () => {
    expect(await unable({ navigator, phone: true })).toMatch(/needs a computer/);
    vi.stubGlobal("navigator", {});
    const { call, asked } = studio();
    for (const tool of ["begin_tree", "start_tree"] as const) expect(await call(tool, START)).toMatchObject({ ok: false, error: expect.stringMatching(/WebGPU/) });
    expect(asked).toEqual([]);
  });
});

describe("the person takes over", () => {
  it("drops the look under way and refuses the next until they hand back", async () => {
    const { started, call, take, tell, asked, steps, reins, maker } = studio();
    await started();
    const flying = call("improve_tree", { why: "More limbs.", moves: [] });
    expect(maker.state!.doing).toBe("growing");
    take();
    expect(await flying).toMatchObject({ ok: false, error: expect.stringMatching(/taken over.*Let the AI go on/) });
    expect(asked.at(-1)).toEqual({ type: "halt" });
    // What the worker still had to say comes too late.
    await tell({ ...LOOK, look: 2 });
    expect(maker.state).toMatchObject({ doing: "taken", looks: [{ n: 1 }] });
    const count = steps.length;
    for (const tool of ["improve_tree", "apply_patch", "set_view", "publish_to_library", "set_tree_metadata"] as const)
      expect(await call(tool, {})).toMatchObject({ ok: false, error: expect.stringMatching(/^taken-over/) });
    expect(steps).toHaveLength(count);
    expect(await call("get_studio_state")).toMatchObject({ ok: true, result: { taken_over: expect.any(String) } });

    reins.give();
    maker.resume();
    expect(await call("get_studio_state")).toMatchObject({ ok: true, result: { handed_back: expect.any(String) } });
    const next = call("improve_tree", { why: "More limbs.", moves: [] });
    await tell({ ...LOOK, look: 2 });
    expect(await next).toMatchObject({ ok: true, result: { look: 2 } });
  });

  it("drops an edit that is still growing", async () => {
    const { call, take, steps } = studio({ delay: 30 });
    const flying = call("set_tree_basics", { age: 60 });
    take();
    expect(await flying).toMatchObject({ ok: false, error: expect.stringMatching(/^taken-over/) });
    await new Promise(resolve => setTimeout(resolve, 50));
    expect(steps).toHaveLength(1);
  });

  it("forgets the looks that waited for the tab to be seen", async () => {
    const { started, take, look, easel, steps } = studio();
    look(false);
    await started();
    take();
    look(true);
    await easel.turn();
    expect(steps).toHaveLength(1);
  });
});
