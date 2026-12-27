/* What each sheet says of itself. */

import type { Keep } from "./steps";
import type { View } from "./views";

const listed = (keep: readonly Keep[]) => keep.length < 2 ? keep.join() : `${keep.slice(0, -1).join(", ")} and ${keep.at(-1)}`;

export function words(view: View): [title: string, says: string] {
  if (view.kind === "beside") return ["Side by side", "One tree at six ages, then six more of its kind at the same age, each grown from another seed."];
  if (view.kind === "like") {
    const { keep } = view, stay = keep.length > 1 || keep[0]?.endsWith("s") ? "stay" : "stays";
    return ["More like this", keep.length ? `The ${listed(keep)} ${stay}. The rest changes a little.`
      : "Small steps away from it, in many directions. Open one to go on from there."];
  }
  return view.mood ? [view.mood.title, "Each one grown from its own point. Open one to go on from there."]
    : ["Trees waiting to be found", "Each one grew from its own point in an endless space of trees. Open one, then go on from it in any direction."];
}
