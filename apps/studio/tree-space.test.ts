import { beforeAll, describe, expect, it } from "vitest";
import { loadModule } from "@telperion/render/module";
import { PRESETS, presetById } from "telperion";
import { presetToParams, toFamily } from "@telperion/render/family";
import { readRow } from "@telperion/render/rows";
import { PARAMETERS } from "telperion/internal/parameters";
import { AXES, blend, choose, differences, labels, LABEL_CHARS, locate, nearest, point, short, space, spaceOf, triangle, turn } from "./tree-space";
import { synthetic } from "../../scripts/mcp-seed-library.mjs";
import { fromRecipe, recipe } from "./trees";

// The core blends, in the renderer's module.
beforeAll(loadModule);

const ids = ["oregon-white-oak", "norway-spruce", "silver-birch"];

describe("simplex", () => {
  it("projects outside points to the closest edge and recovers corners", () => {
    expect(triangle(-2, 0)).toEqual([1,0,0]);
    expect(triangle(2, 0)).toEqual([0,1,0]);
    expect(triangle(.5, 2)).toEqual([0,0,1]);
    expect(triangle(.2, -1)).toEqual([.8,.2,0]);
    expect(triangle(0, .5)).toEqual([.625,0,.375]);
    expect(triangle(1, .5)).toEqual([0,.625,.375]);
  });

  it("always sums to one and round trips the point", () => {
    for (let i = -5; i <= 15; i++) for (let j = -5; j <= 15; j++) {
      const weights = triangle(i / 10, j / 10);
      expect(Math.min(...weights)).toBeGreaterThanOrEqual(0);
      expect(weights.reduce((a,b) => a+b)).toBeCloseTo(1, 14);
      const {x,y} = point(weights);
      triangle(x,y).forEach((v,k) => expect(v).toBeCloseTo(weights[k], 14));
    }
  });
});

describe("tree space", () => {
  it.each(PRESETS)("recovers every row of $name at any vertex", tree => {
    for (const i of [0,1,2]) {
      const plane = space(ids.map((id,j) => i === j ? tree.id : id));
      const result = blend(plane, [0,1,2].map(j => Number(i === j)), 7);
      expect(result.family).toEqual(presetToParams(tree).family);
      expect(toFamily(result).skeleton.seed).toBe(7);
    }
    const own = presetToParams(tree).family;
    for (const { id } of PRESETS) {
      expect(blend(space([tree.id, id]), [1, 0], 7).family).toStrictEqual(own);
      expect(blend(space([id, tree.id]), [0, 1], 7).family).toStrictEqual(own);
    }
  });

  it("reads a height of zero as the tree's own, for two species and for three, in any order", () => {
    const ids = ["oregon-white-oak", "scots-pine", "silver-birch"];
    const [oak, pine, birch] = ids.map(id => presetById(id).traits.form);
    expect([pine.apicalRelaxHeightM, birch.apicalRelaxHeightM]).toEqual([0, 0]);
    const relax = (mix: [id: string, weight: number][]) =>
      blend(space(mix.map(([id]) => id)), mix.map(([, weight]) => weight), 1).family.traits.form.apicalRelaxHeightM;
    const own = (row: typeof oak) => row.apicalRelaxHeightM || Math.min(row.heightScale, 60);
    expect(relax([[ids[2], 1 - 1e-6], [ids[0], 1e-6]])).toBeCloseTo(own(birch), 3);
    const third = [[ids[0], .2], [ids[1], .3], [ids[2], .5]] as [string, number][];
    const mean = .2 * own(oak) + .3 * own(pine) + .5 * own(birch);
    for (const order of [[0,1,2],[0,2,1],[1,0,2],[1,2,0],[2,0,1],[2,1,0]])
      expect(relax(order.map(i => third[i]))).toBeCloseTo(mean, 9);
    expect(relax([[ids[1], .5], [ids[2], .5]])).toBe(0);
  });

  it("gives a species of any digits back to the last bit from any corner", () => {
    const mixed = blend(space(ids), [.27, .52, .21], 1).family;
    const oak = presetToParams(presetById(ids[0])).family;
    for (const [i, trees] of [[mixed, oak, oak], [oak, mixed, oak], [oak, oak, mixed]].entries())
      expect(JSON.stringify(blend(spaceOf(trees), [0,1,2].map(j => Number(i === j)), 1).family)).toBe(JSON.stringify(mixed));
  });

  it("removes identical and seed rows and ranks by normalized movement", () => {
    const oak = presetById(ids[0]);
    const other = structuredClone(oak);
    other.skeleton.seed++;
    other.material.leafFrontRed += .1;
    other.material.leafFrontBlue += .5;
    expect(differences([oak,oak,other]).map(t => t.row.path))
      .toEqual(["/material/leafFrontBlue","/material/leafFrontRed"]);
    expect(space([ids[1],ids[1]]).traits).toEqual([]);
  });

  it("mixes linear channels, and lets the supernatural in by degree", () => {
    const plane = space([ids[0], "telperion", "laurelin"]);
    const weights = [.2,.3,.5];
    const { family } = blend(plane, weights, 91);
    expect(family.supernatural.enabled).toBe(true);
    // From the first step the group is on and draws what the oak drew.
    const first = blend(plane, [1 - 1e-6, 1e-6, 0], 91).family;
    expect(first.supernatural.enabled).toBe(true);
    expect(first.supernatural.material.leafFrontRed).toBeCloseTo(presetById(ids[0]).material.leafFrontRed, 5);
    expect(blend(plane, [1,0,0], 91).family.supernatural.enabled).toBe(false);
    const red = plane.traits.find(t => t.row.path === "/material/leafFrontRed")!;
    expect(family.material.leafFrontRed).toBeCloseTo(
      weights.reduce((sum, w, i) => sum + w * Number(red.values[i]), 0), 12);
  });

  it.each(PRESETS)("keeps a blend from $name editable and shareable", tree => {
    const plane = space([tree.id,"telperion","date-palm"]);
    const edited = blend(plane, [.27,.52,.21], 1234);
    for (const {row} of plane.traits) {
      if (row.kind !== "count" && row.path !== "/age") continue;
      const v = readRow(edited.family, row.path);
      if (v !== undefined) expect(Number.isInteger(v)).toBe(true);
    }
    expect(fromRecipe(recipe(edited))).toEqual(edited);
  });
});

