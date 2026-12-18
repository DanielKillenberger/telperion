import { PRESETS, type Family, type TreePreset } from "telperion";
import type { SceneRow } from "@telperion/render";
import { presetToParams, toFamily } from "@telperion/render/family";

/* ------------------------------------------------------------------ *
 * TWO TREES, AS THE STUDIO STATES THEM
 *
 * Which two presets stand together, the dusk they stand in, and where
 * their light is in its cycle. Everything here is read off the shipped
 * preset rows: the renderer is handed two ordinary families and a
 * scene row, and never a name. The cycle's arithmetic is the
 * renderer's own (`light.rs`, `cycle`): a raised cosine of the
 * authored period, offset by each family's phase.
 * ------------------------------------------------------------------ */

/** The pair the view opens on: the silver tree on the left. */
export const FEATURED = ["telperion", "laurelin"] as const;

/** The dusk the pair is shown in, laid over whatever scene is up: the
 *  sky the redesigned trees were judged under
 *  (`crates/telperion-render/examples/two_trees.rs`), dark enough that
 *  the crowns are the light in the picture. */
export const TWILIGHT: SceneRow = {
  volumetricFog: 0,
  sunRed: 0.38, sunGreen: 0.45, sunBlue: 0.6, skyGlow: 0.05,
  skyZenithRed: 0.009, skyZenithGreen: 0.016, skyZenithBlue: 0.052,
  skyHorizonRed: 0.079, skyHorizonGreen: 0.105, skyHorizonBlue: 0.18,
};

/** How many seconds of light a second of wall clock plays. */
export const SPEEDS = [0.25, 0.5, 1, 2, 4] as const;

/** What a shipped tree's light is called at its fullest. The Studio's
 *  words for two presets; no renderer or generator code reads them. */
const LIGHT_NAMES: Record<string, string> = { telperion: "Silver", laurelin: "Gold" };

/** A named instant of the cycle a person can jump to. */
export interface Checkpoint {
  /** Seconds into the period. */
  seconds: number;
  /** The short word on the button. */
  label: string;
  /** The full name, which tells the two Minglings apart. */
  name: string;
}

/** A pair's light cycle: its period in seconds, and its named instants
 *  in time order when the two lights answer each other, else none. */
export interface Cycle {
  period: number;
  checkpoints: Checkpoint[];
}

export const presetOf = (id: string): TreePreset => {
  const preset = PRESETS.find(tree => tree.id === id);
  if (!preset) throw new Error(`Unknown tree preset: ${id}`);
  return preset;
};

/** The family a shipped preset is drawn as in a pair: as authored, at
 *  its own age and seed, through the same conversion the dials use. */
export const familyOf = (id: string): Family => toFamily(presetToParams(presetOf(id)));

/** The rows of a light that cycles, or null for a tree whose light is
 *  off or steady. */
function cycling(tree: Family) {
  const light = tree.supernatural.light;
  const lit = tree.supernatural.enabled && light.strength > 0 && light.red + light.green + light.blue > 0;
  return lit && light.period > 0 && light.depth > 0 ? light : null;
}

/** `seconds` as a place in a cycle of `period`, for times before zero too. */
export const wrap = (seconds: number, period: number): number => ((seconds % period) + period) % period;

/** When a light is fullest: its phase is how far into the turn it starts. */
const peak = (light: { period: number; phase: number }): number => wrap(-light.phase * light.period, light.period);

/** The cycle two trees share, or null when no light on either moves.
 *  The instants are named only when the pair is in counterphase - one
 *  period, depth and shape, half a turn apart - and both lights have a
 *  name: then each peaks in turn and their gains cross a quarter turn
 *  after each peak, which is a Mingling. */
export function cycleOf(first: TreePreset, second: TreePreset): Cycle | null {
  const [a, b] = [cycling(first), cycling(second)];
  const moving = a ?? b;
  if (moving === null) return null;
  const period = moving.period;
  const names = [LIGHT_NAMES[first.id], LIGHT_NAMES[second.id]];
  const counterphase = a !== null && b !== null && a.period === b.period && a.depth === b.depth
    && a.shape === b.shape && Math.abs(wrap(a.phase - b.phase, 1) - 0.5) < 1e-9;
  if (!counterphase || !names[0] || !names[1]) return { period, checkpoints: [] };
  const peaks = [a, b].map((light, i) => ({ seconds: peak(light), label: names[i], name: `${names[i]} Peak` }));
  const crossings = peaks.map(p => ({ seconds: wrap(p.seconds + period / 4, period), label: "Mingling", name: "" }))
    .sort((x, y) => x.seconds - y.seconds)
    .map((crossing, i) => ({ ...crossing, name: `${i === 0 ? "First" : "Second"} Mingling` }));
  return { period, checkpoints: [...peaks, ...crossings].sort((x, y) => x.seconds - y.seconds) };
}

/** Where the view opens: the first tree's peak, or the cycle's start. */
export function openingSeconds(first: TreePreset): number {
  const light = cycling(first);
  return light === null ? 0 : peak(light);
}

/** The named instant nearest `seconds`, each holding the quarter turn
 *  around it; null for a cycle with no names. */
export function phaseAt(cycle: Cycle, seconds: number): Checkpoint | null {
  const at = wrap(seconds, cycle.period);
  const apart = (c: Checkpoint) => {
    const gap = Math.abs(c.seconds - at);
    return Math.min(gap, cycle.period - gap);
  };
  return cycle.checkpoints.reduce<Checkpoint | null>(
    (near, c) => (near === null || apart(c) < apart(near) ? c : near), null);
}

/** What a scrubber at `seconds` says to someone who cannot see it. */
export function valueText(cycle: Cycle, seconds: number): string {
  const at = wrap(seconds, cycle.period);
  const phase = phaseAt(cycle, seconds);
  return `${phase ? `${phase.name}, ` : ""}${at.toFixed(1)} of ${cycle.period} seconds`;
}
