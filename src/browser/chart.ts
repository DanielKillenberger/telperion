/** The most metres of wood a chart reaches. */
const REACH = 1024;
const TOP = 65535;

/** A wood chunk's `barkChart`: the core's coords and girths, codes over
 * `along`, the metres of the tree's wood, with the turn and the metres the
 * tree's seed adds. Wood that would leave the chart starts its bark lower. */
export function barkChart(coords: Uint16Array, girths: Uint16Array, along: number, [turn, most]: readonly [number, number]): Uint16Array {
  const rise = Math.max(0, Math.min(most, REACH - along));
  const range = Math.min(TOP, Math.ceil((along + rise) / REACH * TOP)), metres = range / TOP * REACH;
  const start = Math.round(turn * TOP), thick = Math.sqrt(along / metres);
  const out = new Uint16Array(4 * girths.length);
  girths.forEach((girth, i) => {
    out[4 * i] = Math.round((coords[2 * i] * along + TOP * rise) / metres);
    out[4 * i + 1] = (coords[2 * i + 1] + start) % TOP;
    // Never under the wood's own radius: a limb is kept by the radius read here.
    out[4 * i + 2] = girth && Math.min(TOP, Math.ceil((girth + 0.5) * thick));
    out[4 * i + 3] = range;
  });
  return out;
}
