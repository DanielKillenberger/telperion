/* The one place that decides whether a point can be grown and is a tree, from
 * its recipe and its measures (`species_metrics`), without a picture. The
 * explorer leaves out what does not stand, and an AI client is told the same
 * (`fit/check.ts`).
 *
 * Odd, thin, sparse or strangely coloured is never a reason here: those trees
 * belong in the space. Which trees a sheet leads with is `looks.ts`'s choice. */

export type Metrics = Record<string, unknown>;
export interface Verdict { stands: boolean; why: string }

/** Lower than this, in metres, and narrower than `NARROW` of its height, it is
 *  a stub; a low wide shrub is not. Every bound here lies between trees judged
 *  by eye, and was fixed before the trees that test it were measured. */
export const STUB_M = 2;
export const NARROW = 0.75;
/** A crown narrower than this share of the height is a bare pole. */
export const POLE = 0.07;

export function measure(metrics: Metrics, key: string, part = "value"): number | null {
  const value = (metrics[key] as Record<string, unknown> | undefined)?.[part];
  return typeof value === "number" ? value : null;
}

const no = (why: string): Verdict => ({ stands: false, why });

/** `grown` is the tree's measures, or the generator's own words where it
 *  refused: it refuses a row that is no number, or outside its bounds, itself. */
export function stands(grown: Metrics | string): Verdict {
  if (typeof grown === "string") return no("the generator refuses it: " + grown);
  const height = measure(grown, "height_m"), width = measure(grown, "crown_width_m");
  if (height === null || !(height > 0)) return no("it has no measurable size");
  if (width === null || !(width > 0)) return no("it grew no crown");
  if (width < POLE * height) return no("it is a bare pole without a crown");
  if (height < STUB_M && width < NARROW * height) return no(`it is a stub ${height.toFixed(1)} m tall`);
  return { stands: true, why: "" };
}
