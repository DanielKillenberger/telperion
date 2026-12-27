/* An engine gap: a tree the parameters cannot reach. The Studio tab brings
 * the tries, this holds them to the tree check's rules and files one GitHub
 * issue a gap. Nothing is filed without the proof, nor before its text was shown. */

import { PARAMETERS } from "../../../src/browser/parameters.generated";
import { row } from "./catalogue";
import { BOX, fits, formLink, NO_SETTING, TOO_EARLY, WRONG, type Reason } from "./form";
import { github, repository, type Issue } from "./github";
import { address, plain, title } from "./plain";
import { alone, spend } from "./quota";
import { proposal, proven, type Proposal, type Said, type Tried } from "./rules";
import { sha256 } from "./session";
import type { Env } from "./types";

/** What the tab knows of the tree the gap was found on. */
export interface Subject {
  name: string; scientific: string; base: string | null; age: number; seed: number;
  /** The library address of this very tree, or nothing. */
  published: string | null;
  /** The library address of the tree it was opened from, or nothing. */
  from: string | null;
  /** Studio's path and query that open this very tree, or nothing. */
  page: string | null;
  changed: Record<string, unknown>;
  sources: string[];
  height_m: number | null;
  /** The digest of its shape. */
  shape: string | null;
}
export interface Proof {
  subject: Subject;
  /** `drawn` says that both ends were drawn beside the tree as it is. */
  tries: Record<string, { tried: Tried[]; moved: string; drawn: boolean }>;
  /** The fatal and major faults the judge found in this very tree, or nothing where it was not judged. */
  judged: string[] | null;
}
export interface Gap {
  title: string; fault: string; severity: "fatal" | "major"; missing: string; cause: string; organ: string; seeds: string; acceptance: string;
  rows: ({ path: string; why: string } & Said)[];
  proposal: Proposal;
  values?: boolean; same_as?: number;
  /** The code that came with the text, once the person agreed to it. */
  confirm?: string;
}

const WORDS = ["title", "fault", "missing", "cause", "organ", "seeds", "acceptance"] as const;
export const ROWS_MAX = 12;
const SITE = "https://telperion.killenberger.com";

/** Every parameter that exists, with its bounds. */
const TODAY: Record<string, [number, number | null]> = Object.fromEntries(PARAMETERS.map(p => [p.path, [p.low, Number.isFinite(p.high) ? p.high : null]]));

const words = (v: unknown): v is string => typeof v === "string" && !!v.trim();
const record = (v: unknown): v is Record<string, unknown> => !!v && typeof v === "object" && !Array.isArray(v);

/** Whether the gap is proven, and what is missing or found to be broken. */
export function answer(gap: Partial<Gap>, { subject, tries, judged }: Proof): { status: "engine_change" | "defect" | "not_known"; notes: string[] } {
  const missing: string[] = WORDS.filter(k => !words(gap[k])).map(k => `${k} is missing`), defects: string[] = [];
  const rows = Array.isArray(gap.rows) ? gap.rows.filter(record) : [];
  if (gap.severity !== "fatal" && gap.severity !== "major") missing.push("severity: only a fatal or major fault is worth an engine change");
  else if (judged && !judged.length) missing.push("fault: the judge found no fatal or major fault in this tree");
  if (!subject.shape) missing.push("the tree as it stands was not grown; call try_parameters again");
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
    if (known.drawn && words(said.seen) && !tries[path as string]?.drawn) missing.push(`${path}: \`seen\` needs its ends drawn; call try_parameters with draw`);
    missing.push(...found.missing);
  }
  if (defects.length) return { status: "defect", notes: [...defects, ...missing] };
  if (!rows.some(({ path }) => tries[path as string]?.drawn)) missing.push("no row was drawn at its ends; call try_parameters with draw, for the row that comes nearest");
  const proposed: Partial<Proposal> = record(gap.proposal) ? gap.proposal : {};
  missing.push(...proposal(proposed, subject.name, TODAY));
  if (words(proposed.row) && Object.hasOwn(TODAY, proposed.row) && !rows.some(({ path }) => path === proposed.row)) missing.push(`rows: ${proposed.row} is to reach further, so it has to be tried too`);
  return missing.length ? { status: "not_known", notes: missing } : { status: "engine_change", notes: [] };
}

/** Marks only this file can write: `plain` escapes `<` in every word given. */
const gapMark = (path: string) => `<!-- engine-gap ${path} -->`;
const treeMark = (subject: Subject) => `<!-- tree ${subject.shape} -->`;
const markOf = (issue: Issue) => issue.body?.match(/^<!-- engine-gap (\/[\w/]+) -->$/m)?.[1];