// The built-ins plus a seeded stress set, as the map holds them once a Library has filled.
function population(count: number) {
  const families = [...PRESETS.map(tree => presetToParams(tree).family),
    ...synthetic(Math.max(0, count - PRESETS.length)).map((tree: { family: typeof PRESETS[number] }) => tree.family)].slice(0, count);
  return { families, dots: families.map(locate) };
}

describe("the map's plane", () => {
  it("reads each axis from rows the catalogue has, by weights that sum to one", () => {
    for (const axis of AXES) {
      expect(axis.terms.reduce((sum, term) => sum + term.weight, 0)).toBeCloseTo(1, 12);
      for (const term of axis.terms) {
        const row = PARAMETERS.find(p => p.path === term.path)!;
        expect(row, term.path).toMatchObject({ kind: "real", optional: false });
        // The stated range lies inside what the row admits.
        expect(Math.min(term.low, term.high)).toBeGreaterThanOrEqual(row.low);
        expect(Math.max(term.low, term.high)).toBeLessThanOrEqual(row.high);
      }
    }
  });

  it("places a species by its own rows alone, inside the plane, and spreads the built-ins", () => {
    const spruce = presetToParams(presetById("norway-spruce")).family;
    const willow = presetToParams(presetById("weeping-willow")).family;
    const maple = presetToParams(presetById("japanese-maple")).family;
    const beech = presetToParams(presetById("european-beech")).family;
    expect(locate(spruce)).toEqual(locate(structuredClone(spruce)));
    // A single leader stands above a spreading crown; a weeping habit stands right of an upswept one.
    expect(locate(spruce).y).toBeGreaterThan(locate(beech).y + .4);
    expect(locate(willow).x).toBeGreaterThan(locate(maple).x + .3);
    const moved = structuredClone(maple);
    moved.traits.form.apicalControl = .99;
    moved.material.leafFrontRed = .9;
    expect(locate(moved).x).toBe(locate(maple).x);
    expect(locate(moved).y).toBeGreaterThan(locate(maple).y);
    // Out-of-range rows are held at the plane's edge.
    const extreme = structuredClone(willow);
    extreme.traits.form.twigDroopHi = 5;
    extreme.traits.form.twigDroopLo = 5;
    extreme.traits.form.lateralAngleTarget = -1.5;
    expect(locate(extreme).x).toBe(1);
    const { dots } = population(PRESETS.length);
    for (const axis of ["x", "y"] as const) {
      const values = dots.map(dot => dot[axis]);
      expect(Math.max(...values) - Math.min(...values)).toBeGreaterThan(.5);
    }
  });

  it.each([8, 50, 500])("keeps every one of %i species where it stood when more arrive", count => {
    const { dots } = population(count);
    const more = population(count + 40).dots;
    expect(more.slice(0, count)).toEqual(dots);
    for (const dot of dots) {
      expect(dot.x).toBeGreaterThanOrEqual(0); expect(dot.x).toBeLessThanOrEqual(1);
      expect(dot.y).toBeGreaterThanOrEqual(0); expect(dot.y).toBeLessThanOrEqual(1);
    }
  });
});

