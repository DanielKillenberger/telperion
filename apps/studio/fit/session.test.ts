import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeAll, expect, it, vi } from "vitest";
import { loadModule } from "@telperion/render/module";
import { OPENING_PARAMS, type GrowerParams } from "@telperion/render/params";
import { transfer } from "../Explorer";
import { blend, space } from "../tree-space";
import { useFit, type FitSession } from "./session";
import { changes, uncited } from "./tools";

// The core blends, in the renderer's module.
beforeAll(loadModule);

const stage = { working:null, stats:null, error:null, busy:false, canvas:null };

function session(initial: GrowerParams) {
  let fit: FitSession | undefined;
  function Host() { fit = useFit(initial, stage, () => {}); return null; }
  renderToStaticMarkup(createElement(Host));
  return fit!;
}

afterEach(() => { vi.unstubAllGlobals(); });

it("takes a blend into Sculpt through Keep this tree, citing its wood rows to the blended presets, without a prompt", () => {
  const prompt = vi.fn(() => null);
  vi.stubGlobal("window", { prompt });
  const ids = ["oregon-white-oak", "norway-spruce"], weights = [.25, .75];
  const params = blend(space(ids), weights, OPENING_PARAMS.seed);
  const wood = Object.keys(changes({ ...params, family:params.preset }, params)).filter(p => p.startsWith("/traits/wood/"));
  expect(wood.length).toBeGreaterThan(0);
  const source = "Blended from Oregon white oak 25% & Norway spruce 75%";

  const fit = session(OPENING_PARAMS);
  transfer({ names: ["Oregon white oak", "Norway spruce"], weights, params }, fit.setParams);
  expect(prompt).not.toHaveBeenCalled();
  const { steps, head } = fit.live();
  expect(head).toBe(1);
  expect(steps[1].params).toEqual({ ...params, blend: source });
  for (const path of wood) expect(steps[1].rows[path]).toBe(source);
  expect(fit.error).toBe("");
});

it("still asks a person for the source of a wood row they changed by hand", () => {
  const prompt = vi.fn(() => "Niklas 1992");
  vi.stubGlobal("window", { prompt });
  const fit = session(OPENING_PARAMS);
  const wood = Object.keys(OPENING_PARAMS.family.traits.wood)[0] as keyof typeof OPENING_PARAMS.family.traits.wood;
  const value = OPENING_PARAMS.family.traits.wood[wood] as number;
  const next = { ...OPENING_PARAMS, family:{ ...OPENING_PARAMS.family,
    traits:{ ...OPENING_PARAMS.family.traits, wood:{ ...OPENING_PARAMS.family.traits.wood, [wood]:value * 1.1 } } } };
  expect(fit.setParams(next)).toBe(true);
  expect(prompt).toHaveBeenCalledWith("Source for /traits/wood/" + wood);
  expect(fit.live().steps[1].rows["/traits/wood/" + wood]).toBe("Niklas 1992");
  // A change the session refuses says so to whoever asked: a scene card
  // must not load its scene beside a specimen that stayed (studio-environment-and-pruning).
  prompt.mockReturnValue("");
  const other = session(OPENING_PARAMS);
  expect(other.setParams(next)).toBe(false);
  expect(other.live().head).toBe(0);
});

it("restores history specimens via restoreParams with genuine citations and leaves uncited URL wood edits uncited", () => {
  const prompt = vi.fn(() => null);
  vi.stubGlobal("window", { prompt });
  const ids = ["oregon-white-oak", "norway-spruce"], weights = [.25, .75];
  const blended = blend(space(ids), weights, OPENING_PARAMS.seed);
  const wood = Object.keys(changes({ ...blended, family: blended.preset }, blended))
    .filter(p => p.startsWith("/traits/wood/"));
  const source = "Blended from Oregon white oak 25% & Norway spruce 75%";

  const fit = session(OPENING_PARAMS);
  transfer({ names: ["Oregon white oak", "Norway spruce"], weights, params: blended }, fit.setParams);
  expect(fit.setParams(OPENING_PARAMS)).toBe(true);
  // Restoring a fresh clone of the blended specimen reuses step 1's genuine citations without prompting.
  expect(fit.restoreParams(structuredClone(blended))).toBe(true);
  expect(prompt).not.toHaveBeenCalled();
  expect(fit.live().head).toBe(1);
  for (const path of wood) expect(fit.live().steps[1].rows[path]).toBe(source);

  // Restoring an uncited URL wood override never prompts and never fabricates provenance.
  const woodKey = Object.keys(OPENING_PARAMS.family.traits.wood)[0] as keyof typeof OPENING_PARAMS.family.traits.wood;
  const val = OPENING_PARAMS.family.traits.wood[woodKey] as number;
  const uncitedUrlTree = {
    ...OPENING_PARAMS,
    family: {
      ...OPENING_PARAMS.family,
      traits: {
        ...OPENING_PARAMS.family.traits,
        wood: { ...OPENING_PARAMS.family.traits.wood, [woodKey]: val * 1.1 },
      },
    },
  };
  expect(fit.restoreParams(uncitedUrlTree)).toBe(true);
  expect(prompt).not.toHaveBeenCalled();
  const { steps, head } = fit.live();
  expect(uncited(steps[head])).toContain("/traits/wood/" + woodKey);

  // Restoring an official library tree with identical family/preset does not collapse onto a built-in step.
  const libraryEntry: GrowerParams = {
    ...structuredClone(OPENING_PARAMS),
    library: {
      id: "beech-1",
      name: "European beech",
      author: "Telperion",
      licence: "CC0",
      provenance: { notes: "Official seed", sources: [], citations: {} },
    },
  };
  const fitLib = session(libraryEntry);
  expect(fitLib.setParams(structuredClone(OPENING_PARAMS))).toBe(true);
  expect(fitLib.live().steps[fitLib.live().head].params.library).toBeUndefined();
  expect(fitLib.restoreParams(structuredClone(libraryEntry))).toBe(true);
  expect(fitLib.live().steps[fitLib.live().head].params.library).toEqual(libraryEntry.library);
});