export interface OpenGap { number: number; title: string; parameter: string; url: string }
/** The gaps reported so far, one an issue. */
export const openGaps = async (env: Env): Promise<OpenGap[]> => (await github(env).open()).flatMap(i => {
  const parameter = markOf(i);
  return parameter ? [{ number: i.number, title: i.title, parameter, url: i.html_url }] : [];
});

/** The address that opens the tree the gap was found on, or nothing. */
const opened = ({ page }: Subject) => page && /^\/[\w\-./?=&%+~:,]*$/.test(page) ? SITE + page : "";

/** The tree and its tries, which a new issue and a comment both hold. */
function evidence(gap: Gap, { subject, tries, judged }: Proof): string {
  const values = gap.values !== false;
  const named = `${plain(subject.name)}${subject.scientific ? ` (${plain(subject.scientific)})` : ""}`;
  const lines = [
    `- **Tree:** ${named}, ${subject.age} years, seed ${subject.seed}${subject.height_m ? `, ${subject.height_m} m high` : ""}`,
    `- **In the library:** ${subject.published ? address(subject.published) : subject.from ? `it comes from ${address(subject.from)}; its age, seed or values may differ`
      : "no address is known for this tree"}`,
    `- **Fault (${gap.severity}):** ${plain(gap.fault)}`,
    `- **Judge:** ${judged ? judged.map(plain).join("; ") : "not asked about this tree; the fault is named by the maker's AI client"}`,
  ];
  const opens = values && opened(subject);
  if (opens) lines.push(`- **Open it:** ${opens}`);
  if (values) {
    const changed = Object.entries(subject.changed).slice(0, 60).map(([path, v]) => `\`${path.replace(/[^\w/]/g, "")}\` ${plain(String(v))}`);
    lines.push(`- **Values:** from ${plain(subject.base ?? "a tree of its own")}${changed.length ? ": " + changed.join(", ") : ", unchanged"}`);
  }
  const sources = subject.sources.map(address).filter(Boolean);
  if (sources.length) lines.push(`- **Sources:** ${sources.join(", ")}`);
  const table = gap.rows.map(({ path, why }) => {
    const { tried, moved, drawn } = tries[path];
    return `| \`${path}\` | ${tried.map(([v, shape]) => Number(v.toPrecision(4)) + (shape === null ? " (refused)" : "")).join(", ")} | ${plain(moved)}${drawn ? ", and drawn" : ""} | ${plain(why)} |`;
  });
  return [...lines, "", "| Parameter | Tried | Moved | Why it does not reach the tree |", "|---|---|---|---|", ...table].join("\n");
}

/** Why the parameters do not reach the tree, in the form's words. */
const reasonOf = (gap: Gap): Reason => Object.hasOwn(TODAY, gap.proposal.row) ? TOO_EARLY : NO_SETTING;

/** What is missing, and for a setting that stops too early how far it has to reach. */
function exactly({ missing, proposal: { row: path, unit, low, high } }: Gap): string {
  const today = TODAY[path];
  return plain(missing) + (today ? ` \`${path}\` goes from ${today[0]} to ${today[1]} (${plain(unit)}). The tree needs ${low} to ${high}.` : "");
}

/** The reason and what exactly, under the headings a report sent through the form has. */
const stops = (gap: Gap) => [`### ${BOX.reason}`, "", reasonOf(gap), "", `### ${BOX.wrong}`, "", exactly(gap), ""];

export function issue(gap: Gap, proof: Proof) {
  const { row: path, meaning, unit, low, high } = gap.proposal;
  return { title: title("Engine gap: " + gap.title, 120), body: [
    gapMark(path), treeMark(proof.subject), "",
    ...stops(gap), `### ${BOX.address}`, "", evidence(gap, proof), "",
    reasonOf(gap) === TOO_EARLY ? `**Parameter to widen:** \`${path}\`. ${plain(meaning)}`
      : `**Proposed parameter:** \`${path}\` (${plain(unit)}, ${low} to ${high}; at 0 every tree is as today). ${plain(meaning)}`, "",
    `- **Cause, not shape:** ${plain(gap.cause)}`,
    `- **An organ that exists:** ${plain(gap.organ)}`,
    `- **Different seeds:** ${plain(gap.seeds)}`,
    `- **Done when:** ${plain(gap.acceptance)}`, "",
    "Filed through Telperion's MCP server. The tries were grown and measured in the maker's Studio; the words are the maker's and their AI client's.",
  ].join("\n") };
}

const comment = (gap: Gap, proof: Proof) => ({ title: "", body: [treeMark(proof.subject), "", "Another tree with this gap.", "", ...stops(gap), `### ${BOX.address}`, "", evidence(gap, proof)].join("\n") });

