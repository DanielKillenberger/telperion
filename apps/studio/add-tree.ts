import { PRESETS } from "telperion";
import { changed, controls } from "@telperion/render/panel";
import type { GrowerParams } from "@telperion/render/params";
import { FIND } from "../../library/claim";
import type { Draft } from "./fit/draft";
import { Refused, type Fields } from "./publish";
import { entryUrl, sourceTree } from "./trees";

/* What the Add to library form knows before anybody types, and what each
   refusal asks the person to do next. */

/** Who published last on this device. */
export type Maker = Pick<Draft, "author">;
const key = "telperion.maker.v1";

export function maker(store: () => Storage = () => localStorage): Maker {
  try {
    const { author } = JSON.parse(store().getItem(key) ?? "{}");
    return { author: typeof author === "string" ? author : "" };
  } catch { return { author: "" }; }
}

export function remember({ author }: Maker, store: () => Storage = () => localStorage) {
  try { store().setItem(key, JSON.stringify({ author })); } catch { /* A browser that keeps nothing asks again. */ }
}

/** What the tree on the canvas was made from, as the form's folded part starts with it.
 *  `blend` names the trees of a blend that is still in the Blend tab. */
export function origin(params: GrowerParams, blend: string[] | null): Pick<Draft, "scientific_name" | "tags" | "notes" | "sources"> {
  const mixed = blend ? `Blended from ${blend.join(", ")}` : params.blend;
  if (mixed) return { scientific_name: "", tags: ["blend"], notes: mixed + ".", sources: [] };
  const library = params.library ?? params.from;
  if (library) return { scientific_name: "", tags: [], notes: `Started from ${library.name} by ${library.author} (${library.licence}).`, sources: [entryUrl({ library })] };
  const id = sourceTree(params)?.id, base = PRESETS.find(tree => tree.id === id);
  if (!base) return { scientific_name: "", tags: [], notes: "", sources: [] };
  // A real species' note is its scientific name, two words; a legend's is not.
  return { scientific_name: /^[A-Z][a-z]+ (× )?[a-z]+$/.test(base.note) ? base.note : "", tags: [base.id], notes: `Started from ${base.name}.`, sources: [] };
}

/** What claiming a find says of it. One grown on from a library tree names that tree and its licence. */
export function claim(params: GrowerParams, common_name: string, author: string): Fields {
  const { notes, sources } = params.library ?? params.from ? origin(params, null) : { notes: "Found in the explorer.", sources: [] };
  return { common_name, author, tags: [FIND], scientific_name: "", summary: "", notes, sources, citations: {} };
}

/** What to say of a built-in or library tree nobody has changed yet: it is not offered again. */
export function unchanged(params: GrowerParams) {
  if (controls(params.preset).some(group => group.controls.some(c => changed(c, params.family, params.preset)))) return null;
  const { library } = params;
  if (library) return `“${library.name}” by ${library.author} is in the library already. Change its shape and it becomes a tree of its own.`;
  const name = sourceTree(params)?.name;
  return name ? `This is our ${name} as it comes. Change its shape and it becomes yours.` : null;
}

export type Place = "name" | "author" | "species" | "tags" | "notes" | "sources" | "human" | "send";
export interface Trouble { at: Place; say: string }

const PLACES: [RegExp, Place, string][] = [
  [/^The common name holds a link/, "name", "A tree's name cannot hold a link. Use plain words."],
  [/^The author holds a link/, "author", "This name cannot hold a link. Write a name or a nickname."],
  [/^The common name holds a hidden/, "name", "This name holds a character nobody can see. Clear it and type it again."],
  [/^The author holds a hidden/, "author", "This name holds a character nobody can see. Clear it and type it again."],
  [/^The scientific name holds a link/, "species", "The scientific name cannot hold a link."],
  [/^The scientific name holds a hidden/, "species", "The scientific name holds a character nobody can see. Clear it and type it again."],
  [/^Invalid common name/, "name", "Give your tree a name, up to 80 characters."],
  [/^Invalid author/, "author", "Write the name to show under your tree, up to 64 characters."],
  [/^Invalid scientific name/, "species", "Keep the scientific name under 120 characters."],
  [/^Invalid tags/, "tags", "Use up to 12 tags of up to 32 characters, with commas between them."],
  [/^Invalid notes/, "notes", "Keep the notes under 4,096 characters."],
  [/^Invalid (sources|reference URL)/, "sources", "Each source is a web address that starts with https://, up to 12 of them with spaces between."],
  [/^JSON exceeds/, "notes", "The notes and sources are too long to store together. Shorten them, then add the tree again."],
  [/60 KiB/, "send", "The picture of this tree is too detailed to store. Give the tree fewer leaves or a younger age, then add it again."],
  [/^Library storage limit/, "send", "The library is full for now. Keep your tree under Saved Looks on the Trees tab and try again another day."],
  [/^Somebody has claimed/, "send", "Somebody has claimed this very tree already, so it has a name. Take a step from it and claim that one."],
  [/^Somebody is claiming/, "send", "Somebody is claiming this very tree at this moment. Try again in a minute to see whether it is still free."],
  [/^Generator changed/, "send", "Studio has been updated since you opened it. Save your tree under Saved Looks on the Trees tab, reload the page, open it there and add it again."],
  [/refused/, "send", "This tree could not be grown. Close this and change it back a little, then add it."],
  [/^Another publication/, "send", "Another tree is just being added from this Studio. Wait a moment, then add this one again."],
];

/** A wait the library asks for, in words. */
export function wait(seconds: number) {
  const minutes = Math.max(1, Math.ceil(seconds / 60));
  if (minutes < 90) return minutes === 1 ? "in a minute" : `in ${minutes} minutes`;
  return `in ${Math.ceil(minutes / 60)} hours`;
}

/** Where a refusal belongs on the form, and what to do about it. */
export function trouble(error: unknown, online = navigator.onLine): Trouble {
  const message = error instanceof Error ? error.message : String(error);
  const status = error instanceof Refused ? error.status : null;
  if (status === 429) return { at: "send", say: `You have added as many trees as the library takes from one place for now. Try again ${wait((error as Refused).retry)}.` };
  if (status === 403) return { at: "human", say: "The human check did not go through. Do it once more, then add the tree again." };
  const known = PLACES.find(([test]) => test.test(message));
  if (known) return { at: known[1], say: known[2] };
  if (status === 0 || !online || /^Cannot open tree/.test(message))
    return { at: "send", say: "The connection was lost before the library answered. Check it, then add the tree again." };
  if (status !== null && status >= 500) return { at: "send", say: "The library is not answering. Wait a minute, then add the tree again." };
  return { at: "send", say: `Your tree was not added: ${message}. Try once more.` };
}
