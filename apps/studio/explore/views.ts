/* Which sheet stands behind the open tree, and how one leads back to the
 * other. Each is made once and kept, a few of them, so the way back is to the
 * same trees and not to others like them. */

import { randomSeed } from "@telperion/render/params";
import { mask } from "./address";
import type { Find } from "./finds";
import type { Mood } from "./moods";
import { createSheets, type Sheets, type Tools } from "./sheet";
import { anywhere, around, ofMood, sideBySide } from "./sources";
import type { Keep } from "./steps";

export type View = { sheets: Sheets; id: string } & (
  | { kind: "all"; mood: Mood | null }
  /** `back` is the view the tree itself was opened from, or nothing where that is the Studio. */
  | { kind: "like"; of: Find; keep: readonly Keep[]; back: View | null }
  | { kind: "beside"; of: Find; back: View | null });
/** A view around one tree. */
export type Around = Extract<View, { of: Find }>;

/** So many are remembered; the one left longest ago goes first. */
const REMEMBERED = 12;

export function createViews(tools: Tools) {
  const views = new Map<string, View>();
  function remember<V extends View>(id: string, make: () => V): V {
    const view = views.get(id) as V | undefined ?? make();
    views.delete(id);
    views.set(id, view);
    if (views.size > REMEMBERED) {
      const [oldest] = [...views.values()].filter(other => other !== view && other.kind !== "all");
      if (oldest) { oldest.sheets.dispose(); views.delete(oldest.id); }
    }
    return view;
  }
  return {
    all(mood: Mood | null): View {
      const id = mood?.id ?? "all";
      return remember(id, () => ({ id, kind: "all", mood, sheets: createSheets(mood ? ofMood(mood, randomSeed()) : anywhere(randomSeed()), tools) }));
    },
    like(of: Find, keep: readonly Keep[], back: View | null): View {
      const id = `like ${of.key} ${mask(keep)}`;
      return remember(id, () => ({ id, kind: "like", of, keep, back, sheets: createSheets(around(of, keep), tools) }));
    },
    beside(of: Find, back: View | null): View {
      const id = "beside " + of.key;
      return remember(id, () => ({ id, kind: "beside", of, back, sheets: createSheets(sideBySide(of), tools) }));
    },
    /** A remembered view of this tree, whichever way one came to it. */
    known: (kind: Around["kind"], key: string, keep: readonly Keep[]) => views.get(kind === "like" ? `like ${key} ${mask(keep)}` : "beside " + key),
  };
}
