import { useCallback, useRef, useState } from "react";
import type { GrowerParams } from "@telperion/render/params";
import { details, free, provenance } from "../../../library/schema";
import { FIND } from "../../../library/claim";
import { isUnnamed } from "../explore/finds";
import type { Fields } from "../publish";
import { maker, type origin } from "../add-tree";
import { guardedOverrides, type Citations } from "./tools";

/** The specimen being fitted for publication: its names and its research.
 *  It lives beside the Fit timeline, shows in the AI Fit tab and fills the
 *  Add to library form. */
export interface Draft {
  common_name: string;
  scientific_name: string;
  tags: string[];
  author: string;
  summary: string;
  notes: string;
  sources: string[];
  citations: Citations;
  published?: { id: string; url: string };
  /** Whether a tree maker named it: what its tree grew from says nothing of its species. */
  made?: boolean;
}

export const EMPTY: Draft = {
  common_name: "", scientific_name: "", tags: [], author: "", summary: "",
  notes: "", sources: [], citations: {},
};
const NAMES = ["common_name", "scientific_name", "tags", "author", "summary"] as const;

/** Runs one of the library's own checks, naming the refusal for an agent. */
function checked<T>(code: string, check: () => T): T {
  try { return check(); } catch (error) { throw Error(code + " · " + (error as Error).message); }
}

function kind(value: unknown, test: (v: unknown) => boolean, field: string) {
  if (value !== undefined && !test(value)) throw Error("bad-argument · " + field);
}
const isText = (v: unknown) => typeof v === "string";
const isList = (v: unknown) => Array.isArray(v) && v.every(isText);
const isRecord = (v: unknown) => !!v && typeof v === "object" && !Array.isArray(v) && Object.values(v).every(isText);

export interface Research { notes?: unknown; sources?: unknown; citations?: unknown; replace?: unknown }

/** Appends research (or replaces it with `replace`), refused whole when any
 *  part fails the library's rules. */
export function addResearch(draft: Draft, args: Research): Draft {
  kind(args.notes, isText, "notes"); kind(args.sources, isList, "sources");
  kind(args.citations, isRecord, "citations"); kind(args.replace, v => typeof v === "boolean", "replace");
  const notes = args.notes as string | undefined, sources = args.sources as string[] | undefined;
  const citations = args.citations as Citations | undefined;
  if (notes === undefined && !sources && !citations) throw Error("empty-research · Send notes, sources or citations.");
  const next = args.replace ? { notes: notes ?? "", sources: sources ?? [], citations: citations ?? {} } : {
    notes: [draft.notes, notes?.trim()].filter(Boolean).join("\n\n"),
    sources: [...new Set([...draft.sources, ...(sources ?? []).map(s => s.trim())])],
    citations: { ...draft.citations, ...citations },
  };
  return { ...draft, ...checked("invalid-research", () => provenance(next)) };
}

/** Row citations held to the library's rules on their own. */
export function checkCitations(citations: unknown): Citations {
  kind(citations, isRecord, "citations");
  return checked("invalid-research", () => provenance({ notes: "", sources: [], citations: citations ?? {} })).citations;
}

export interface Removal { url?: unknown; citation_path?: unknown; clear_notes?: unknown }

export function removeResearch(draft: Draft, args: Removal): Draft {
  kind(args.url, isText, "url"); kind(args.citation_path, isText, "citation_path");
  kind(args.clear_notes, v => typeof v === "boolean", "clear_notes");
  const { url, citation_path: path, clear_notes: clear } = args as { url?: string; citation_path?: string; clear_notes?: boolean };
  if (url === undefined && path === undefined && !clear) throw Error("empty-removal · Name a url, a citation_path or clear_notes.");
  if (url !== undefined && !draft.sources.includes(url)) throw Error("not-attached · " + url);
  if (path !== undefined && !(path in draft.citations)) throw Error("not-attached · " + path);
  const citations = { ...draft.citations };
  if (path !== undefined) delete citations[path];
  return { ...draft, citations, sources: draft.sources.filter(s => s !== url), notes: clear ? "" : draft.notes };
}

/** Sets the names given and keeps the rest; each is held to the library's limits.
 *  A licence is none of them: every tree has the same, and another is refused. */
export function setMetadata(draft: Draft, args: Record<string, unknown>): Draft {
  for (const key of NAMES) kind(args[key], key === "tags" ? isList : isText, key);
  checked("invalid-metadata", () => free(args.licence));
  const given = Object.fromEntries(NAMES.filter(key => args[key] !== undefined).map(key => [key, args[key]]));
  if (!Object.keys(given).length && args.licence === undefined) throw Error("empty-metadata · Send at least one field.");
  return { ...draft, ...checked("invalid-metadata", () => details({ ...draft, ...given }, false)) };
}

/** The tags this very tree may carry: shaped by hand, or named already, it is no find any more. */
export const tagsFor = (tags: string[], params: GrowerParams) =>
  isUnnamed(params) ? tags : tags.filter(tag => tag.trim().toLowerCase() !== FIND);
export const draftFor = (draft: Draft, params: GrowerParams): Draft => ({ ...draft, tags: tagsFor(draft.tags, params) });

/** The draft as the library will receive it, the timeline's citations first.
 *  What it leaves empty, `from` fills with where the tree came from. */
export function fields(draft: Draft, rows: Citations, from?: ReturnType<typeof origin>): Fields {
  const { published: _, made, ...rest } = draft;
  return { ...rest, citations: { ...rows, ...draft.citations }, ...(from && {
    scientific_name: draft.scientific_name || (made ? "" : from.scientific_name), tags: draft.tags.length || made ? draft.tags : from.tags,
    notes: draft.notes || from.notes, sources: draft.sources.length ? draft.sources : from.sources }) };
}

/** What still stops this tree being published: empty required names and
 *  guarded rows nobody has cited. */
export function missing(params: GrowerParams, draft: Draft, rows: Citations) {
  const cited = fields(draft, rows).citations;
  return [
    ...(["common_name", "author"] as const).filter(key => !draft[key].trim()),
    ...guardedOverrides(params).filter(path => !cited[path]).map(path => "citation " + path),
  ];
}

export function useDraft() {
  const [draft, show] = useState<Draft>(() => ({ ...EMPTY, ...maker() }));
  const latest = useRef(draft);
  const set = useCallback((next: Draft) => { latest.current = next; show(next); }, []);
  return { draft, set, current: () => latest.current };
}

export type DraftState = ReturnType<typeof useDraft>;