it("shows the tree check's trees in turn and puts its own back, and stops when the person shows something else", async () => {
  vi.stubGlobal("requestAnimationFrame", (done: () => void) => setTimeout(done, 0));
  const canvas = { working: null as GrowerParams | null, stats: null, error: null, busy: false, canvas: null, other: false };
  let fit: FitSession | undefined;
  function Host() { fit = useFit(OPENING_PARAMS, canvas, () => {}); return null; }
  renderToStaticMarkup(createElement(Host));
  const { tools } = fit!;
  const draws = setInterval(() => { if (!canvas.other) canvas.working = tools.params(); }, 0);
  const trees = [1, 2].map(seed => ({ ...OPENING_PARAMS, seed })), seen: number[] = [], left: boolean[] = [];
  const restore = async (alone: boolean) => { left.push(alone); };
  await tools.aside!(trees, async () => { seen.push(tools.params().seed); }, restore);
  expect(seen).toEqual([1, 2]);
  expect(tools.params()).toBe(OPENING_PARAMS);
  // A blend takes the canvas while a specimen is up.
  await expect(tools.aside!(trees, async () => { canvas.other = true; }, restore)).rejects.toThrow("interrupted");
  canvas.other = false;
  expect(tools.params()).toBe(OPENING_PARAMS);
  // And while a picture of it is being taken.
  await expect(tools.aside!(trees, async () => { canvas.other = true; canvas.working = null; await tools.capture(); }, restore)).rejects.toThrow("interrupted");
  canvas.other = false;
  // A timeline step chosen meanwhile stays.
  await tools.apply({ ...OPENING_PARAMS, seed: 7 }, {});
  await expect(tools.aside!(trees, () => tools.revert(0), restore)).rejects.toThrow("interrupted");
  expect(tools.params()).toBe(OPENING_PARAMS);
  expect(fit!.live().head).toBe(0);
  expect(left).toEqual([true, false, false, false]);
  clearInterval(draws);
});

it("puts the tree before back when a step back is dropped while it grows", async () => {
  vi.stubGlobal("requestAnimationFrame", (done: () => void) => setTimeout(done, 0));
  const canvas = { working: null as GrowerParams | null, stats: null, error: null, busy: false, canvas: null };
  let fit: FitSession | undefined;
  function Host() { fit = useFit(OPENING_PARAMS, canvas, () => {}); return null; }
  renderToStaticMarkup(createElement(Host));
  const { tools } = fit!, next = { ...OPENING_PARAMS, seed: 7 }, hold = new AbortController();
  const edit = tools.apply(next, {});
  canvas.working = next;
  await edit;
  const back = tools.revert(0, hold.signal);
  expect(tools.params()).toBe(OPENING_PARAMS);
  hold.abort(Error("taken-over"));
  await expect(back).rejects.toThrow("taken-over");
  expect(tools.params()).toBe(next);
  expect(fit!.live().head).toBe(1);
});

it("distinguishes keeping an endpoint from returning to the same tree before mixing", () => {
  const fit = session(OPENING_PARAMS);
  const mix = { names: ["My tree", "Silver birch"], weights: [1, 0], params: OPENING_PARAMS };
  transfer(mix, fit.setParams);
  const kept = fit.live().steps[fit.live().head].params;
  expect(kept.blend).toContain("My tree 100%");
  expect(fit.restoreParams(structuredClone(OPENING_PARAMS))).toBe(true);
  expect(fit.live().head).toBe(0);
  expect(fit.restoreParams(structuredClone(kept))).toBe(true);
  expect(fit.live().head).toBe(1);
});
