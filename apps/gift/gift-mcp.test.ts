import { afterEach, expect, it, vi } from "vitest";
import { applyDesign } from "../../library/gift-rows";
import { answer, encode } from "../studio/fit/mcp-client";
import { run } from "../studio/fit/mcp-tools";
import { giftHost } from "./gift-mcp";
import type { GiftState } from "./gift-api";
import type { Stage } from "./gift-stage";

afterEach(() => vi.unstubAllGlobals());

function setup() {
  vi.stubGlobal("document", { hidden: false });
  const stage = {
    renderer: { scene: () => "{}" }, view: "whole", orbit: null, stats: null, show: vi.fn(),
    capture: vi.fn(async () => "data:image/webp;base64,AAAA"),
  };
  const adapter = giftHost(stage as unknown as Stage, { seed: 15, family: null } as GiftState);
  adapter.begin();
  return { ...adapter, stage };
}

it("uses Studio capture and refuses publishing, research and wood even with citations", async () => {
  const { host, finish, stage } = setup();
  const result = await answer(host, { type: "call", tool: "capture_view", args: {}, id: "1" });
  expect(result).toMatchObject({ ok: true, image: { mimeType: "image/webp", data: "AAAA" } });
  expect(stage.capture).toHaveBeenCalledWith(encode);
  for (const tool of ["publish_to_library", "get_publish_payload", "add_research", "remove_research",
    "set_tree_metadata"] as const) await expect(run(host, tool, {})).rejects.toThrow("Unavailable");
  await expect(run(host, "apply_patch", {
    set: { "/traits/wood/rhoDry": 450, "/material/barkRed": 0.2 }, source: "source",
  })).rejects.toThrow("Unavailable");
  expect(stage.show).not.toHaveBeenCalled();
  expect(finish()).toBeNull();
  await expect(run(host, "select_preset", { id: "silver-birch" })).rejects.toThrow("Unavailable");
});

it("saves exactly the last drawn tree through multiple edits, reversions and a same-species reset", async () => {
  const { host, finish, begin, stage } = setup();
  await run(host, "select_preset", { id: "silver-birch" });
  await run(host, "set_tree_basics", { seed: 0, age: 180 });
  expect(host.tools.params().family.age).toBe(60);
  await run(host, "set_tree_basics", { age: 1 });
  await run(host, "apply_patch", { set: { "/surface/cambialFluting": 0.64 } });
  await run(host, "apply_patch", { set: { "/material/barkRed": 0.2 } });
  await run(host, "apply_patch", { set: { "/material/barkRed": 0.3 } });
  await run(host, "revert_to_step", { step: 5 });
  const saved = applyDesign(finish()!, { species: "european-beech", family: null, seed: 15 });
  expect(saved.family).toEqual(stage.show.mock.calls.at(-1)![0]);
  expect(saved.family).toMatchObject({ age: 12, skeleton: { seed: 0 }, surface: { cambialFluting: 0.64 },
    material: { barkRed: 0.2 } });
  begin();
  await run(host, "select_preset", { id: "silver-birch" });
  expect(applyDesign(finish()!, { ...saved, seed: 0 }).family).toEqual(stage.show.mock.calls.at(-1)![0]);
});
