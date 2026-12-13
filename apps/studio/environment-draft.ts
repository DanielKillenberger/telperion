import type { CutEvent, CutRegion } from "@telperion/render/environment";
import { branchCut, cutId, topping, toppingOf } from "./environment";
import { displaced, type Chosen } from "./environment-tools";

/* ------------------------------------------------------------------ *
 * A CUT BEING PLACED
 *
 * Shown and tried on the tree before it joins the scene. Every change to
 * it is one of the plain steps below; the session only holds the result.
 * ------------------------------------------------------------------ */

export interface Draft {
  plane: boolean;
  id: string;
  year: number;
  /** Where it cuts, on the wood the grower holds; null until chosen. */
  region: CutRegion | null;
  /** The same region where the canvas draws that wood, when it differs. */
  shown?: CutRegion;
  /** `trying` while a build makes it, `tried` once its outcome is known. */
  state: "editing" | "trying" | "tried";
  /** Whether a successful try joins the scene. */
  apply: boolean;
  /** Metres between the drawn wood and the grower's, at the chosen place. */
  offset: number;
}

/** A new cut at `year` on a tree `top` metres tall and `age` years old,
 *  or one of the scene's taken up again. A plane starts a third of the
 *  way up; a branch cut waits for its wood. */
export function begun(plane: boolean, year: number, age: number, top: number, cuts: readonly CutEvent[], existing?: CutEvent): Draft {
  const rest = { state: "editing", apply: false, offset: 0 } as const;
  if (existing) {
    return { plane: toppingOf(existing.region) !== null, id: existing.id, year: Math.min(existing.year, age), region: existing.region, ...rest };
  }
  const height = Math.max(0.1, Math.round(top * 30) / 100);
  return { plane, id: cutId(cuts), year, region: plane ? topping("", year, height).region : null, ...rest };
}

/** The cut moved to where a press chose: whatever was tried is untried. */
export function chosen(d: Draft, { hit, height }: Chosen): Draft {
  const tilt = (d.region && toppingOf(d.region)?.tilt) || 0;
  const region = height ? topping(d.id, d.year, height.structural, tilt).region : branchCut(d.id, d.year, hit).region;
  const shown: CutRegion = height ? topping(d.id, d.year, height.drawn, tilt).region
    : { ...branchCut(d.id, d.year, hit).region, center: hit.drawn } as CutRegion;
  return { ...d, region, shown, state: "editing", apply: false, offset: displaced(hit) };
}

/** The cut with its year, or its plane's height or tilt, restated. */
export function restated(d: Draft, patch: { year?: number; height?: number; tilt?: number }): Draft {
  const year = patch.year ?? d.year;
  const plane = d.plane && d.region ? toppingOf(d.region) : null;
  const region = plane ? topping(d.id, year, patch.height ?? plane.height, patch.tilt ?? plane.tilt).region : d.region;
  const moved = patch.height !== undefined || patch.tilt !== undefined;
  return { ...d, year, region, shown: moved ? undefined : d.shown, state: "editing", apply: false };
}

/** The cut after the tree under it changed: one that was tried is tried
 *  again, a year past the tree's age comes back to it, and wood chosen on
 *  another specimen is let go. A plane holds on any tree. */
export function regrown(d: Draft, age: number, another: boolean): Draft {
  const lost = another && !d.plane;
  if (d.state === "editing" && d.year <= age && !lost) return d;
  return { ...d, year: Math.min(d.year, age), state: "editing", apply: false,
    ...(lost ? { region: null, shown: undefined, offset: 0 } : null) };
}