describe("blending anywhere on the map", () => {
  it.each([8, 50, 500])("gives weights that sum to one, strongest first, over %i species", count => {
    const { dots } = population(count);
    for (let i = 0; i <= 40; i++) for (let j = 0; j <= 40; j++) {
      const near = nearest(dots, i / 40, j / 40);
      expect(near).toHaveLength(3);
      expect(new Set(near.map(n => n.index)).size).toBe(3);
      expect(near.reduce((sum, n) => sum + n.weight, 0)).toBeCloseTo(1, 12);
      expect(Math.min(...near.map(n => n.weight))).toBeGreaterThanOrEqual(0);
      expect(near[0].weight).toBeGreaterThanOrEqual(near[1].weight);
      expect(near[1].weight).toBeGreaterThanOrEqual(near[2].weight);
    }
  });

  it.each([8, 50, 500])("recovers each of %i species by a press on its dot, also where two share a spot", count => {
    const { families, dots } = population(count);
    const named = dots.map((dot, i) => ({ ...dot, id: "s" + i }));
    for (const [i, dot] of named.entries()) {
      const { ids, weights } = choose(named, dot, dot.id);
      expect(ids[0]).toBe(dot.id);
      expect(new Set(ids).size).toBe(3);
      expect(weights).toEqual([1, 0, 0]);
      const grown = blend(spaceOf(ids.map(id => families[Number(id.slice(1))])), weights, 7);
      expect(grown.family).toEqual(families[i]);
    }
  });

  it("reads a shared spot as one place, so species standing together add no line of ties", () => {
    const dots = [{ x: .2, y: .2 }, { x: .5, y: .5 }, { x: .5, y: .5 }, { x: .9, y: .1 }, { x: .1, y: .9 }];
    // On the spot and a hair beside it the first species there has it: no jump, and three places in the blend.
    expect(nearest(dots, .5, .5)).toEqual([{ index: 1, weight: 1 }, { index: 0, weight: 0 }, { index: 3, weight: 0 }]);
    const beside = nearest(dots, .5 + 1e-7, .5);
    expect(beside[0].index).toBe(1);
    expect(beside[0].weight).toBeCloseTo(1, 6);
    expect(beside.map(n => n.index)).not.toContain(2);
    // A free point is the nearest three places; a press on a species there is that one alone.
    const named = dots.map((dot, i) => ({ ...dot, id: "s" + i }));
    expect(choose(named, { x: .5, y: .5 })).toEqual({ ids: ["s1", "s0", "s3"], weights: [1, 0, 0] });
    expect(choose(named, { x: .5, y: .5 }, "s2")).toEqual({ ids: ["s2", "s1", "s0"], weights: [1, 0, 0] });
    // A species that has left the Library is not chosen by its old name.
    expect(choose(named, { x: .5, y: .5 }, "gone")).toEqual(choose(named, { x: .5, y: .5 }));
  });

  it("stays continuous across the bisector of two shared spots", () => {
    // A and B stand together on the left, C and D together on the right, the rest farther off.
    const dots = [{ x: .4, y: .5 }, { x: .4, y: .5 }, { x: .6, y: .5 }, { x: .6, y: .5 }, { x: .5, y: .95 }, { x: .5, y: .02 }];
    const share = (x: number, y: number) => {
      const row = Array(dots.length).fill(0);
      for (const { index, weight } of nearest(dots, x, y)) row[index] = weight;
      return row;
    };
    for (const y of [.3, .45, .5, .55, .7]) {
      const left = share(.5 - 1e-6, y), on = share(.5, y), right = share(.5 + 1e-6, y);
      for (const i of dots.keys()) {
        expect(Math.abs(left[i] - on[i])).toBeLessThan(1e-4);
        expect(Math.abs(right[i] - on[i])).toBeLessThan(1e-4);
      }
      // The two places hold the same share on the line between them, each through its first species.
      expect(on[0]).toBeCloseTo(on[2], 9);
      expect(on[1]).toBe(0);
      expect(on[3]).toBe(0);
    }
  });

  it("lets every species on a shared spot be chosen by pressing it again", () => {
    const dots = [{ x: .2, y: .2, id: "oak" }, { x: .5, y: .5, id: "built-in" }, { x: .5, y: .5, id: "variant" },
      { x: .9, y: .1, id: "far" }, { x: .5, y: .5, id: "third" }];
    // Whichever of the three the pointer finds, the first press is the first and each next press the next.
    expect(turn(dots, 2).id).toBe("built-in");
    expect(turn(dots, 1, "built-in").id).toBe("variant");
    expect(turn(dots, 1, "variant").id).toBe("third");
    expect(turn(dots, 4, "third").id).toBe("built-in");
    // A dot alone is itself, pressed once or again.
    expect(turn(dots, 0).id).toBe("oak");
    expect(turn(dots, 0, "oak").id).toBe("oak");
    expect(choose(dots, dots[1], turn(dots, 1, "built-in").id)).toMatchObject({ weights: [1, 0, 0] });
    expect(choose(dots, dots[1], turn(dots, 1, "built-in").id).ids[0]).toBe("variant");
  });

  it("shares equally where the three nearest and the fourth are all equally far", () => {
    const square = [{ x: .4, y: .4 }, { x: .6, y: .4 }, { x: .4, y: .6 }, { x: .6, y: .6 }];
    const near = nearest(square, .5, .5);
    expect(near.map(n => n.index)).toEqual([0, 1, 2]);
    for (const n of near) expect(n.weight).toBeCloseTo(1 / 3, 12);
  });

  it("reads a pinned point again when a species lands on it", () => {
    const { dots } = population(50);
    const named = dots.map((dot, i) => ({ ...dot, id: "s" + i }));
    const pin = { x: .41, y: .57 };
    const before = choose(named, pin);
    expect(before.weights[0]).toBeLessThan(1);
    const after = choose([...named, { ...pin, id: "landed" }], pin);
    expect(after.ids[0]).toBe("landed");
    expect(after.weights).toEqual([1, 0, 0]);
    // A pin pressed on a species keeps that species when another lands on the same spot.
    const held = choose([...named, { x: named[4].x, y: named[4].y, id: "twin" }], named[4], "s4");
    expect(held.ids[0]).toBe("s4");
    expect(held.weights).toEqual([1, 0, 0]);
  });


  it.each([8, 50, 500])("changes every species' share continuously along a drag across %i species", count => {
    const { dots } = population(count);
    const shares = (x: number, y: number) => {
      const row = new Float64Array(dots.length);
      for (const { index, weight } of nearest(dots, x, y)) row[index] = weight;
      return row;
    };
    // Three drags, corner to corner and across. A species entering or leaving
    // the nearest three does so with next to no share, so no step jumps. Beside
    // a point equally far from four species the shares are steep, not broken:
    // there a step is halved, and a true jump stays as large however short it is.
    const steps = 40_000;
    let jump = 0, changes = 0;
    for (const [x0, y0, x1, y1] of [[.02, .03, .97, .96], [.05, .9, .93, .08], [0, .47, 1, .52]]) {
      const at = (t: number) => shares(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
      const walk = (t0: number, from: Float64Array, t1: number, to: Float64Array, halvings: number) => {
        const moved = to.reduce((most, share, i) => Math.max(most, Math.abs(share - from[i])), 0);
        if (moved < .05 || halvings === 0) {
          jump = Math.max(jump, moved);
          return;
        }
        const t = (t0 + t1) / 2, mid = at(t);
        walk(t0, from, t, mid, halvings - 1);
        walk(t, mid, t1, to, halvings - 1);
      };
      let before = at(0);
      for (let k = 1; k <= steps; k++) {
        const now = at(k / steps);
        for (let i = 0; i < now.length; i++) if ((now[i] > 0) !== (before[i] > 0)) changes++;
        walk((k - 1) / steps, before, k / steps, now, 10);
        before = now;
      }
    }
    expect(changes).toBeGreaterThan(0);
    expect(jump).toBeLessThan(.05);
  });

  it("grows an in-between tree that is none of its neighbours and still an editable recipe", () => {
    const { families, dots } = population(50);
    const near = nearest(dots, .41, .57);
    expect(near[0].weight).toBeLessThan(1);
    const grown = blend(spaceOf(near.map(n => families[n.index])), near.map(n => n.weight), 91);
    for (const n of near) expect(grown.family).not.toEqual(families[n.index]);
    const at = locate(grown.family);
    const xs = near.map(n => dots[n.index].x), ys = near.map(n => dots[n.index].y);
    expect(at.x).toBeGreaterThanOrEqual(Math.min(...xs) - 1e-9); expect(at.x).toBeLessThanOrEqual(Math.max(...xs) + 1e-9);
    expect(at.y).toBeGreaterThanOrEqual(Math.min(...ys) - 1e-9); expect(at.y).toBeLessThanOrEqual(Math.max(...ys) + 1e-9);
    // The recipe carries the specimen seed beside the rows; the family's own seed row is not a trait.
    expect(toFamily(fromRecipe(recipe(grown, "ordinary")))).toEqual(toFamily(grown));
    // A blend that starts from a Library species has no built-in baseline and no
    // opened preset to fall back on; Saved Looks must still be able to write it.
    expect(toFamily(fromRecipe(recipe(grown)))).toEqual(toFamily(grown));
  });
});

describe("map labels", () => {
  const W = 360, H = 286;
  const boxes = (count: number) => {
    const { dots } = population(count);
    const drawn = dots.map((dot, i) => ({ x: 24 + dot.x * 326, y: 10 + (1 - dot.y) * 244,
      name: short(i < PRESETS.length ? PRESETS[i].name : "Synthetic species number " + i) }));
    return { drawn, named: labels(drawn, W, H) };
  };

  it.each([8, 50, 500])("never overlap one another, leave the map or cover a dot among %i species", count => {
    const { drawn, named } = boxes(count);
    const rects = named.map(label => {
      const left = label.end ? label.x - label.width : label.x;
      return { index: label.index, left, right: left + label.width, top: label.y - 6, bottom: label.y + 6 };
    });
    for (const [i, a] of rects.entries()) {
      expect(a.left).toBeGreaterThanOrEqual(0); expect(a.right).toBeLessThanOrEqual(W);
      expect(a.top).toBeGreaterThanOrEqual(0); expect(a.bottom).toBeLessThanOrEqual(H);
      for (const b of rects.slice(i + 1))
        expect(a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom, `${a.index} over ${b.index}`).toBe(false);
      for (const [j, dot] of drawn.entries()) if (j !== a.index)
        expect(dot.x > a.left && dot.x < a.right && dot.y > a.top && dot.y < a.bottom, `${a.index} covers dot ${j}`).toBe(false);
    }
    expect(new Set(named.map(label => label.index)).size).toBe(named.length);
    expect(named.length).toBeGreaterThan(0);
  });

  it("names most of a sparse map and thins out as it fills, built-ins first", () => {
    const few = boxes(8), some = boxes(50), many = boxes(500);
    expect(few.named.length).toBeGreaterThanOrEqual(6);
    expect(some.named.length).toBeLessThan(50);
    expect(many.named.length).toBeLessThan(some.named.length + 40);
    expect(many.named.length / 500).toBeLessThan(.2);
    const first = (set: typeof few) => set.named.filter(label => label.index < PRESETS.length).length;
    expect(first(some)).toBeGreaterThanOrEqual(first(many));
    expect(short("A very long common name for a tree")).toHaveLength(LABEL_CHARS);
    expect(short("Oak")).toBe("Oak");
  });
});
