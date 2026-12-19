import { createElement } from "react";
import { renderToStaticMarkup as render } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { PRESETS, type TreePreset } from "telperion";
import type { Stage } from "@telperion/render/rust-stage";
import { presetToParams, toFamily } from "@telperion/render/family";
import { LightCycle, PairBar, type TwoTrees } from "./TwoTrees";
import { FEATURED, cycleOf, familyOf, openingSeconds, phaseAt, presetOf, valueText } from "./two-trees";

const [silver, gold] = FEATURED.map(presetOf);
const oak = presetOf("oregon-white-oak");
const names = (first: TreePreset, second: TreePreset) =>
  cycleOf(first, second)!.checkpoints.map(point => `${point.name} ${point.seconds}`);

describe("the pair's light cycle, read off the shipped rows", () => {
  it("names both peaks and both Minglings in time order, a quarter turn apart", () => {
    const cycle = cycleOf(silver, gold)!;
    const quarter = cycle.period / 4;
    expect(names(silver, gold)).toEqual([
      "Silver Peak 0", `First Mingling ${quarter}`, `Gold Peak ${2 * quarter}`, `Second Mingling ${3 * quarter}`,
    ]);
    expect(cycle.checkpoints.map(point => point.label)).toEqual(["Silver", "Mingling", "Gold", "Mingling"]);
    expect(openingSeconds(silver)).toBe(0);
  });

  it("keeps quarter-turn Minglings when only the light depth differs", () => {
    const light = { ...gold.supernatural.light, depth: silver.supernatural.light.depth / 2 };
    const dimmer = { ...gold, supernatural: { ...gold.supernatural, light } };
    expect(names(silver, dimmer)).toEqual(names(silver, gold));
    const shifted = { ...dimmer.supernatural, light: { ...light, shape: light.shape / 2 } };
    expect(names(silver, { ...dimmer, supernatural: shifted })).toEqual([]);
  });

  it("keeps the same instants when the trees change sides, and opens on the left tree's peak", () => {
    expect(names(gold, silver)).toEqual(names(silver, gold));
    expect(openingSeconds(gold)).toBe(cycleOf(silver, gold)!.period / 2);
  });

  it("names nothing for a pair that is not in counterphase, and has no cycle without a moving light", () => {
    expect(cycleOf(silver, oak)).toEqual({ period: silver.supernatural.light.period, checkpoints: [] });
    expect(cycleOf(oak, gold)!.checkpoints).toEqual([]);
    expect(cycleOf(oak, presetOf("european-beech"))).toBeNull();
    expect(openingSeconds(oak)).toBe(0);
    const light = { ...gold.supernatural.light, phase: 0.3 };
    const early = { ...gold, supernatural: { ...gold.supernatural, light } };
    expect(cycleOf(silver, early)!.checkpoints).toEqual([]);
    expect(cycleOf(silver, silver)!.checkpoints).toEqual([]);
  });

  it("gives each named instant the quarter turn around it, across the wrap and before zero", () => {
    const cycle = cycleOf(silver, gold)!;
    const { period } = cycle;
    const at = (seconds: number) => phaseAt(cycle, seconds)!.name;
    expect([0, period / 8 - 0.1, period - 0.1, -0.1, 5 * period].map(at)).toEqual(Array(5).fill("Silver Peak"));
    expect([period / 8 + 0.1, period / 4, period + period / 4].map(at)).toEqual(Array(3).fill("First Mingling"));
    expect(at(period / 2)).toBe("Gold Peak");
    expect(at(-period / 4)).toBe("Second Mingling");
    expect(valueText(cycle, period + period / 4)).toBe(`First Mingling, ${(period / 4).toFixed(1)} of ${period} seconds`);
    expect(valueText(cycleOf(silver, oak)!, 3)).toBe(`3.0 of ${period} seconds`);
    expect(phaseAt(cycleOf(silver, oak)!, 3)).toBeNull();
  });

  it("hands the renderer each preset as authored, through the dials' own conversion", () => {
    for (const tree of PRESETS) expect(familyOf(tree.id)).toEqual(toFamily(presetToParams(tree)));
    expect(familyOf("laurelin").age).toBe(gold.age);
    expect(() => presetOf("nimloth")).toThrow(/Unknown tree preset/);
  });
});

describe("the pair's controls", () => {
  const stage = { playback: () => ({ playing: true, speed: 1, seconds: 0 }) } as unknown as Stage;
  const listen = { current: null };
  const strip = (first: TreePreset, second: TreePreset) =>
    render(createElement(LightCycle, { stage, listen, cycle: cycleOf(first, second) }));
  const two: TwoTrees = {
    shown: FEATURED, asked: FEATURED, holding: true, status: null,
    enter() {}, choose() {}, leave() {}, restored() {},
  };

  it("plays, scrubs, changes speed and jumps to four phases told apart by name", () => {
    const html = strip(silver, gold);
    const period = cycleOf(silver, gold)!.period;
    expect(html).toContain('aria-label="Pause the light cycle"');
    expect(html).toMatch(new RegExp(`<input type="range"[^>]*aria-label="Light cycle position"[^>]*max="${period}"`));
    expect(html.match(/<option value="[\d.]+"[^>]*>[\d.]+×/g)).toHaveLength(5);
    for (const name of ["Silver Peak", "First Mingling", "Gold Peak", "Second Mingling"]) {
      expect(html).toContain(`aria-label="${name}"`);
    }
    expect(html.match(/>Mingling</g)).toHaveLength(2);
    expect(html).toContain('role="status"');
  });

  it("keeps the clock and drops the legend's names for other trees, and says so when no light moves", () => {
    const plain = strip(silver, oak);
    expect(plain).toContain('aria-label="Light cycle position"');
    expect(plain).not.toContain("Mingling");
    const dark = strip(oak, oak);
    expect(dark).toContain("Neither tree carries a light that moves.");
    expect(dark).not.toContain("<input");
  });

  it("offers the way back, every shipped tree on either side, zoom and Frame both", () => {
    const html = render(createElement(PairBar, { two, stage }));
    expect(html).toContain('aria-label="Back to Studio"');
    expect(html).toContain("Telperion &amp; Laurelin");
    expect(html).toContain("<summary>Choose trees</summary>");
    for (const side of ["Left tree", "Right tree"]) expect(html).toContain(side);
    expect(html.match(/<option /g)).toHaveLength(2 * 11);
    expect(html).not.toContain('value="ordinary"');
    for (const label of ["Zoom out", "Zoom in"]) expect(html).toContain(`aria-label="${label}"`);
    expect(html).toContain("Frame both");
    expect(html).not.toContain('role="status"');
  });

  it("names what is growing and holds the controls that would interrupt it", () => {
    const html = render(createElement(PairBar, { two: { ...two, status: "Growing the Two Trees…" }, stage }));
    expect(html).toContain('<span role="status" class="gd-note">Growing the Two Trees…</span>');
    expect(html.match(/disabled=""/g)).toHaveLength(3);
  });
});
