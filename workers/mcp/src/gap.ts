/* An engine gap: a tree the parameters cannot reach. The Studio tab brings
 * the tries, this holds them to the tree check's rules and files one GitHub
 * issue a gap. Nothing is filed without the proof, nor without `confirm`. */

import { PARAMETERS } from "../../../src/browser/parameters.generated";
import { row } from "./catalogue";
import { github, repository, type Issue } from "./github";
import { address, plain, title } from "./plain";
import { spend } from "./quota";
import { proposal, proven, type Proposal, type Said, type Tried } from "./rules";
import type { Env } from "./types";

/** What the tab knows of the tree the gap was found on. */
export interface Subject {
  name: string; scientific: string; base: string | null; age: number; seed: number;
  /** The library address of the published tree, or nothing. */
  published: string | null;
  /** Studio's path and query that open this very tree, or nothing. */
  page: string | null;
  changed: Record<string, unknown>;
  sources: string[];
  height_m: number | null;
  /** The digest of its shape. */
  shape: string | null;
}
export interface Proof { subject: Subject; tries: Record<string, { tried: Tried[]; moved: string }> }
export interface Gap {
  title: string; fault: string; missing: string; cause: string; organ: string; seeds: string; acceptance: string;
  rows: ({ path: string; why: string } & Said)[];
  proposal: Proposal;
  values?: boolean; same_as?: number; confirm?: boolean;
}

const WORDS = ["title", "fault", "missing", "cause", "organ", "seeds", "acceptance"] as const;
export const ROWS_MAX = 12;
const SITE = "https://telperion.killenberger.com";

const words = (v: unknown): v is string => typeof v === "string" && !!v.trim();
const record = (v: unknown): v is Record<string, unknown> => !!v && typeof v === "object" && !Array.isArray(v);

/** Whether the gap is proven, and what is missing or found to be broken. */
export function answer(gap: Partial<Gap>, { subject, tries }: Proof): { status: "engine_change" | "defect" | "not_known"; notes: string[] } {
  const missing: string[] = WORDS.filter(k => !words(gap[k])).map(k => `${k} is missing`), defects: string[] = [];
  const rows = Array.isArray(gap.rows) ? gap.rows.filter(record) : [];
  if (!rows.length) missing.push("rows: the parameters that could plausibly do it");
  if (rows.length > ROWS_MAX) missing.push(`rows: ${ROWS_MAX} at most, those that come nearest`);
  for (const said of rows.slice(0, ROWS_MAX)) {
    const { path, why } = said as { path?: unknown; why?: unknown };
    const known = words(path) ? row(path) : null;
    if (!known) { missing.push(`${String(path)}: no such row with bounds`); continue; }
    if (!words(why)) missing.push(`${path}: \`why\` it does not reach the tree is missing`);
    if (known.bounds[1] === null) { missing.push(`${path}: has no upper bound, so no try can stand at its end`); continue; }
    const found = proven(path as string, known, said as Said, subject.shape ?? "", tries[path as string]?.tried ?? []);
    if (found.defect) defects.push(found.defect);
    missing.push(...found.missing);
  }
  if (defects.length) return { status: "defect", notes: [...defects, ...missing] };
  missing.push(...proposal(record(gap.proposal) ? gap.proposal : {}, subject.name, PARAMETERS.map(p => p.path)));
  return missing.length ? { status: "not_known", notes: missing } : { status: "engine_change", notes: [] };
}

/** Marks only this file can write: `plain` escapes `<` in every word given. */
const gapMark = (path: string) => `<!-- engine-gap ${path} -->`;
const treeMark = (subject: Subject) => `<!-- tree ${subject.shape} -->`;
const markOf = (issue: Issue) => issue.body?.match(/^<!-- engine-gap (\/[\w/]+) -->$/m)?.[1];

