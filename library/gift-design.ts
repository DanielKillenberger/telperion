/* ------------------------------------------------------------------ *
 * THE WORDED DESIGNER
 *
 * One model call turns a person's words and the current tree into a
 * design: a species, an age, a few design rows, a reply and a clue.
 * Whichever key the deployment holds picks the provider; the reply is
 * read as untrusted JSON and every field is checked again in
 * `gift-rows.ts`, so a wrong or hostile answer only drops rows, and an
 * answer with no JSON in it falls back to the keyword reading. With no
 * key, local development reads the words by keyword and production
 * refuses with 503.
 * ------------------------------------------------------------------ */

import type { Family } from "../src/browser/parameters.generated";
import { AGE_RANGE, DESIGN_ROWS, designState, SPECIES, type Design } from "./gift-rows";
import { designFromWords, wordsReply } from "./gift-words";
import { Refusal } from "./schema";

export interface DesignerEnv {
  LOCAL_DEV?: string;
  GEMINI_API_KEY?: string;
  ANTHROPIC_API_KEY?: string;
  OPENAI_API_KEY?: string;
  OPENROUTER_API_KEY?: string;
  /** Overrides the provider's default model. */
  GIFT_LLM_MODEL?: string;
}

type Provider = "gemini" | "anthropic" | "openai" | "openrouter";
const KEYS: [Provider, keyof DesignerEnv][] = [
  ["gemini", "GEMINI_API_KEY"], ["anthropic", "ANTHROPIC_API_KEY"],
  ["openai", "OPENAI_API_KEY"], ["openrouter", "OPENROUTER_API_KEY"],
];
const MODELS: Record<Provider, string> = {
  gemini: "gemini-flash-latest", anthropic: "claude-opus-5-5", openai: "gpt-5-mini", openrouter: "openrouter/auto",
};

/** The provider a deployment's keys choose, or null where it holds none. */
export function provider(env: DesignerEnv) {
  const found = KEYS.find(([, key]) => env[key]);
  return found ? { name: found[0], key: env[found[1]]!, model: env.GIFT_LLM_MODEL || MODELS[found[0]] } : null;
}

/** A design and its words, as the person reads them. */
export interface Answer extends Design { reply: string; clue: string; offline: boolean }

export interface Current { family: Family | null; species: string; seed: number }

/** Words to a design, by the deployment's model or, in local development
 *  without a key, by keyword. */
export async function design(words: string, current: Current, env: DesignerEnv): Promise<Answer> {
  const chosen = provider(env);
  if (!chosen) {
    if (env.LOCAL_DEV !== "true") throw new Refusal("Tree designer is not configured", 503);
    return offline(words, current);
  }
  const text = await ask(chosen, system(), user(words, current));
  // An answer with no object in it falls back to the keyword reading, so a
  // turn always grows a tree; a provider that fails outright is a 502.
  return parseAnswer(text) ?? offline(words, current);
}

/** The keyword designer's answer. */
export function offline(words: string, current: Current): Answer {
  const designed = designFromWords(words, current);
  const { reply, clue } = wordsReply(designed.species ?? current.species, designed.rows?.length ?? 0);
  return { ...designed, reply, clue, offline: true };
}

function system() {
  return [
    "You are a warm, playful botanist helping someone design their favourite tree as a Christmas gift.",
    "The tree grows botanically in Telperion from a species preset and a few parameters.",
    "Answer only with one JSON object: {\"species\": id, \"age\": integer years, \"rows\": [{\"path\": row path,",
    "\"value\": number}], \"newSpecimen\": boolean, \"reply\": string, \"clue\": string}.",
    `species: one of ${SPECIES.map(s => `${s.id} (${s.name}, ${s.note})`).join("; ")}.`,
    `age: ${AGE_RANGE[0]} to ${AGE_RANGE[1]}. rows: only the paths listed in the request, inside their window;`,
    "switch rows take 1 for on and 0 for off; list only rows you change. Colours are linear RGB in 0..1,",
    "so real foliage and bark colours are dark (leaf green near 0.05,0.15,0.03).",
    "newSpecimen: true only when they ask for another or a different-looking one of the same species.",
    "reply: one or two friendly sentences in the language they wrote in, saying what you changed.",
    "clue: a short poetic riddle (at most 160 characters, same language) that hints at this tree",
    "so they can find it in a forest valley; never include names or personal details.",
  ].join(" ");
}

function user(words: string, current: Current) {
  const state = current.family ? {
    species: current.species, age: current.family.age,
    rows: designState(current.family).map(({ path, value, window, meaning }) => ({ path, value, window, meaning })),
  } : {
    species: null,
    rows: DESIGN_ROWS.map(({ parameter: p, window }) => ({ path: p.path, window, meaning: p.meaning.split(/(?<=\.)\s/)[0] })),
  };
  return `Current tree: ${JSON.stringify(state)}\n\nTheir words: ${JSON.stringify(words)}`;
}

