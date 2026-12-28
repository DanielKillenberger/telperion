/* ------------------------------------------------------------------ *
 * THE PANEL, BY WHAT A CONTROL DOES
 *
 * Every control is a catalogue row in the group the catalogue gives it
 * (`GROUPS`, most telling first). A control knows whether it differs from
 * the preset the dials started from and how to go back to it; a filter
 * finds one by its words.
 * ------------------------------------------------------------------ */

import type { Family } from "telperion";
import {
  GROUPS,
  type Group,
  type Parameter,
} from "telperion/internal/parameters";
import { readRow, shownRows, writeRow } from "./rows";

/** One control: a catalogue row. */
export type Control = { kind: "row"; id: string; group: Group; row: Parameter };

/** Rows another control owns: the seed box and the age dial. */
const OWNED: ReadonlySet<string> = new Set(["/skeleton/seed", "/age"]);

/** Every control the preset's tree offers, in its group, groups in the
 *  panel's order. */
export function controls(_preset: Family): { group: Group; title: string; controls: Control[] }[] {
  const all: Control[] = shownRows()
    .filter(p => !OWNED.has(p.path))
    .map(row => ({ kind: "row" as const, id: row.path, group: row.group, row }));
  return GROUPS.map(g => ({ group: g.id, title: g.title, controls: all.filter(c => c.group === g.id) }));
}

/** The words a filter searches: label, unit, meaning or path. */
function words(c: Control): string {
  return [c.row.label, c.row.unit, c.row.meaning, c.row.path].join(" ").toLowerCase();
}

/** Whether every word of `filter` is among the control's. */
export function matches(c: Control, filter: string, shown = ""): boolean {
  const text = words(c) + " " + shown.toLowerCase();
  return filter.toLowerCase().split(/\s+/).filter(w => w !== "").every(w => text.includes(w));
}

/** Whether the control differs from the preset. */
export function changed(c: Control, family: Family, preset: Family): boolean {
  return readRow(family, c.row.path) !== readRow(preset, c.row.path);
}

/** The family with the control back at the preset's value. */
export function reset(c: Control, family: Family, preset: Family): Family {
  return writeRow(family, c.row.path, readRow(preset, c.row.path));
}

/** The family with every one of `cs` back at the preset's value. */
export function resetAll(cs: readonly Control[], family: Family, preset: Family): Family {
  return cs.reduce((f, c) => reset(c, f, preset), family);
}
