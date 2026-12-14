import { readFileSync } from "node:fs";
import { expect, test, vi } from "vitest";
import { PRESETS, presetById } from "telperion/presets";
import { presetToParams } from "@telperion/render/family";
import { initialTree, studioLink, studioTree } from "./bridge";
import { tools, View } from "./view";
import palette from "./palette.json";

test.each(["grove", "landscape"])("%s redirects without losing state", (route) => {
  const html = readFileSync("apps/" + route + "/" + route + ".html", "utf8");
  const url = new URL("https://example.org/" + route + "?bench=1&density=512#oak");
  let target: string | undefined;
  Function(
    "location",
    html.match(/<script>(.*)<\/script>/)![1],
  )({
    search: url.search,
    hash: url.hash,
    replace: (path: string) => (target = new URL(path, url).href),
  });
  expect(target).toBe("https://example.org/world.html?bench=1&density=512#oak");
});

test("Studio recipe roundtrip retains edits, seed, age and baseline", () => {
  const params = presetToParams(presetById("silver-birch"));
  params.family.traits.roots.reach = 2.5;
  params.family.age = 19;
  params.seed = 233;
  const link = new URL(studioLink(params), "http://localhost/");
  expect(initialTree(link.search)).toEqual(params);
  expect(studioTree(link.search.replace("worldTree", "studioTree"))).toEqual(params);
});

test("hotkeys and species match the public palette", () => {
  expect(tools).toEqual(["Fell", "Plant", "Prune", "Walk", "Inspect"]);
  expect(new Set(Object.values(palette).flat())).toEqual(new Set(PRESETS.map((p) => p.id)));
});

test("diagnostic overlays project back onto the tool ray", () => {
  vi.stubGlobal("innerWidth", 390);
  vi.stubGlobal("innerHeight", 844);
  const view = Object.create(View.prototype) as View;
  view.pose({ position: [5, 14, 7], target: [1, 2, -4] });
  const v = view.ray(221, 341);
  const p = view.project([5 + v[0] * 10, 14 + v[1] * 10, 7 + v[2] * 10]);
  expect(p.x).toBeCloseTo(221);
  expect(p.y).toBeCloseTo(341);
  vi.unstubAllGlobals();
});

test("a retained worker tops and repacks summer wood, then regrows on the same session", async () => {
  const { loadModule } = await import("@telperion/render/module");
  const { WebTreeWorker } = await import("@telperion/render/bindings");
  const { wire } = await import("telperion/internal/wire");
  await loadModule();
  const worker = new WebTreeWorker();
  try {
    const family = presetById("ordinary");
    family.age = 40;
    family.skeleton.seed = 42;
    const before = JSON.parse(worker.stepTreeYear(0, wire(family), 25));
    const previous = worker.packTree(0, 0.3, 0.014, false);
    const cut = JSON.parse(worker.topTree(0, before.center[2] * 0.85));
    expect(cut.leaf_area).toBeLessThan(before.leaf_area);
    expect(worker.currentAge(0)).toBe(25);
    expect(worker.packTree(0, 0.3, 0.014, false).length).toBeLessThan(previous.length);
    const later = JSON.parse(worker.stepTreeYear(0, "", 40));
    expect(later.leaf_area).toBeGreaterThan(cut.leaf_area);
  } finally {
    worker.free();
  }
});
