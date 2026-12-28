import type { Family } from "telperion";
import type { Group } from "telperion/internal/parameters";
import type { SceneRow } from "@telperion/render";
import { changed, matches, resetAll, type Control } from "@telperion/render/panel";
import { admit, readRow, writeRow } from "@telperion/render/rows";

export type Rgb = readonly [number, number, number];
export type ColorMode = "reflectance" | "offset" | "hdr";
export type OffsetSign = "neutral" | "lighten" | "darken" | "tint";

export interface ColorTriple {
  kind: "color";
  /** Prefix path without the channel suffix (e.g. `/material/leafFront` or `/supernatural/light`). */
  id: string;
  group: Group;
  label: string;
  mode: "reflectance" | "offset";
  optional: boolean;
  red: Control;
  green: Control;
  blue: Control;
}

export type DialItem = Control | ColorTriple;

export interface SceneColorTriple {
  kind: "color";
  id: string;
  label: string;
  redKey: string;
  greenKey: string;
  blueKey: string;
  hdr: boolean;
  max: number;
}

export type SceneItem = { kind: "number"; key: string } | SceneColorTriple;

function clamp(v: number, low: number, high: number): number {
  return Math.min(high, Math.max(low, v));
}

function clamp01(v: number): number {
  return clamp(v, 0, 1);
}

function clampRgb(rgb: Rgb, low: number, high: number): Rgb {
  return [clamp(rgb[0], low, high), clamp(rgb[1], low, high), clamp(rgb[2], low, high)];
}

/** IEC 61966-2-1 linear RGB [0..1] to display sRGB [0..1]. */
export function linearToSrgb(linear: number): number {
  const c = clamp01(linear);
  if (c === 0 || c === 1) return c;
  return c <= 0.0031308 ? 12.92 * c : 1.055 * Math.pow(c, 1 / 2.4) - 0.055;
}

/** IEC 61966-2-1 display sRGB [0..1] to linear RGB [0..1]. */
export function srgbToLinear(srgb: number): number {
  const c = clamp01(srgb);
  if (c === 0 || c === 1) return c;
  return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
}

export function bytesToHex(r: number, g: number, b: number): string {
  const hex = (n: number) => clamp(Math.round(n), 0, 255).toString(16).padStart(2, "0");
  return `#${hex(r)}${hex(g)}${hex(b)}`;
}

