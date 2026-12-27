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

/** The same with the names as the library keeps them, without spaces around. */
export const asStored = (fields: Fields): Fields =>
  ({ ...fields, common_name: fields.common_name.trim(), scientific_name: fields.scientific_name.trim(), author: fields.author.trim() });

/** The library's answer when it does not take a tree. `status` is 0 when no
 *  answer came; `retry` is the seconds it asks to wait. By then the human
 *  check's token is spent. */
export class Refused extends Error {
  constructor(message: string, readonly status: number, readonly retry = 0) { super(message); }
}

/** The library's picture of a tree, drawn the one way every card is, and how long the tree took to build. */
export interface Picture { blob: Blob; buildMs: number }

export interface PublishOptions {
  drawing?: () => void;
  /** The picture the form already shows of this same tree; drawn here without one. */
  picture?: Picture | null;
  /** Override for `libraryJob` (tests). */
  job?: typeof libraryJob;
  /** Override for `fetch` (tests). */
  send?: typeof fetch;
  /** Origin for resolving the returned URL (defaults to `location.origin`). */
  origin?: string;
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

/** Grows and draws the tree off the page, unless its picture is handed over,
 *  and posts it to the Public Tree Library, one tree at a time. */
export async function publish(
  params: GrowerParams,
  fields: Fields,
  token: string,
  signal: AbortSignal,
  drawingOrOptions?: (() => void) | PublishOptions,
) {
  if (posting) throw Error("Another publication is still being posted.");
  payload(params, fields, { buildMs: 0 });
  const options: PublishOptions = typeof drawingOrOptions === "function"
    ? { drawing: drawingOrOptions }
    : (drawingOrOptions ?? {});
  posting = true;
  try { return await post(params, fields, token, signal, options); } finally { posting = false; }
}

async function post(params: GrowerParams, fields: Fields, token: string, signal: AbortSignal, options: PublishOptions) {
  const { drawing, job = libraryJob, send = fetch } = options;
  drawing?.();
  const family = toFamily(params);
  const { blob, buildMs } = options.picture ?? await job(family, true, signal);
  signal.throwIfAborted();
  const json = new Blob([JSON.stringify(payload(params, fields, { buildMs }))]);
  const response = await send("/api/trees", { method: "POST", body: new Blob([json, blob]), signal,
    headers: { "X-Tree-Bytes": String(json.size), "X-Turnstile-Token": token } }).catch(error => {
    if (signal.aborted) throw error;
    throw new Refused("Publishing is offline.", 0);
  });
  if (!response.headers.get("content-type")?.includes("application/json")) throw new Refused("Publishing is offline.", 0);
  const result = await response.json().catch(error => {
    if (signal.aborted) throw error;
    throw new Refused("Publishing is offline.", 0);
  });
  if (!response.ok) throw new Refused(result.error, response.status, Number(response.headers.get("Retry-After")) || 0);
  announce();
  const origin = options.origin ?? (typeof location !== "undefined" ? location.origin : "https://telperion.test");
  return { id: String(result.id ?? ""), url: new URL(result.url, origin).href };
}
