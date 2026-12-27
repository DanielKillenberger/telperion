/* What narrows the sheet. A mood asks a tree's rows first, which costs
 * nothing, and then the tree that grew from them. The rows only save growing
 * what cannot fit; the grown tree decides. */

import type { Family } from "telperion";
import { petalArea, warmLeaves, type Glance } from "./looks";

export interface Mood {
  id: string;
  /** On its button, and over its sheet. */
  name: string;
  title: string;
  rows(family: Family): boolean;
  grown(at: Glance): boolean;
}

export const MOODS: readonly Mood[] = [
  { id: "blossom", name: "In blossom", title: "Trees in blossom",
    rows: ({ bloom }) => petalArea(bloom, 1) > 0, grown: at => at.blossom > 0.35 },
  { id: "umbrellas", name: "Umbrellas", title: "Wide, flat crowns",
    rows: () => true, grown: at => at.wide > 1.2 && at.base > 0.2 },
  { id: "red-and-gold", name: "Red and gold", title: "Red and gold",
    rows: warmLeaves, grown: at => at.blossom <= 0.35 },
  { id: "small", name: "Small trees", title: "Trees for a small garden",
    rows: () => true, grown: at => at.height < 8 },
];
export const moodOf = (id: string | null) => MOODS.find(mood => mood.id === id) ?? null;