const SCHEMA = {
  type: "object", additionalProperties: false,
  required: ["species", "age", "rows", "newSpecimen", "reply", "clue"],
  properties: {
    species: { type: "string", enum: SPECIES.map(s => s.id) },
    age: { type: "integer" },
    rows: { type: "array", items: {
      type: "object", additionalProperties: false, required: ["path", "value"],
      properties: { path: { type: "string", enum: DESIGN_ROWS.map(r => r.parameter.path) }, value: { type: "number" } },
    } },
    newSpecimen: { type: "boolean" },
    reply: { type: "string" },
    clue: { type: "string" },
  },
};

async function ask(chosen: NonNullable<ReturnType<typeof provider>>, system: string, user: string) {
  const { name, key, model } = chosen;
  const signal = AbortSignal.timeout(30000);
  const post = (url: string, headers: Record<string, string>, body: unknown) =>
    fetch(url, { method: "POST", signal, headers: { "Content-Type": "application/json", ...headers }, body: JSON.stringify(body) });
  let response: Response;
  try {
    if (name === "anthropic") response = await post("https://api.anthropic.com/v1/messages",
      { "x-api-key": key, "anthropic-version": "2026-10-21" },
      { model, max_tokens: 4000, system, messages: [{ role: "user", content: user }],
        output_config: { effort: "low", format: { type: "json_schema", schema: SCHEMA } } });
    else if (name === "gemini") response = await post(
      `https://generativelanguage.googleapis.com/v1beta/models/${encodeURIComponent(model)}:generateContent`,
      { "x-goog-api-key": key },
      { systemInstruction: { parts: [{ text: system }] }, contents: [{ role: "user", parts: [{ text: user }] }],
        generationConfig: { responseMimeType: "application/json" } });
    else response = await post(name === "openai" ? "https://api.openai.com/v1/chat/completions"
      : "https://openrouter.ai/api/v1/chat/completions", { Authorization: "Bearer " + key },
      { model, response_format: { type: "json_object" },
        messages: [{ role: "system", content: system }, { role: "user", content: user }] });
  } catch { throw new Refusal("Tree designer unreachable. Try again.", 502); }
  if (!response.ok) throw new Refusal("Tree designer unavailable. Try again.", 502);
  return replyText(name, await response.json().catch(() => null));
}

type Json = Record<string, unknown> | null;

/** The text of a provider's answer, or "" where it holds none. */
export function replyText(name: Provider, body: Json): string {
  const any = body as Record<string, any> | null;
  if (name === "anthropic") {
    if (any?.stop_reason === "refusal" || !Array.isArray(any?.content)) return "";
    return any.content.filter((b: Json) => b?.type === "text").map((b: Record<string, string>) => b.text).join("");
  }
  if (name === "gemini") {
    const parts = any?.candidates?.[0]?.content?.parts;
    return Array.isArray(parts) ? parts.map((p: Json) => (typeof p?.text === "string" ? p.text : "")).join("") : "";
  }
  const content = any?.choices?.[0]?.message?.content;
  return typeof content === "string" ? content : "";
}

function clip(value: unknown, max: number) {
  if (typeof value !== "string") return "";
  // eslint-disable-next-line no-control-regex
  return value.replace(/[\u0000-\u001f\u007f]/g, " ").trim().slice(0, max);
}

/** A model's text read as an answer, or null where no object is in it.
 *  Fields keep their shape here; `applyDesign` checks every value. */
export function parseAnswer(text: string): Answer | null {
  const start = text.indexOf("{"), end = text.lastIndexOf("}");
  if (start < 0 || end <= start) return null;
  let raw: unknown;
  try { raw = JSON.parse(text.slice(start, end + 1)); } catch { return null; }
  if (!raw || typeof raw !== "object" || Array.isArray(raw)) return null;
  const o = raw as Record<string, unknown>;
  const rows = Array.isArray(o.rows) ? o.rows.slice(0, DESIGN_ROWS.length)
    .filter((r): r is { path: string; value: unknown } => !!r && typeof r === "object" && typeof r.path === "string") : [];
  return {
    species: typeof o.species === "string" ? o.species : undefined,
    age: typeof o.age === "number" ? o.age : undefined,
    rows: rows.map(({ path, value }) => ({ path, value })),
    newSpecimen: o.newSpecimen === true,
    reply: clip(o.reply, 400) || "Here is your tree.",
    clue: clip(o.clue, 200),
    offline: false,
  };
}
