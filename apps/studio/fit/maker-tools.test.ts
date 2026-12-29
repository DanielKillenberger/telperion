import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { OPENING_PARAMS } from "@telperion/render/params";
import type { LiveTool } from "../../../workers/mcp/src/protocol";
import { TreeMaker } from "../maker/maker";
import type { Answer, Ask, Making, Told } from "../maker/wire";
import { fields } from "./draft";
import { Maker, unable } from "./maker-tools";
import { answer } from "./mcp-client";
import { Reins } from "./reins";
import { fakeStudio, type Options } from "./testing";

const tree = OPENING_PARAMS.family;
const LOOK: Answer = { text: "Look.\n", tree, from: tree, season: "leaf", picture: { mimeType: "image/webp", data: "AAAA" },
  measures: { height_m: { is: 14, range: [13, 18], met: true }, sky: { is: 0.2, range: [0.07, 0.11], met: false } } };
const START = { species: "Paper birch", scientific_name: "Betula papyrifera", from: { "silver-birch": 1 }, seen: {}, fruit: { none: "season" }, wood: "silver-birch",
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
  const last = () => (asked.findLast(ask => ask.type === "step") as { id: number }).id;
  const say = async (what: Told) => {
    told(what);
    await new Promise(resolve => setTimeout(resolve));
  };
  const tell = (answer: Answer | Making) => say({ type: "answer", id: last(), answer });
  const refuse = (error: string) => say({ type: "refused", id: last(), error });
  return { asked, tell, refuse, tree: new TreeMaker(() => {}, () => worker as unknown as Worker), terminate: worker.terminate };
}

function studio(options: Options = {}) {
  const made = fakeStudio(options), workers = crew(), reins = new Reins(), base = made.host.tools;
  let seen = true;
  // As the page holds them: the AI's hand on the draft, and the person's.
  const mine = made.host.setDraft.bind(made.host);
  made.host.setDraft = reins.guard(mine);
  Object.defineProperty(made.host, "tools", { get: () => reins.held(base) });
  Object.assign(made.host, { reins, visible: () => seen });
  const maker = new Maker(made.host, undefined, workers.tree), { easel } = maker;
  made.host.maker = maker;
  const call = (tool: LiveTool, args = {}) => answer(made.host, { type: "call", id: "1", tool, args });
  const take = () => { reins.take(); easel.clear(); workers.tree.halt(Error("taken-over")); };
  const started = async () => {
    const reply = call("start_tree", START);
    await vi.waitFor(() => expect(workers.asked.some(ask => ask.type === "step")).toBe(true));
    await workers.tell({ ...LOOK, look: 1 });
    return reply;
  };
  const end = () => { reins.end(); maker.end(); };
  const wait = async () => { await maker.easel.turn(); await new Promise(resolve => setTimeout(resolve)); };
  return { ...made, ...workers, mine, end, wait, maker: workers.tree, reins, easel, call, take, started, look: (on: boolean) => { seen = on; } };
}
const notes = (steps: { note?: string }[]) => steps.map(step => step.note);

beforeEach(() => {
  vi.stubGlobal("navigator", { hardwareConcurrency: 8, gpu: { requestAdapter: async () => ({}) } });
  vi.stubGlobal("matchMedia", () => ({ matches: false }));
  vi.stubGlobal("OffscreenCanvas", class {});
});
afterEach(() => vi.unstubAllGlobals());

