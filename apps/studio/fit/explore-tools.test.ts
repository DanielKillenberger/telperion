import { beforeAll, describe, expect, it } from "vitest";
import { loadModule } from "@telperion/render/module";
import { OPENING_PARAMS } from "@telperion/render/params";
import type { LiveTool } from "../../../workers/mcp/src/protocol";
import { TOOLS } from "../../../workers/mcp/src/tools";
import { FIND } from "../../../library/claim";
import { MOODS } from "../explore/moods";
import { partOf } from "../explore/space";
import { KEEPS } from "../explore/steps";
import type { Grow } from "../explore/further";
import type { Metrics } from "../explore/stands";
import { far } from "../explore/steps";
import { GrowthRefused } from "../growth-client";
import { findTree, goFurther, moreLikeThis } from "./explore-tools";
import { run, type Host } from "./mcp-tools";
import { fakeStudio, measures } from "./testing";
import { changes } from "./tools";

beforeAll(loadModule);

const go = async (host: Host, tool: LiveTool, args: Record<string, unknown> = {}) =>
  (await run(host, tool, args)).result as Record<string, any>;
const refusal = (host: Host, tool: LiveTool, args: Record<string, unknown> = {}) =>
  run(host, tool, args).then(() => "", (error: Error) => error.message);

describe("the explorer's tools", () => {
  it("name the page's own moods and parts, which the relay cannot import", () => {
    const given = (name: string) => TOOLS.find(tool => tool.name === name)!.inputSchema.properties as Record<string, any>;
    expect(given("find_new_tree").mood.enum).toEqual(MOODS.map(mood => mood.id));
    for (const name of ["more_like_this", "go_further_out"]) expect(given(name).keep.items.enum).toEqual(KEEPS);
  });

  it("find a tree, step from it and go further out, each a step of the timeline", async () => {
    const { host, steps, log } = fakeStudio();
    expect(await go(host, "find_new_tree")).toMatchObject({ step: 1, tree: { base_preset: null, changed_rows: 0 } });
    const found = host.tools.params();
    expect(await go(host, "more_like_this", { keep: ["bark", "crown"] })).toMatchObject({ step: 2, kept: ["bark", "crown"] });
    expect(Object.keys(changes(found, host.tools.params())).map(partOf).filter(part => ["bark", "habit", "root"].includes(part))).toEqual([]);
    const { direction, step, next } = await go(host, "go_further_out");
    expect(step).toBe(3);
    expect(next).toContain("Pass this direction");
    expect(await go(host, "go_further_out", { direction })).toMatchObject({ step: 4, direction });
    // Two steps are the page's two steps, counted from where the way began.
    expect(changes(far(steps[2].params, [], direction, 8), host.tools.params())).toEqual({});
    expect(steps.map(one => one.note)).toEqual(["Starting tree", "AI · a new tree", "AI · more like this, keeping bark and crown", "AI · further out", "AI · further out"]);
    expect(log.reframes).toBe(4);
    // Every one can be gone back to, as any edit.
    await go(host, "revert_to_step", { step: 1 });
    expect(host.tools.params()).toBe(found);
  });

  it("leaves the page alone where a direction ends, and says why", async () => {
    const { host, steps } = fakeStudio({ measure: async wire => ({ ...measures(wire, 1), crown_width_m: { value: 0.1 } }) });
    expect(await go(host, "go_further_out", { direction: 7 })).toMatchObject({ status: "ended", direction: 7, ended: "no tree" });
    expect(steps).toHaveLength(1);
    const refused = fakeStudio({ measure: async () => { throw new GrowthRefused("out of its bounds"); } });
    expect(await go(refused.host, "go_further_out")).toMatchObject({ status: "ended", ended: "refused" });
    // A worker that breaks down says nothing of the tree, and is asked again.
    let broken = true;
    const { host: weak } = fakeStudio({ measure: async wire => { if (broken) throw Error("crashed"); return measures(wire); } });
    expect(await refusal(weak, "go_further_out", { direction: 7 })).toContain("not-grown");
    broken = false;
    expect(await go(weak, "go_further_out", { direction: 7 })).toMatchObject({ step: 1 });
  });

  it("answers before the call's time is up, and is asked again", async () => {
    const never = () => new Promise<never>(() => {});
    expect(await goFurther(never, OPENING_PARAMS, { keep: ["bark"], direction: 9 }, 5)).toMatchObject({ say: { status: "running", direction: 9, kept: ["bark"] } });
  });

  it("goes on with the tree it was at, however slow the machine", async () => {
    for (const ask of [(grow: Grow) => findTree(grow, {}, 20), (grow: Grow) => moreLikeThis(grow, OPENING_PARAMS, {}, 20)]) {
      const asked: string[] = [], done = new Map<string, Promise<Metrics>>();
      const slow: Grow = params => {
        const key = JSON.stringify(params.family);
        if (!done.has(key)) { asked.push(key); done.set(key, new Promise(resolve => setTimeout(() => resolve(measures("a")), 70))); }
        return done.get(key)!;
      };
      let found = await ask(slow);
      expect(found).toMatchObject({ say: { status: "running" } });
      for (let calls = 0; !("params" in found) && calls < 9; calls++) found = await ask(slow);
      expect("params" in found && JSON.stringify(found.params.family)).toBe(asked[0]);
      expect(asked).toHaveLength(1);
    }
  });

  it("refuses a mood, a part or a direction it does not know, and to keep everything", async () => {
    const { host } = fakeStudio();
    expect(await refusal(host, "find_new_tree", { mood: "gloomy" })).toContain("blossom, umbrellas, red-and-gold, small");
    expect(await refusal(host, "more_like_this", { keep: ["roots"] })).toContain("crown, leaves, bark, flowers");
    expect(await refusal(host, "more_like_this", { keep: [...KEEPS] })).toContain("nothing-left");
    expect(await refusal(host, "go_further_out", { direction: -1 })).toContain("bad-argument · direction");
    expect(await refusal(fakeStudio({ visible: false }).host, "find_new_tree")).toBe("studio-hidden");
  });

  it("claims a find for the visitor, on its own shelf and never by itself", async () => {
    const { host, log } = fakeStudio();
    expect(await refusal(host, "claim_tree", { name: "Lantern", finder: "Mira" })).toContain("not-a-find");
    await go(host, "find_new_tree");
    // Another licence than the library's is refused, and nothing of the call is kept.
    expect(await refusal(host, "claim_tree", { name: "Lantern", finder: "Mira", licence: "CC BY 4.0", confirm: true })).toContain("cannot have another licence");
    expect([host.draft().common_name, log.published, log.sent]).toEqual(["", 0, []]);
    expect(await go(host, "claim_tree", { name: "Lantern" })).toMatchObject({ status: "incomplete_draft", missing_fields: ["author"] });
    expect(await go(host, "claim_tree", { name: "Lantern", finder: "Mira" })).toMatchObject({ status: "ready_to_publish" });
    expect([log.published, log.sent.length]).toEqual([1, 0]);
    expect(await go(host, "claim_tree", { name: "Lantern", finder: "Mira", confirm: true })).toMatchObject({ status: "published" });
    expect(log.sent).toEqual([expect.objectContaining({ common_name: "Lantern", author: "Mira", tags: [FIND], scientific_name: "", sources: [] })]);
    // Shaped by hand it is no find any more.
    await go(host, "apply_patch", { set: { "/traits/form/shootMaxM": 1 } });
    expect(await refusal(host, "claim_tree", { name: "Lantern", finder: "Mira" })).toContain("not-a-find");
    await go(host, "publish_to_library", { confirm: true });
    expect(log.sent.at(-1)!.tags).not.toContain(FIND);
  });

  it("leaves the claim to the visitor where Studio has a human check", async () => {
    const { host, log } = fakeStudio({ human: true });
    await go(host, "find_new_tree");
    expect(await go(host, "claim_tree", { name: "Lantern", finder: "Mira", confirm: true })).toMatchObject({ status: "awaiting_user_confirmation" });
    expect([log.published, log.sent.length]).toEqual([1, 0]);
  });
});
