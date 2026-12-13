import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, expect, it, vi } from "vitest";
import { OPENING_PARAMS, type GrowerParams } from "@telperion/render/params";
import { transfer } from "../Explorer";
import { blend, space } from "../tree-space";
import { useFit, type FitSession } from "./session";
import { changes } from "./tools";

const stage = { working:null, stats:null, error:null, busy:false, canvas:null };

function session(initial: GrowerParams) {
  let fit: FitSession | undefined;
  function Host() { fit = useFit(initial, stage, () => {}); return null; }
  renderToStaticMarkup(createElement(Host));
  return fit!;
}

afterEach(() => { vi.unstubAllGlobals(); });

it("takes a blend into Sculpt through Edit in Sculpt's transfer, citing its wood rows to the blended presets, without a prompt", () => {
  const prompt = vi.fn(() => null);
  vi.stubGlobal("window", { prompt });
  const ids = ["oregon-white-oak", "norway-spruce"], weights = [.25, .75];
  const params = blend(space(ids), weights, OPENING_PARAMS.seed);
  const wood = Object.keys(changes({ ...params, family:params.preset }, params)).filter(p => p.startsWith("/traits/wood/"));
  expect(wood.length).toBeGreaterThan(0);
  const source = "Blended from Oregon white oak 25% & Norway spruce 75%";

  const fit = session(OPENING_PARAMS);
  transfer({ ids, weights, params }, fit.setParams);
  expect(prompt).not.toHaveBeenCalled();
  const { steps, head } = fit.live();
  expect(head).toBe(1);
  expect(steps[1].params).toBe(params);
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
