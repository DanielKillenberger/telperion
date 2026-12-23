import { CORE_VERSION, PARAMETERS_REVISION } from "telperion/internal/parameters";
import { toFamily } from "@telperion/render/family";
import type { GrowerParams } from "@telperion/render/params";
import { submission } from "../../library/schema";
import { announce } from "./library-live";
import { THUMBNAIL_MAX_BYTES, type ThumbnailCapture } from "./thumbnail";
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

/** The library's answer when it does not take a tree. `status` is 0 when no
 *  answer came; `retry` is the seconds it asks to wait. By then the human
 *  check's token is spent. */
export class Refused extends Error {
  constructor(message: string, readonly status: number, readonly retry = 0) { super(message); }
}

export interface PublishOptions {
  drawing?: () => void;
  /** Live WebGPU thumbnail capturer. When provided, capture errors propagate
   *  and never silently fall back to `portrait-raster.ts`; off-thread family
   *  and build validation still runs via `libraryJob(family, false)`. Omit
   *  only when no live WebGPU canvas exists. */
  capture?: (signal: AbortSignal, params: GrowerParams) => Promise<ThumbnailCapture>;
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

/** Captures the live WebGPU portrait (or falls back to the 2D worker only when
 *  no WebGPU capturer is available) and posts the tree to the Public Tree
 *  Library, one tree at a time. */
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
  const { drawing, capture, job = libraryJob, send = fetch } = options;
  drawing?.();
  const family = toFamily(params);
  let blob: Blob;
  let buildMs: number;
  if (capture) {
    const captured = await capture(signal, params);
    signal.throwIfAborted();
    if (!captured.blob || captured.blob.type !== "image/webp" || captured.blob.size === 0 || captured.blob.size > THUMBNAIL_MAX_BYTES) {
      throw Error(`Cannot encode a WebP thumbnail under ${Math.round(THUMBNAIL_MAX_BYTES / 1024)} KiB.`);
    }
    const checked = await job(family, false, signal);
    blob = captured.blob;
    buildMs = captured.buildMs ?? checked.buildMs ?? 0;
  } else {
    const result = await job(family, true, signal);
    blob = result.blob;
    buildMs = result.buildMs;
  }
  signal.throwIfAborted();
  const json = new Blob([JSON.stringify(payload(params, fields, { buildMs }))]);
  const response = await send("/api/trees", { method: "POST", body: new Blob([json, blob]), signal,
    headers: { "X-Tree-Bytes": String(json.size), "X-Turnstile-Token": token } }).catch(error => {
    if (signal.aborted) throw error;
    throw new Refused("Publishing is offline.", 0);
  });
  if (!response.headers.get("content-type")?.includes("application/json")) throw new Refused("Publishing is offline.", 0);
  const result = await response.json();
  if (!response.ok) throw new Refused(result.error, response.status, Number(response.headers.get("Retry-After")) || 0);
  announce();
  const origin = options.origin ?? (typeof location !== "undefined" ? location.origin : "https://telperion.test");
  return { id: String(result.id ?? ""), url: new URL(result.url, origin).href };
}