/** Finds the gap's issue and shows what would be filed, or files it when `confirm` names exactly that. */
async function place(env: Env, gap: Gap, proof: Proof, draft: ReturnType<typeof issue>, who: string) {
  const api = github(env), mark = treeMark(proof.subject);
  const open = (await api.open()).filter(markOf);
  const has = open.find(i => markOf(i) === gap.proposal.row) ?? open.find(i => i.number === gap.same_as);
  if (!has && open.length && gap.same_as !== 0) {
    return { status: "engine_change", filed: false,
      open_gaps: open.map(i => ({ number: i.number, title: i.title, parameter: markOf(i) })),
      next: "Is one of these the same gap under another name? Call again with same_as: its number, or 0 when none is." };
  }
  if (has && (has.body?.includes(mark) || (await api.comments(has.number)).some(c => c.body?.includes(mark)))) {
    return { status: "already_there", filed: false, url: has.html_url };
  }
  const text = has ? comment(gap, proof) : draft;
  const goes_to = has ? `a comment on ${has.html_url}` : `a new public issue in ${repository(env)}`;
  const code = (await sha256(JSON.stringify([goes_to, text]))).slice(0, 12);
  if (gap.confirm !== code) {
    return { status: "ready", filed: false, goes_to, ...text, confirm: code,
      next: `${gap.confirm ? "This is not the text that was shown. " : ""}Show the user this text. When they agree, call again with the same input and confirm: "${code}".` };
  }
  if (!await spend(env, "gap", who)) return null;
  const { html_url } = has ? await api.comment(has.number, text.body) : await api.file(text.title, text.body);
  return { status: "filed", filed: true, url: html_url };
}

/** The way through the form: its link with what is known filled in, what the link could not hold
 *  by the name of its box, and what is left to the user. A `body` holds all of it already, under the same names. */
function byForm(env: Env, { values }: Gap, subject: Subject, reason: Reason, wrong: string, body = false) {
  const at = values === false ? "" : opened(subject), tree = title(subject.name, 100), paste: Record<string, string> = {};
  const link = (fields: object) => formLink(repository(env), "1-tree", { title: `Cannot be grown yet: ${tree}`, tree, ...fields });
  let filled = {};
  for (const [box, text] of [["address", at], ["wrong", wrong]] as const) {
    if (fits(link({ ...filled, [box]: text }))) filled = { ...filled, ...(text && { [box]: text }) };
    else paste[BOX[box]] = text;
  }
  const left = Object.keys(paste).map(box => `"${box}"`).join(" and ");
  return { form: link(filled), ...(left && !body && { paste }), next: [
    "Give the user the link in `form`. It opens our form on GitHub, filled in as far as a link can.",
    `There they choose "${reason}" under "${BOX.reason}", because GitHub fills no choice from a link.`,
    ...(left ? [`The link could not hold ${left}: they copy it from \`${body ? "body" : "paste"}\`, where it stands under that name, into that box.`] : []),
    ...(at ? [] : [`They fill in "${BOX.address}" themselves, because the form asks for it.`]),
  ].join(" ") };
}

/** Checks the proof, shows the text, and files it once confirmed: a new issue, or a comment on the one that has the gap. */
export async function fileGap(env: Env, gap: Gap, proof: Proof, who: string): Promise<object> {
  const said = answer(gap, proof);
  if (said.status === "defect") {
    const way = byForm(env, gap, proof.subject, WRONG, plain(said.notes[0]));
    return { status: "defect", filed: false, notes: said.notes, reason: WRONG, ...way,
      next: `A parameter that should act does nothing. That is a defect, not a gap: tell the user, who can report it. ${way.next}` };
  }
  if (said.status !== "engine_change") {
    return { status: said.status, filed: false, notes: said.notes,
      next: "Supply what is missing, growing and drawing the tries with try_parameters on the tree as it is now, and call again." };
  }
  const draft = issue(gap, proof), reason = reasonOf(gap), way = byForm(env, gap, proof.subject, reason, exactly(gap), true);
  const byHand = (why: string) => ({ status: "engine_change", filed: false, why, reason, ...draft, ...way,
    next: `${way.next} They paste all of \`body\` into the box "${BOX.details}".` });
  if (!env.GITHUB_TOKEN) return byHand("This server has no GitHub credential.");
  const work = async () => await place(env, gap, proof, draft, who) ?? byHand("Today's number of issues is used up.");
  try {
    // Two reports of one gap must not both find it missing.
    return await (gap.confirm ? alone(env, "gap", work) : work())
      ?? { status: "running", filed: false, next: "Another report is being filed. Call again with the same input." };
  } catch (error) {
    return byHand(`GitHub could not be reached: ${(error as Error).message}.`);
  }
}