/** Parse `#rrggbb`, `rrggbb`, `#rgb`, or `rgb` into 8-bit [0..255] sRGB bytes. */
export function parseHexBytes(raw: string): Rgb | null {
  const s = raw.trim().replace(/^#/, "");
  if (/^[0-9a-f]{6}$/i.test(s)) {
    return [parseInt(s.slice(0, 2), 16), parseInt(s.slice(2, 4), 16), parseInt(s.slice(4, 6), 16)];
  }
  if (/^[0-9a-f]{3}$/i.test(s)) {
    return [parseInt(s[0] + s[0], 16), parseInt(s[1] + s[1], 16), parseInt(s[2] + s[2], 16)];
  }
  return null;
}

export function linearRgbToHex(rgb: Rgb): string {
  return bytesToHex(linearToSrgb(rgb[0]) * 255, linearToSrgb(rgb[1]) * 255, linearToSrgb(rgb[2]) * 255);
}

export function hexToLinearRgb(hex: string): Rgb | null {
  const bytes = parseHexBytes(hex);
  if (!bytes) return null;
  return [srgbToLinear(bytes[0] / 255), srgbToLinear(bytes[1] / 255), srgbToLinear(bytes[2] / 255)];
}

/** Decompose an HDR linear RGB triple into an sRGB chromaticity swatch and peak intensity. */
export function decomposeHdr(rgb: Rgb): { hex: string; intensity: number; hdrActive: boolean } {
  const peak = Math.max(rgb[0], rgb[1], rgb[2], 0);
  if (peak > 1) {
    return {
      hex: linearRgbToHex([rgb[0] / peak, rgb[1] / peak, rgb[2] / peak]),
      intensity: peak,
      hdrActive: true,
    };
  }
  return {
    hex: linearRgbToHex([clamp01(rgb[0]), clamp01(rgb[1]), clamp01(rgb[2])]),
    intensity: peak,
    hdrActive: false,
  };
}

/** Apply a picked sRGB hex to an HDR triple: preserves intensity > 1 without clamping, 1:1 when <= 1. */
export function applyHdrHex(current: Rgb, hex: string, max = 10): Rgb | null {
  const linear = hexToLinearRgb(hex);
  if (!linear) return null;
  const m = Math.max(linear[0], linear[1], linear[2]);
  if (m === 0) return [0, 0, 0];
  const peak = Math.max(current[0], current[1], current[2], 0);
  if (peak > 1) {
    const scale = Math.min(peak, max) / m;
    return clampRgb([linear[0] * scale, linear[1] * scale, linear[2] * scale], 0, max);
  }
  return clampRgb(linear, 0, max);
}

/** Scale an HDR triple to a new peak intensity while keeping exact channel ratios. */
export function scaleHdrIntensity(current: Rgb, nextIntensity: number, fallbackChroma: Rgb = [1, 1, 1], max = 10): Rgb {
  const target = clamp(nextIntensity, 0, max);
  const peak = Math.max(current[0], current[1], current[2], 0);
  if (peak > 0) {
    const scale = target / peak;
    return clampRgb([current[0] * scale, current[1] * scale, current[2] * scale], 0, max);
  }
  const fm = Math.max(fallbackChroma[0], fallbackChroma[1], fallbackChroma[2], 0);
  const base: Rgb = fm > 0 ? [fallbackChroma[0] / fm, fallbackChroma[1] / fm, fallbackChroma[2] / fm] : [1, 1, 1];
  return clampRgb([base[0] * target, base[1] * target, base[2] * target], 0, max);
}

function unitToByte(c: number): number {
  return c >= 0 ? Math.round(128 + clamp(c, 0, 1) * 127) : Math.round(128 + clamp(c, -1, 0) * 128);
}

function byteToUnit(b: number): number {
  return b >= 128 ? (b - 128) / 127 : (b - 128) / 128;
}

export function offsetSign(rgb: Rgb): OffsetSign {
  const strength = Math.max(Math.abs(rgb[0]), Math.abs(rgb[1]), Math.abs(rgb[2]));
  if (strength === 0) return "neutral";
  if (rgb[0] >= 0 && rgb[1] >= 0 && rgb[2] >= 0) return "lighten";
  if (rgb[0] <= 0 && rgb[1] <= 0 && rgb[2] <= 0) return "darken";
  return "tint";
}

/** Decompose a signed [-1..1] offset triple into a neutral-gray-centered swatch (#808080 = 0) and 0..1 strength. */
export function decomposeOffset(rgb: Rgb): { hex: string; strength: number; sign: OffsetSign } {
  const strength = clamp01(Math.max(Math.abs(rgb[0]), Math.abs(rgb[1]), Math.abs(rgb[2])));
  const sign = offsetSign(rgb);
  if (strength === 0) return { hex: "#808080", strength: 0, sign };
  const hex = bytesToHex(
    unitToByte(rgb[0] / strength),
    unitToByte(rgb[1] / strength),
    unitToByte(rgb[2] / strength),
  );
  return { hex, strength, sign };
}

/** Apply a picked neutral-centered hex to a signed [-1..1] offset triple. */
export function applyOffsetHex(current: Rgb, hex: string, defaultStrength = 0.2): Rgb | null {
  const bytes = parseHexBytes(hex);
  if (!bytes) return null;
  const dir: Rgb = [byteToUnit(bytes[0]), byteToUnit(bytes[1]), byteToUnit(bytes[2])];
  const m = Math.max(Math.abs(dir[0]), Math.abs(dir[1]), Math.abs(dir[2]));
  if (m === 0) return [0, 0, 0];
  const curStrength = Math.max(Math.abs(current[0]), Math.abs(current[1]), Math.abs(current[2]));
  const strength = curStrength > 0 ? clamp01(curStrength) : clamp01(defaultStrength);
  return clampRgb([(dir[0] / m) * strength, (dir[1] / m) * strength, (dir[2] / m) * strength], -1, 1);
}

/** Scale a signed offset triple's magnitude to [0..1] while preserving exact signs and channel ratios. */
export function scaleOffsetStrength(current: Rgb, nextStrength: number, fallbackDir: Rgb = [1, 1, 1]): Rgb {
  const target = clamp01(nextStrength);
  const cur = Math.max(Math.abs(current[0]), Math.abs(current[1]), Math.abs(current[2]));
  if (cur > 0) {
    const scale = target / cur;
    return clampRgb([current[0] * scale, current[1] * scale, current[2] * scale], -1, 1);
  }
  const fm = Math.max(Math.abs(fallbackDir[0]), Math.abs(fallbackDir[1]), Math.abs(fallbackDir[2]));
  const base: Rgb = fm > 0 ? [fallbackDir[0] / fm, fallbackDir[1] / fm, fallbackDir[2] / fm] : [1, 1, 1];
  return clampRgb([base[0] * target, base[1] * target, base[2] * target], -1, 1);
}

/** Negate every channel of a signed offset without introducing -0. */
export function invertOffset(rgb: Rgb): Rgb {
  return [rgb[0] === 0 ? 0 : -rgb[0], rgb[1] === 0 ? 0 : -rgb[1], rgb[2] === 0 ? 0 : -rgb[2]];
}

type Channel = "red" | "green" | "blue";
type ChannelStyle = "camel" | "segment";

function splitChannelPath(path: string): { prefix: string; style: ChannelStyle; channel: Channel } | null {
  const camel = path.match(/^(.+[^/])(Red|Green|Blue)$/);
  if (camel) return { prefix: camel[1], style: "camel", channel: camel[2].toLowerCase() as Channel };
  const segment = path.match(/^(.+)\/(red|green|blue)$/);
  if (segment) return { prefix: segment[1], style: "segment", channel: segment[2] as Channel };
  return null;
}

function humanizeSegment(prefix: string): string {
  const last = prefix.split("/").filter(Boolean).pop() ?? prefix;
  return last.replace(/([a-z0-9])([A-Z])/g, "$1 $2").toLowerCase();
}

function tripleLabel(red: Control, prefix: string): string {
  const stripped = red.row.label.replace(/(?:^|\s+)red$/i, "").trim();
  return stripped || humanizeSegment(prefix);
}

function inferMode(r: Control, g: Control, b: Control): "reflectance" | "offset" | null {
  const rows = [r.row, g.row, b.row];
  if (rows.some(row => row.kind !== "real" || row.lowOpen)) return null;
  if (r.group !== g.group || r.group !== b.group) return null;
  if (r.row.unit !== g.row.unit || r.row.unit !== b.row.unit) return null;
  if (r.row.low !== g.row.low || r.row.low !== b.row.low) return null;
  if (r.row.high !== g.row.high || r.row.high !== b.row.high) return null;
  if (r.row.optional !== g.row.optional || r.row.optional !== b.row.optional) return null;
  if (r.row.zero !== g.row.zero || r.row.zero !== b.row.zero) return null;
  if (r.row.low === 0 && r.row.high === 1) return "reflectance";
  if (r.row.low === -1 && r.row.high === 1 && r.row.unit === "offset") return "offset";
  return null;
}

/** Group exact sibling RGB triples into unified `ColorTriple` entries while preserving order. */
export function groupColorControls(list: readonly Control[]): DialItem[] {
  const buckets = new Map<string, { prefix: string; channels: Partial<Record<Channel, Control>> }>();
  for (const c of list) {
    const parsed = splitChannelPath(c.row.path);
    if (!parsed) continue;
    const key = `${parsed.style}:${parsed.prefix}`;
    const entry = buckets.get(key) ?? { prefix: parsed.prefix, channels: {} };
    entry.channels[parsed.channel] = c;
    buckets.set(key, entry);
  }

  const triples = new Map<string, ColorTriple>();
  for (const [key, { prefix, channels }] of buckets) {
    if (!channels.red || !channels.green || !channels.blue) continue;
    const mode = inferMode(channels.red, channels.green, channels.blue);
    if (!mode) continue;
    triples.set(key, {
      kind: "color",
      id: prefix,
      group: channels.red.group,
      label: tripleLabel(channels.red, prefix),
      mode,
      optional: channels.red.row.optional,
      red: channels.red,
      green: channels.green,
      blue: channels.blue,
    });
  }

  const emitted = new Set<string>();
  const out: DialItem[] = [];
  for (const c of list) {
    const parsed = splitChannelPath(c.row.path);
    const key = parsed ? `${parsed.style}:${parsed.prefix}` : undefined;
    const triple = key ? triples.get(key) : undefined;
    if (!triple) {
      out.push(c);
      continue;
    }
    if (!emitted.has(key!)) {
      emitted.add(key!);
      out.push(triple);
    }
  }
  return out;
}

/** Search filter supporting both individual `Control` rows and unified `ColorTriple` pickers.
 * `shown` is what the Shape panel calls the item, where it has a name of its own there. */
export function matchesItem(item: DialItem, filter: string, shown = ""): boolean {
  if (item.kind === "row") return matches(item, filter, shown);
  const text = [
    item.label,
    shown,
    "color colour",
    item.id,
    item.red.row.label,
    item.green.row.label,
    item.blue.row.label,
    item.red.row.unit,
    item.red.row.meaning,
    item.green.row.meaning,
    item.blue.row.meaning,
    item.red.row.path,
    item.green.row.path,
    item.blue.row.path,
  ].join(" ").toLowerCase();
  return filter.toLowerCase().split(/\s+/).filter(w => w !== "").every(w => text.includes(w));
}

export function tripleControls(t: ColorTriple): [Control, Control, Control] {
  return [t.red, t.green, t.blue];
}

export function tripleChanged(t: ColorTriple, family: Family, preset: Family): boolean {
  return tripleControls(t).some(c => changed(c, family, preset));
}

export function itemChanged(item: DialItem, family: Family, preset: Family): boolean {
  return item.kind === "color" ? tripleChanged(item, family, preset) : changed(item, family, preset);
}

export function resetTriple(t: ColorTriple, family: Family, preset: Family): Family {
  return resetAll(tripleControls(t), family, preset);
}

/** Read the inherited natural color for an optional `/supernatural/...` override triple, if present. */
export function readInheritedTriple(t: ColorTriple, family: Family): Rgb | undefined {
  if (!t.optional || !t.id.startsWith("/supernatural/")) return undefined;
  const values = tripleControls(t).map(c => readRow(family, c.row.path.slice("/supernatural".length)));
  if (values.every((v): v is number => typeof v === "number")) return [values[0], values[1], values[2]];
  return undefined;
}

/** Read a triple's RGB values, falling back unset channels of a partial optional override to inherited/0. */
export function readTriple(t: ColorTriple, family: Family): {
  values: Rgb | undefined;
  raw: readonly [number | undefined, number | undefined, number | undefined];
} {
  const raw: [number | undefined, number | undefined, number | undefined] = [
    readNumber(family, t.red.row.path),
    readNumber(family, t.green.row.path),
    readNumber(family, t.blue.row.path),
  ];
  if (raw[0] === undefined && raw[1] === undefined && raw[2] === undefined) {
    return { values: undefined, raw };
  }
  const fallback = readInheritedTriple(t, family) ?? [0, 0, 0];
  return {
    values: [raw[0] ?? fallback[0], raw[1] ?? fallback[1], raw[2] ?? fallback[2]],
    raw,
  };
}

function readNumber(family: Family, path: string): number | undefined {
  const v = readRow(family, path);
  return typeof v === "number" ? v : undefined;
}

/** Write all three channels of a triple atomically, or clear all three for an optional override. */
export function writeTriple(t: ColorTriple, family: Family, next: Rgb | undefined): Family {
  if (next === undefined) {
    if (!t.optional) return family;
    let out = family;
    for (const c of tripleControls(t)) out = writeRow(out, c.row.path, undefined);
    return out;
  }
  const channels = tripleControls(t);
  const admitted = channels.map((c, i) => admit(c.row, next[i]));
  if (admitted.some(v => v === null)) return family;
  let out = family;
  for (let i = 0; i < 3; i++) out = writeRow(out, channels[i].row.path, admitted[i]!);
  return out;
}

/** Group exact `<prefix>Red/Green/Blue` triples in a `SceneRow` group while preserving order.
 *  Pass `hdrIds` to preserve HDR classification once discovered even if intensity drops below 1. */
export function groupSceneKeys(
  keys: readonly string[],
  scene: SceneRow,
  hdrIds?: ReadonlySet<string>,
): SceneItem[] {
  const buckets = new Map<string, Partial<Record<Channel, string>>>();
  for (const key of keys) {
    const m = key.match(/^(.+)(Red|Green|Blue)$/);
    if (!m) continue;
    const entry = buckets.get(m[1]) ?? {};
    entry[m[2].toLowerCase() as Channel] = key;
    buckets.set(m[1], entry);
  }

  const triples = new Map<string, SceneColorTriple>();
  for (const [prefix, entry] of buckets) {
    if (!entry.red || !entry.green || !entry.blue) continue;
    const r = scene[entry.red];
    const g = scene[entry.green];
    const b = scene[entry.blue];
    if (!Number.isFinite(r) || !Number.isFinite(g) || !Number.isFinite(b)) continue;
    const peak = Math.max(r, g, b);
    const hdr = /^(sun|sky|haze)/i.test(prefix) || peak > 1 || (hdrIds?.has(prefix) ?? false);
    triples.set(prefix, {
      kind: "color",
      id: prefix,
      label: prefix.replace(/([a-z0-9])([A-Z])/g, "$1 $2").toLowerCase(),
      redKey: entry.red,
      greenKey: entry.green,
      blueKey: entry.blue,
      hdr,
      max: hdr ? Math.max(10, Math.ceil(peak)) : 1,
    });
  }

  const emitted = new Set<string>();
  const out: SceneItem[] = [];
  for (const key of keys) {
    const m = key.match(/^(.+)(Red|Green|Blue)$/);
    const triple = m ? triples.get(m[1]) : undefined;
    if (!triple) {
      out.push({ kind: "number", key });
      continue;
    }
    if (!emitted.has(triple.id)) {
      emitted.add(triple.id);
      out.push(triple);
    }
  }
  return out;
}