/** The tree and its tries, which a new issue and a comment both hold. */
function evidence(gap: Gap, { subject, tries }: Proof): string {
  const { page } = subject;
  const values = gap.values !== false;
  const named = `${plain(subject.name)}${subject.scientific ? ` (${plain(subject.scientific)})` : ""}`;
  const lines = [
    `- **Tree:** ${named}, ${subject.age} years, seed ${subject.seed}${subject.height_m ? `, ${subject.height_m} m high` : ""}`,
    `- **In the library:** ${subject.published ? address(subject.published) : "no, this tree is not published"}`,
    `- **Fault:** ${plain(gap.fault)}`,
  ];
  if (values && page && /^\/[\w\-./?=&%+~:,]*$/.test(page)) lines.push(`- **Open it:** ${SITE}${page}`);
  if (values) {
    const changed = Object.entries(subject.changed).slice(0, 60).map(([path, v]) => `\`${path.replace(/[^\w/]/g, "")}\` ${plain(String(v))}`);
    lines.push(`- **Values:** from ${plain(subject.base ?? "a tree of its own")}${changed.length ? ": " + changed.join(", ") : ", unchanged"}`);
  }
  const sources = subject.sources.map(address).filter(Boolean);
  if (sources.length) lines.push(`- **Sources:** ${sources.join(", ")}`);
  const table = gap.rows.map(({ path, why }) => {
    const { tried, moved } = tries[path];
    return `| \`${path}\` | ${tried.map(([v, shape]) => Number(v.toPrecision(4)) + (shape === null ? " (refused)" : "")).join(", ")} | ${plain(moved)} | ${plain(why)} |`;
  });
  return [...lines, "", "| Parameter | Tried | Moved | Why it does not reach the tree |", "|---|---|---|---|", ...table].join("\n");
}

export function issue(gap: Gap, proof: Proof) {
  const { row: path, meaning, unit, low, high } = gap.proposal;
  return { title: title("Engine gap: " + gap.title, 120), body: [
    gapMark(path), treeMark(proof.subject), "",
    plain(gap.missing), "", evidence(gap, proof), "",
    `**Proposed parameter:** \`${path}\` (${plain(unit)}, ${low} to ${high}; at 0 every tree is as today). ${plain(meaning)}`, "",
    `- **Cause, not shape:** ${plain(gap.cause)}`,
    `- **An organ that exists:** ${plain(gap.organ)}`,
    `- **Different seeds:** ${plain(gap.seeds)}`,
    `- **Done when:** ${plain(gap.acceptance)}`, "",
    "Filed through Telperion's MCP server. The tries were grown and measured in the maker's Studio; the words are the maker's and their AI client's.",
  ].join("\n") };
}

const comment = (gap: Gap, proof: Proof) => ({ title: "", body: [treeMark(proof.subject), "", "Another tree with this gap.", "", evidence(gap, proof)].join("\n") });

/** Checks the proof and, with `confirm`, files it: a new issue, or a comment on the one that has the gap. */
export async function fileGap(env: Env, gap: Gap, proof: Proof, who: string): Promise<object> {
  const said = answer(gap, proof);
  if (said.status !== "engine_change") {
    return { status: said.status, filed: false, notes: said.notes, next: said.status === "defect"
      ? "A parameter that should act does nothing. That is a defect, not a gap: tell the user, who can report it as an ordinary bug."
      : "Grow the missing tries with try_parameters on the tree as it is now, supply what is missing, and call again." };
  }
  const draft = issue(gap, proof);
  const byHand = (why: string) => ({ status: "engine_change", filed: false, why, ...draft,
    next: `Give the user this text; they can file it at https://github.com/${repository(env)}/issues/new` });
  if (!env.GITHUB_TOKEN) return byHand("This server has no GitHub credential.");
  try {
    const api = github(env);
    const open = (await api.open()).filter(markOf);
    const has = open.find(i => markOf(i) === gap.proposal.row) ?? open.find(i => i.number === gap.same_as);
    if (!has && open.length && gap.same_as !== 0) {
      return { status: "engine_change", filed: false,
        open_gaps: open.map(i => ({ number: i.number, title: i.title, parameter: markOf(i) })),
        next: "Is one of these the same gap under another name? Call again with same_as: its number, or 0 when none is." };
    }
    if (has && (has.body?.includes(treeMark(proof.subject)) || (await api.comments(has.number)).some(c => c.body?.includes(treeMark(proof.subject))))) {
      return { status: "already_there", filed: false, url: has.html_url };
    }
    const text = has ? comment(gap, proof) : draft;
    if (gap.confirm !== true) {
      return { status: "ready", filed: false, goes_to: has ? `a comment on ${has.html_url}` : `a new public issue in ${repository(env)}`, ...text,
        next: "Show the user this text. When they agree, call again with confirm: true." };
    }
    if (!await spend(env, "gap", who)) return byHand("Today's number of issues is used up.");
    const { html_url } = has ? await api.comment(has.number, text.body) : await api.file(text.title, text.body);
    return { status: "filed", filed: true, url: html_url };
  } catch (error) {
    return byHand(`GitHub could not be reached: ${(error as Error).message}.`);
  }
}
