import { CORE_VERSION, PARAMETERS_REVISION } from "telperion/internal/parameters";
import { toFamily } from "@telperion/render/family";
import type { GrowerParams } from "@telperion/render/params";
import { submission } from "../../library/schema";
import { announce } from "./library-live";
import { libraryJob } from "./trees";

/** What a publication says about its tree besides the tree itself. */
export interface Fields {
  common_name: string;
  scientific_name: string;
  tags: string[];
  author: string;
  licence: string;
  summary: string;
  notes: string;
  sources: string[];
  citations: Record<string, string>;
}

/** The library's JSON for this tree, checked by the library's own rules;
 *  `strict: false` lets the required names be empty, for a preview. */
export function payload(params: GrowerParams, fields: Fields, metrics: Record<string, number>, strict = true) {
  const family = toFamily(params);
  const { notes, sources, citations, ...names } = fields;
  return submission({
    family, seed: params.seed, age: family.age, core_version: CORE_VERSION, params_revision: PARAMETERS_REVISION,
    ...names, metrics, provenance: { notes, sources, citations },
  }, strict);
}

let posting = false;
/** Whether a publication, from the dialog or an AI client, is being posted. */
export const publishing = () => posting;

/** Draws the portrait and posts the tree to the Public Tree Library, one tree at a time. */
export async function publish(params: GrowerParams, fields: Fields, token: string, signal: AbortSignal, drawing?: () => void) {
  if (posting) throw Error("Another publication is still being posted.");
  payload(params, fields, { buildMs: 0 });
  posting = true;
  try { return await post(params, fields, token, signal, drawing); } finally { posting = false; }
}

async function post(params: GrowerParams, fields: Fields, token: string, signal: AbortSignal, drawing?: () => void) {
  drawing?.();
  const { blob, buildMs } = await libraryJob(toFamily(params), true, signal);
  signal.throwIfAborted();
  const json = new Blob([JSON.stringify(payload(params, fields, { buildMs }))]);
  const response = await fetch("/api/trees", { method: "POST", body: new Blob([json, blob]), signal,
    headers: { "X-Tree-Bytes": String(json.size), "X-Turnstile-Token": token } });
  if (!response.headers.get("content-type")?.includes("application/json")) throw Error("Publishing is offline.");
  const result = await response.json();
  if (!response.ok) throw Error(result.error);
  announce();
  return { id: String(result.id ?? ""), url: new URL(result.url, location.origin).href };
}