describe("a tree an AI makes in the page", () => {
  it("shows the AI every start by its number before it chooses", async () => {
    const { asked, call, tell } = studio();
    const reply = call("begin_tree");
    await vi.waitFor(() => expect(asked.some(ask => ask.type === "step")).toBe(true));
    await tell({ text: "", starts: [{ id: "teak", flowers: null }, { id: "date-palm", flowers: null }], picture: { mimeType: "image/jpeg", data: "AAAA" } });
    expect(await reply).toMatchObject({ ok: true, image: { mimeType: "image/jpeg", data: "AAAA" },
      result: { starts: [{ n: 1, id: "teak" }, { n: 2, id: "date-palm" }] } });
  });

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

describe("a step that comes to nothing", () => {
  it("is refused before it grows where its notes are too long, and a size without a value harms nothing", async () => {
    const { host, call, asked, refuse, started, maker } = studio();
    host.setDraft({ ...host.draft(), common_name: "Paper birch", notes: "x".repeat(4090) });
    expect(await call("start_tree", START)).toMatchObject({ ok: false, error: expect.stringMatching(/^invalid-research/) });
    expect(asked).toEqual([]);
    host.setDraft({ ...host.draft(), notes: "" });
    const odd = call("start_tree", { ...START, sizes: { height_m: null, crown_width_m: { low: null, high: null, source: "a page" } } });
    await vi.waitFor(() => expect(asked.some(ask => ask.type === "step")).toBe(true));
    expect(maker.state!.facts).toEqual([]);
    await refuse("unknown-start · nonsense");
    expect(await odd).toMatchObject({ ok: false });
    asked.length = 0;
    for (const species of [null, 42]) expect(await call("start_tree", { ...START, species })).toMatchObject({ ok: false });
    expect(asked).toEqual([]);
    await started();
    expect(maker.state).toMatchObject({ looks: [{ n: 1 }] });
  });

  it("leaves the tree, its names and its looks when the next start is refused", async () => {
    const { host, maker, started, call, asked, refuse } = studio();
    await started();
    await call("set_tree_metadata", { author: "ada" });
    const reply = call("start_tree", { ...START, species: "Oak", scientific_name: "Quercus robur", from: { nonsense: 1 } });
    await vi.waitFor(() => expect(asked.filter(ask => ask.type === "step")).toHaveLength(2));
    await refuse("unknown-start · nonsense");
    expect(await reply).toMatchObject({ ok: false });
    expect(maker.state).toMatchObject({ species: "Paper birch", doing: "thinking", looks: [{ n: 1 }] });
    expect(host.draft()).toMatchObject({ common_name: "Paper birch", scientific_name: "Betula papyrifera" });
  });

  it("keeps growing when a second step is asked for meanwhile", async () => {
    const { maker, started, call, tell, refuse } = studio();
    await started();
    const first = call("improve_tree", { why: "More limbs.", moves: [] });
    await tell({ status: "making", seconds: 18, trees: 30 });
    expect(await first).toMatchObject({ ok: true, result: { status: "making" } });
    const second = call("improve_tree", { why: "Fewer limbs.", moves: [] });
    await refuse("making · The step before is not looked at yet; call look_at_tree");
    expect(await second).toMatchObject({ ok: false });
    expect(maker.state).toMatchObject({ doing: "growing", said: "More limbs." });
    const look = call("look_at_tree", {});
    await tell({ ...LOOK, look: 2 });
    expect(await look).toMatchObject({ ok: true, result: { look: 2 } });
  });
});

describe("a finished tree the page has not drawn yet", () => {
  it("is not published until the Studio shows it", async () => {
    const { host, started, call, look, easel } = studio();
    look(false);
    await started();
    for (const tool of ["get_publish_payload", "publish_to_library", "add_research"] as const)
      expect(await call(tool, { notes: "once" })).toMatchObject({ ok: false, error: expect.stringMatching(/^pending.*tab/) });
    look(true);
    await easel.turn();
    expect(await call("get_publish_payload", {})).toMatchObject({ ok: true });
    expect(host.draft().notes).not.toContain("once");
  });

  it("leaves the names with the tree that stands when its first look is dropped, and gives them with the next", async () => {
    const { host, started, call, tell, take, reins, maker, look, wait } = studio();
    host.setDraft({ ...host.draft(), common_name: "Old oak" });
    look(false);
    await started();
    take();
    look(true);
    await wait();
    expect(host.draft().common_name).toBe("Old oak");
    reins.give();
    maker.resume();
    const next = call("improve_tree", { why: "More limbs.", moves: [] });
    await tell({ ...LOOK, look: 2 });
    await next;
    await wait();
    expect(host.draft().common_name).toBe("Paper birch");
  });

  it("takes its names where the person puts it back by hand after taking over", async () => {
    const { host, started, take, look, wait, easel, mine } = studio();
    host.setDraft({ ...host.draft(), common_name: "Old oak" });
    look(false);
    await started();
    take();
    look(true);
    await wait();
    expect(host.draft().common_name).toBe("Old oak");
    easel.stands(names => mine(names(host.draft())));
    expect(host.draft().common_name).toBe("Paper birch");
  });

  it("stands with its names where the notes were filled while it grew", async () => {
    const { host, started, look, wait, call } = studio();
    look(false);
    await started();
    const notes = "x".repeat(4090);
    host.setDraft({ ...host.draft(), common_name: "Paper birch", notes });
    look(true);
    await wait();
    expect(host.draft()).toMatchObject({ common_name: "Paper birch", scientific_name: "Betula papyrifera", notes });
    expect(await call("remove_research", { clear_notes: true })).toMatchObject({ ok: true });
  });

  it("says so where the Studio cannot draw it", async () => {
    const made = studio();
    const { apply } = made.host.tools;
    vi.spyOn(made.reins, "held").mockImplementation(tools => ({ ...tools, apply: async () => { throw Error("build-refused · too large"); } }));
    await made.started();
    expect(await made.call("get_publish_payload", {})).toMatchObject({ ok: false, error: expect.stringMatching(/^not-shown.*too large/) });
    expect(apply).toBeDefined();
  });

  it("carries no species from the known tree it grew from", async () => {
    const { host, started } = studio();
    await started();
    const from = { scientific_name: "Picea abies", tags: ["norway-spruce"], notes: "Started from Norway spruce.", sources: [] };
    host.setDraft({ ...host.draft(), scientific_name: "", notes: "" });
    expect(fields(host.draft(), {}, from)).toMatchObject({ scientific_name: "", tags: [], notes: from.notes });
    expect(fields(host.draft(), {}, from)).not.toHaveProperty("made");
  });
});

describe("the AI's session ends", () => {
  it("leaves the tree with a person who had taken over when the same session comes back, not when another begins", async () => {
    const { reins, call, take, end } = studio();
    take();
    end();
    reins.begin(false);
    expect(await call("set_tree_basics", { age: 60 })).toMatchObject({ ok: false, error: expect.stringMatching(/^taken-over/) });
    end();
    reins.begin(true);
    expect(await call("set_tree_basics", { age: 60 })).toMatchObject({ ok: true });
  });

  it("drops what grows and what waits to be shown", async () => {
    const { started, call, end, look, easel, steps, maker, terminate } = studio({ delay: 20 });
    look(false);
    await started();
    look(true);
    const flying = call("set_tree_basics", { age: 60 });
    end();
    expect(await flying).toMatchObject({ ok: false, error: expect.stringMatching(/session has ended/) });
    await easel.turn();
    await new Promise(resolve => setTimeout(resolve, 40));
    expect(steps).toHaveLength(1);
    expect(maker.state).toBeNull();
    expect(terminate).toHaveBeenCalled();
  });
});

describe("the person takes over", () => {
  it("lets no step begin that was still asking whether the browser can draw", async () => {
    let adapter: (there: object) => void = () => {};
    vi.stubGlobal("navigator", { hardwareConcurrency: 8, gpu: { requestAdapter: () => new Promise(resolve => { adapter = resolve; }) } });
    const { call, take, asked } = studio();
    const flying = call("start_tree", START);
    await new Promise(resolve => setTimeout(resolve));
    take();
    adapter({});
    expect(await flying).toMatchObject({ ok: false, error: expect.stringMatching(/^taken-over/) });
    await new Promise(resolve => setTimeout(resolve));
    expect(asked.filter(ask => ask.type === "step")).toEqual([]);
  });

  it("drops the look under way and refuses the next until they hand back", async () => {
    const { started, call, take, tell, asked, steps, reins, maker } = studio();
    await started();
    const flying = call("improve_tree", { why: "More limbs.", moves: [] });
    expect(maker.state!.doing).toBe("growing");
    take();
    expect(await flying).toMatchObject({ ok: false, error: expect.stringMatching(/taken over.*Let the AI go on/) });
    expect(asked.at(-1)).toEqual({ type: "halt", unseen: true });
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
