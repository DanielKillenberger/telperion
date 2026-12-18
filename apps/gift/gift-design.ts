import { admit, shownRows } from "@telperion/render/rows";
import {
  admitDesign, AGE_RANGE, DEFAULT_SPECIES, designState, SPECIES, speciesId, type Design,
} from "../../library/gift-rows";
import { designFromWords, wordsReply } from "../../library/gift-words";
import { GiftError, type GiftState } from "./gift-api";

export type Answer = { design: Design; reply: string; clue: string };
const shown = new Map(shownRows().map(row => [row.path, row]));

export function designRequest(gift: GiftState, words: string) {
  return {
    type: "gift_design_request", requestId: crypto.randomUUID(), words,
    species: gift.species, seed: gift.seed, age: gift.age,
    rows: designState(gift.family).filter(row => shown.has(row.path)),
    ageRange: AGE_RANGE, speciesOptions: SPECIES.map(s => s.id),
  };
}

export function offline(gift: GiftState, words: string): Answer {
  const design = designFromWords(words, { family: gift.family, species: gift.species ?? DEFAULT_SPECIES });
  return { design, ...wordsReply(design.species!, design.rows!.length) };
}

function clip(text: unknown, limit: number) {
  return typeof text === "string" ? text.replace(/[\u0000-\u001f\u007f]/g, " ").trim().slice(0, limit) : "";
}

/** Ignore unrelated messages, including late replies to a previous turn.
 *  Only the intersection of the live catalogue and the gift windows can move. */
export function designUpdate(text: string, requestId: string): Answer | null {
  const json = text.match(/```(?:json)?\s*([\s\S]*?)```/i)?.[1] ?? text;
  let update: Record<string, unknown>;
  try { update = JSON.parse(json); } catch { return null; }
  if (update?.type !== "gift_design_update" || update.requestId !== requestId) return null;
  const rows = new Map<string, number | boolean>();
  if (Array.isArray(update.rows)) for (const row of update.rows) {
    const p = shown.get(row?.path);
    if (!p) continue;
    const value = admitDesign(p.path, row.value);
    if (typeof value === "boolean" || (value !== null && admit(p, value) === value)) rows.set(p.path, value);
  }
  const species = speciesId(update.species) ?? undefined;
  const age = typeof update.age === "number" && update.age >= AGE_RANGE[0] && update.age <= AGE_RANGE[1]
    ? Math.round(update.age) : undefined;
  const newSpecimen = update.newSpecimen === true;
  if (!species && !age && !rows.size && !newSpecimen)
    throw new GiftError("The designer sent no usable changes. Try other words.", 422);
  return {
    design: { species, age, newSpecimen, rows: Array.from(rows, ([path, value]) => ({ path, value })) },
    reply: clip(update.reply, 400) || "Here is your tree.", clue: clip(update.clue, 200),
  };
}
