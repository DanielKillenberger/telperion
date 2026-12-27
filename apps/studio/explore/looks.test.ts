import { beforeAll, describe, expect, it } from "vitest";
import { CATALOGUE } from "../../../src/browser/presets.generated";
import { loadModule } from "@telperion/render/module";
import { apart, glance, lead, looksOf, nearestShape, worth, type Glance } from "./looks";

beforeAll(loadModule);
const beech = CATALOGUE.find(({ id }) => id === "european-beech")!.family;
const cherry = CATALOGUE.find(({ id }) => id === "yoshino-cherry")!.family;
const metrics = (height: number, width: number, base = height / 4) => ({
  height_m: { value: height }, crown_width_m: { value: width }, crown_base_m: { value: base },
  leaf_area_m2: { value: width * width }, retained_instances: { value: 60_000 }, dbh_m: { value: height / 60 }, leaf_hang_deg: { value: 20 }, crown_fills: { value: 0.35 },
  foliage_length_m: { median: 0.07 }, foliage_width_m: { median: 0.04 },
});
const round = glance(beech, metrics(12, 9)), slim = glance(beech, metrics(12, 4)), flat = glance(beech, metrics(8, 14, 3));
const pink = glance(cherry, metrics(12, 9));

describe("which trees a sheet leads with", () => {
  it("names what the eye takes in", () => {
    expect(looksOf(slim)).toContain("column");
    expect(looksOf(flat)).toContain("umbrella");
    expect(looksOf(glance(beech, metrics(30, 22)))).toContain("giant");
    expect(looksOf(pink)).toContain("blossom");
    // The same tree on a day its flowers are over.
    const summer = { ...cherry, bloom: { ...cherry.bloom, displayPhase: 0.5 } };
    expect(looksOf(glance(summer, metrics(12, 9)))).not.toContain("blossom");
  });

  it("values a tree by how far it is from those the sheet has", () => {
    expect(apart(round, round)).toBe(0);
    expect(apart(round, flat)).toBeCloseTo(apart(flat, round));
    expect(worth(round, [round])).toBeLessThan(worth(slim, [round]));
    // A look the sheet lacks counts once, then no more.
    expect(worth(pink, [round])).toBeGreaterThan(worth(pink, [round, pink]));
  });

  it("only chooses: a sparse tree is worth less, and still something", () => {
    const sparse: Glance = { ...flat, fills: 0.02 };
    expect(worth(sparse, [round])).toBeLessThan(worth(flat, [round]));
    expect(worth(sparse, [round])).toBeGreaterThan(0);
  });

  it("counts petals as it counts leaves: a tree in flower is not bare", () => {
    const few = { ...metrics(12, 9), crown_fills: { value: 0.02 } };
    expect(glance(cherry, few).fills).toBeGreaterThan(1.5 * glance(beech, few).fills!);
  });

  it("seldom takes a tree that reads as a known one, and never leads with a bare one", () => {
    const like = { ...slim, strange: 0.4 }, unlike = { ...slim, strange: 2.4 }, bare = { ...pink, fills: 0.04, strange: 5 };
    expect(worth(like, [round])).toBeLessThan(worth(unlike, [round]));
    expect(worth(unlike, [round])).toBe(worth(slim, [round]));
    expect(lead([like, bare, unlike], [])).toBe(2);
    expect(lead([bare], [])).toBe(0);
    // As the first of a sheet it is worth less than beside others.
    expect(worth(bare, [])).toBeLessThan(worth(bare, [round]));
  });

  it("shows the rarest full crown large, and another in the second place", () => {
    const trees = [round, round, pink, slim];
    expect(lead(trees, [])).not.toBe(0);
    expect(lead(trees, [lead(trees, [])])).not.toBe(lead(trees, []));
  });
});

it("says which known tree a shape is nearest to", () => {
  const known = [round, slim, flat].map((at, i) => ({ id: String(i), name: String(i), shape: at.shape }));
  expect(nearestShape(glance(beech, metrics(12.5, 4.2)), known).id).toBe("1");
  expect(nearestShape(glance(beech, metrics(8.2, 13.5, 3)), known).id).toBe("2");
});
