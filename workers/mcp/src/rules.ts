/* The tree check's plain rules, as scripts/tree-check has them in Python
 * (tries.py, gap.py, rules.py, answers.py). scripts/tree-check/cases.json is
 * run against both, so neither can move alone. No model is asked here. */

export interface Bounds { bounds: [number, number | null]; count: boolean }
export interface Row extends Bounds {
  /** Whether the drawing reads the row, so it may change the looks and not the shape. */
  drawn: boolean;
  /** What puts the row to sleep, or nothing. */
  dormant: string | null;
}
/** What the maker says of a row where the shape alone cannot tell. */
export interface Said { awake?: string; flat?: string; seen?: string }
/** A value tried and the digest of the shape it grew; none where the generator refused it. */
export type Tried = [value: number, shape: string | null];
export type Finding = [letter: string, severity: string, text: string];

const digits = (v: number, n: number) => String(Number(v.toPrecision(n)));

/** Halves go to the even neighbour, as Python rounds. */
const whole = (v: number) => {
  const up = Math.round(v);
  return up - v === 0.5 && up % 2 ? up - 1 : up;
};

/** Both ends and two values between, by ratio where the row spans decades,
 *  whole where it counts. A row without an upper bound has none. */
export function points({ bounds: [low, high], count }: Bounds): number[] {
  if (high === null || !Number.isFinite(high)) return [];
  const at = (k: number) => low > 0 && high / low > 100 ? low * (high / low) ** k : low + (high - low) * k;
  const values = [low, at(0.25), at(0.75), high];
  return count ? [...new Set(values.map(whole))].sort((a, b) => a - b) : values;
}

/** Whether the tries show a row that acts and does not reach, one that is
 *  broken (`defect`), or not enough of either (`missing`). */
export function proven(name: string, row: Row, said: Said, start: string, tried: readonly Tried[]):
  { defect: string | null; missing: string[] } {
  const lacks = (...missing: string[]) => ({ defect: null, missing: missing.map(m => `${name}: ${m}`) });
  const shapes = tried.flatMap(([, shape]) => shape === null ? [] : [shape]);
  if (!shapes.length) return lacks("no try that grew");
  const [low, high] = row.bounds;
  const known = tried.map(([value]) => value);
  const missing = [low, high ?? Infinity].filter(v => !known.includes(v)).map(v => `no try at ${digits(v, 6)}`);
  if (known.filter(v => low < v && v < (high ?? Infinity)).length < points(row).length - 2) missing.push("fewer than two tries between its ends");
  if (missing.length) return lacks(...missing);
  if (shapes.every(shape => shape === start)) {
    if (row.drawn) return said.seen ? lacks() : lacks("the shape stays; say in `seen` what changed in the pictures, or report it as a defect");
    if (row.dormant && !said.awake) return lacks(`changes nothing and may be asleep (${row.dormant}); wake it, or say in \`awake\` why it is not`);
    return { defect: `${name} changes nothing between its bounds, though a stage is said to read it`, missing: [] };
  }
  return new Set(shapes).size < shapes.length && !said.flat
    ? lacks("two of its values give the same tree; say in `flat` why that is right, or report it as a defect") : lacks();
}

export interface Proposal { row: string; meaning: string; unit: string; low: number; high: number }

/** What a proposed parameter lacks. One of `rows`, each with its bounds, may be asked to reach further. */
export function proposal(next: Partial<Proposal>, tree: string, rows: Readonly<Record<string, readonly [number, number | null]>>): string[] {
  const absent = (["row", "meaning", "unit"] as const).filter(k => typeof next[k] !== "string" || !next[k]);
  if (absent.length) return absent.map(k => `proposal: ${k} is missing`);
  const lacks: string[] = [];
  const { low, high } = next, today = Object.hasOwn(rows, next.row!) ? rows[next.row!] : null;
  if (today) {
    const [least, most] = [today[0], today[1] ?? Infinity];
    if (!(typeof low === "number" && typeof high === "number" && low <= least && most <= high && (low < least || most < high))) {
      lacks.push(`proposal: ${next.row} exists; give a range that holds its own and reaches further, or a new row`);
    }
  } else if (!/^\/[a-z]\w*(\/\w+)+$/.test(next.row!)) lacks.push(`proposal: ${next.row} is not a new row`);
  if (!today && !(typeof low === "number" && typeof high === "number" && low <= 0 && 0 < high)) {
    lacks.push("proposal: a continuous range from `low` to `high` that holds 0, where the tree is as today");
  }
  const species = tree.split("(")[0].trim().toLowerCase();
  if (species && next.meaning!.toLowerCase().includes(species)) lacks.push("proposal: it names the species");
  return lacks;
}

/** Lowest low, highest ordinary high, highest high of any source, and how many sites say so. */
export type Span = [low: number | null, high: number | null, top: number | null, sites: number];

/** A value outside what sources give: a fault where two sites agree or it is
 *  far outside, else a question. */
export function beyond(letter: string, what: string, value: number | null, unit: "m" | "cm",
  [low, high, top, sites]: Span, over: number, under: number, checkLow = true): Finding[] {
  if (!value) return [];
  const say = (v: number) => `${digits(v * (unit === "cm" ? 100 : 1), 3)} ${unit}`;
  const out: Finding[] = [];
  if (top && value > over * top) {
    out.push([letter, sites > 1 || value > 2 * over * top ? "major" : "unsure", `${what} ${say(value)}, no source above ${say(top)}`]);
  } else if (high && value > (1 + over) / 2 * high) {
    out.push([letter, "unsure", `${what} ${say(value)}, usually up to ${say(high)}`]);
  }
  if (low && checkLow && value < under * low) {
    out.push([letter, value < 0.7 * under * low ? "major" : "unsure", `${what} ${say(value)}, sources give ${say(low)} and more`]);
  }
  return out;
}

const ALIKE = ["height_m", "crown_width_m", "crown_base_m", "leaf_area_m2", "leaves"] as const;
/** What is measured on one specimen; null where it could not be. */
export type Specimen = Record<typeof ALIKE[number], number | null>
  & Partial<Record<"dbh_m" | "stems" | "leaf_length_m", number | null>>;

export const median = (values: number[]) => {
  const sorted = [...values].sort((a, b) => a - b), half = sorted.length >> 1;
  return sorted.length % 2 ? sorted[half] : (sorted[half - 1] + sorted[half]) / 2;
};

/** Whether the specimens are different trees of one kind. */
export function specimens(seeds: readonly Specimen[]): Finding[] {
  const out: Finding[] = [];
  if (seeds.some(s => s.height_m === null)) out.push(["V", "unsure", "the measuring tool refuses this tree"]);
  else if (new Set(seeds.map(s => JSON.stringify(ALIKE.map(k => s[k])))).size < seeds.length) out.push(["V", "fatal", "two seeds grow one and the same tree"]);
  for (const key of ["height_m", "crown_width_m"] as const) {
    const values = seeds.map(s => s[key] ?? 0), middle = median(values);
    if (middle && values.some(v => v < 0.55 * middle || v > 1.8 * middle)) {
      out.push(["V", "major", `one seed is far from the others: ${key} ${values.map(v => v.toFixed(1)).join(", ")}`]);
    }
  }
  return out;
}
