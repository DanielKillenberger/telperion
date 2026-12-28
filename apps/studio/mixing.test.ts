import { beforeAll, expect, it } from "vitest";
import { loadModule } from "@telperion/render/module";
import { presetToParams, toFamily } from "@telperion/render/family";
import { presetById } from "telperion";
import { fromKept } from "./explore/kept";
import { recipe } from "./trees";
import { fromWalk, heldIds, ingredient, keptIngredient, portion, suggestions } from "./mixing";
import { BUILTINS } from "./library-space";
import { decodeRoute, encodeRoute, type BlendRoute } from "./router";
import { blend, locate, spaceOf } from "./tree-space";

beforeAll(loadModule);
const maple = presetToParams(presetById("japanese-maple"));

it("links the actual first tree, including edits to a find, and recovers it at the end", async () => {
  const params = structuredClone(maple);
  params.seed = 37;
  params.family.age = 18;
  params.family.traits.form.apicalControl = .53;
  const first = ingredient(params, { key: "o01", params: maple });
  const url = new URL(encodeRoute({ mode:"blend", ids:[first.id, "silver-birch", ""], weights:[.7,.3],
    seed:params.seed, wind:0, colliders:false, panelHidden:false }), "http://localhost");
  const route = decodeRoute(url.pathname,url.search).route as BlendRoute;
  expect(route.ids[0]).toMatch(/^@r_/);
  const reopened = await fromWalk(route.ids[0]);
  expect(toFamily(blend(spaceOf([reopened.family, BUILTINS[0].family]), [1,0], route.seed))).toEqual(toFamily(params));
});

it("ranks by map distance from the edited crown and skips the trees already in hand", () => {
  const tree = structuredClone(maple.family);
  tree.traits.form.twigDroopHi = 4;
  const result = suggestions(tree, ["japanese-maple","silver-birch"]);
  const here = locate(tree);
  const distances = BUILTINS.filter(x => !["japanese-maple","silver-birch"].includes(x.id)).map(x => {
    const p = locate(x.family);
    return { id:x.id, d:(p.x-here.x)**2 + (p.y-here.y)**2 };
  }).sort((a,b) => a.d-b.d);
  expect(result.close).toEqual(distances.slice(0,3).map(x=>x.id));
  expect(result.far).toEqual(distances.slice(-3).reverse().map(x=>x.id));
});

it("keeps the ratio of the other two trees until one tree takes everything", () => {
  expect(portion([.2,.6,.2],1,.5)).toEqual([.25,.5,.25]);
  expect(portion([.2,.6,.2],1,1)).toEqual([0,1,0]);
  expect(portion([0,1,0],1,.5)).toEqual([.25,.5,.25]);
});

it("keeps age and seed in a shared link without suggesting the same species again", async () => {
  const first = ingredient({ ...maple, seed: 17, family: { ...maple.family, age: 35 } });
  expect(first.picture).toBeUndefined();
  expect(heldIds([first.id])).toEqual([first.id, "japanese-maple"]);
  const reopened = await fromWalk(first.id);
  expect(reopened.family.age).toBe(35);
  expect(reopened.name).toBe("Japanese maple");
  expect(heldIds(["@t_japanese-maple~abcd~n01"])).toEqual(["@t_japanese-maple~abcd~n01"]);
});

it("uses a picture only for the age and seed it shows", () => {
  const find = { key: "o01", params: maple, picture: "maple.webp" };
  expect(ingredient(maple, find).picture).toBe(find.picture);
  const changed = ingredient({ ...maple, seed: maple.seed + 1 }, find);
  expect(changed.picture).toBeUndefined();
  expect(changed.id).toMatch(/^@o01~/);
  expect(ingredient({ ...maple, family: { ...maple.family, age: 5 } }, find).picture).toBeUndefined();
});

it("shares the saved recipe even if the opening sheet number now means another tree", async () => {
  const item = { key: "o01", recipe: recipe(maple), seed: 17, age: 19, picture: "kept.webp", at: 0 };
  const opened = fromKept(item);
  const first = ingredient(opened.params, opened);
  expect(first.id).toMatch(/^@r_/);
  expect((await fromWalk(first.id)).family).toEqual(opened.params.family);
  const tree = keptIngredient(item);
  expect(tree.id).toMatch(/^@r_/);
  expect(tree.picture).toBe("kept.webp");
  expect((await fromWalk(tree.id)).family.age).toBe(19);
});

it("keeps an unedited Library card and records its changed rows by value", async () => {
  const library = { id:"3f2b9c1e-7a4d-4e8b-9c0f-5d6a7b8c9d0e", name:"Autumn maple", author:"Ada", licence:"CC0" };
  const params = { ...structuredClone(maple), library };
  params.family.traits.form.apicalControl = .62;
  params.preset = structuredClone(params.family);
  expect(ingredient(params)).toMatchObject({ id: library.id, name: library.name });
  params.family.traits.form.apicalControl = .52;
  const edited = ingredient(params);
  expect(edited.id).toMatch(/^@r_/);
  expect((await fromWalk(edited.id)).family.traits.form.apicalControl).toBe(.52);
});

it("keeps all three shares in range with a total of one through successive drags", () => {
  let shares = [.15, .85, 0];
  for (let i = 0; i <= 1000; i++) {
    shares = portion(shares, i % 3, i / 1000);
    expect(Math.min(...shares)).toBeGreaterThanOrEqual(0);
    expect(shares.reduce((a,b) => a+b)).toBeCloseTo(1, 14);
  }
});
