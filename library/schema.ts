import { PARAMETERS, PARAMETERS_REVISION, CORE_VERSION, type Family } from "../src/browser/parameters.generated";
import { unfit } from "./names";

export class Refusal extends Error {
  constructor(message: string, readonly status = 400) { super(message); }
}

const rows = new Map(PARAMETERS.map(p => [p.path, p]));
const groups = new Set<string>();
for (const { path } of PARAMETERS) {
  const keys = path.split("/");
  while (keys.pop()) groups.add(keys.join("/"));
}

function record(value: unknown, path: string): Record<string, unknown> {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Refusal("Expected object at " + path);
  return value as Record<string, unknown>;
}

const RETIRED_MESSAGES = new Map<string, string>([
  ["/surface/lobes", "/surface/lobes is retired: rigid periodic trunk lobes were replaced by continuous organic /surface/cambialFluting (0..=1)"],
  ["/surface/lobeDepth", "/surface/lobeDepth is retired: periodic trunk lobe depth was replaced by continuous organic /surface/cambialFluting (0..=1)"],
  ["/surface/twistRate", "/surface/twistRate is retired: use continuous helical /surface/spiralGrain (-1..=1)"],
  ["/material/plateElongation", "/material/plateElongation is now /material/plateStretch, which shapes every bark: keep its value where /material/exfoliation is above 0, and state 3.44 where it is 0"],
  ["/material/exfoliation", "/material/exfoliation is now /material/barkShedding, which sheds bark that does not curl too: state its value times /material/peelCurl, and 0 where that curl is below 0.08"],
]);

/** What to state instead of a row the catalogue no longer has. */
export function retiredRow(path: string): string | undefined {
  return RETIRED_MESSAGES.get(path);
}

export function validateFamily(input: unknown): asserts input is Family {
  const seen = new Set<string>();
  function visit(node: unknown, prefix: string) {
    for (const [key, value] of Object.entries(record(node, prefix || "family"))) {
      const path = prefix + "/" + key;
      if (key.includes("/") || !key) throw new Refusal("Invalid key at " + path);
      if (groups.has(path)) { visit(value, path); continue; }
      const p = rows.get(path);
      if (!p) throw new Refusal(RETIRED_MESSAGES.get(path) ?? ("Unknown or retired parameter " + path));
      const valid = p.kind === "switch" ? typeof value === "boolean" :
        typeof value === "number" && Number.isFinite(value) &&
        (p.kind !== "count" && path !== "/age" || Number.isSafeInteger(value)) &&
        ((p.zero && value === 0) || (p.lowOpen ? value > p.low : value >= p.low) && value <= p.high);
      if (!valid) throw new Refusal("Invalid value at " + path);
      seen.add(path);
    }
  }
  visit(input, "");
  for (const p of PARAMETERS) if (!p.optional && !seen.has(p.path)) throw new Refusal("Missing " + p.path);
}

function text(value: unknown, field: string, max = 100, required = false) {
  if (typeof value !== "string" || value.length > max || (required && !value.trim()) || value.includes("\0"))
    throw new Refusal("Invalid " + field);
  return value.trim();
}

/** A name everybody reads: plain words, no link and nothing hidden, at its ends either. */
function name(value: unknown, field: string, max: number, required: boolean) {
  const wrong = typeof value === "string" && unfit(value);
  if (wrong) throw new Refusal(`The ${field} holds ${wrong}`);
  return text(value, field, max, required);
}

function list(value: unknown, field: string, max: number) {
  if (!Array.isArray(value) || value.length > 12) throw new Refusal("Invalid " + field);
  return value.map(item => text(item, field, max, true));
}

/** A tree's research: notes, http(s) reference URLs and row citations. */
export function provenance(input: unknown) {
  const p = record(input, "provenance");
  const sources = list(p.sources, "sources", 1024);
  for (const url of sources) if (!URL.canParse(url) || !/^https?:\/\//i.test(url)) throw new Refusal("Invalid reference URL");
  const citations = Object.entries(record(p.citations, "citations"));
  for (const [path, citation] of citations) {
    if (!rows.has(path)) throw new Refusal(retiredRow(path) ?? "Unknown citation row " + path);
    text(citation, "citation", 512, true);
  }
  return { sources, notes: text(p.notes, "notes", 4096), citations: Object.fromEntries(citations) as Record<string, string> };
}

/** The one licence a tree is added under (owner, 27 Dec 2026). A tree that came
 *  before this keeps the licence its maker chose. */
export const LICENCE = "CC0 1.0";

/** Whoever names another licence is told so, and never given this one unasked. */
export function free(licence: unknown) {
  if (licence !== undefined && licence !== "" && !(typeof licence === "string" && /^cc0([ -]1\.0)?$/i.test(licence)))
    throw new Refusal(`Every tree added to the library is free for anyone to use (${LICENCE}), so it cannot have another licence`);
  return LICENCE;
}

/** The names a tree is published under. `strict` requires the common name and
 *  author; a draft leaves them empty until it is published. */
export function details(data: Record<string, unknown>, strict = true) {
  return {
    common_name: name(data.common_name, "common name", 80, strict),
    scientific_name: name(data.scientific_name, "scientific name", 120, false),
    tags: [...new Set(list(data.tags, "tags", 32).map(t => t.toLowerCase()))],
    author: name(data.author, "author", 64, strict),
    summary: text(data.summary, "summary", 512),
  };
}

export function submission(input: unknown, strict = true) {
  const data = record(input, "tree");
  const family = data.family;
  validateFamily(family);
  if (family.skeleton.seed !== data.seed || family.age !== data.age) throw new Refusal("Mismatched seed or age");
  if (data.params_revision !== PARAMETERS_REVISION || data.core_version !== CORE_VERSION)
    throw new Refusal("Generator changed. Refresh Studio before publishing.");
  const metrics = record(data.metrics, "metrics");
  if (!Object.values(metrics).every(Number.isFinite)) throw new Refusal("Invalid metrics");
  return {
    family, seed: data.seed, age: data.age, core_version: CORE_VERSION, params_revision: PARAMETERS_REVISION,
    ...details(data, strict), licence: free(data.licence), metrics, provenance: provenance(data.provenance),
  };
}
