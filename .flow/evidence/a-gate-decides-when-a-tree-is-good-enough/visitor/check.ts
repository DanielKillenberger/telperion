/* The check as a tool, a prototype for the benchmark: measures the live tree at three seeds, sets it
 * against what the maker wrote down beforehand, says which views nobody has looked at, asks the
 * rubric's questions, and turns the answers into an outcome by a plain rule. It never judges a picture. */
import rubric from "./rubric.json";

export interface Measured { seed: number; height_m: number; spread_m: number; trunk_m: number; crown_base_m: number; leaf_length_m: number; leaves: number; flowers: number }
const KEYS = ["height_m", "spread_m", "leaf_length_m"] as const;

export const CHECK_INSTRUCTIONS = `
8. Before you call a tree finished, and before publishing, call check_tree. Call it first with the intent, as early as you know it: the species and its published sizes, or the user's brief for an imaginary tree. It measures the tree, says what to look at and asks what to answer.`;

export const RULES_INSTRUCTIONS = `
8. Before you call a tree finished, and before publishing, check it yourself by these rules. First write down what it is meant to be: for a real species its published height at the age, spread, leaf length, leaf form, flowering month and bark, each from a source; for an imaginary tree the user's brief, point by point.
${rubric.good_enough.species} For an imaginary tree: ${rubric.good_enough.imaginary} ${rubric.good_enough.rule}
Look at these views of the final tree: ${rubric.views.join(", ")}, and at the front view at two other seeds; then set the seed back.
Answer each question with ok, minor, major, fatal or unsure and say what you see:
${rubric.questions.map(q => `${q.id}: ${q.ask}`).join("\n")}
Any fatal or major answer: change the tree and check again. If no parameter can put it right, follow point 7. An unsure answer: tell the user what to look at. Only when all are ok or minor is the tree finished. Tell the user it was your own check, not an independent one.`;

export const CHECK_TOOL = {
  name: "check_tree", title: "Check whether the tree is good enough",
  description: "Measures the live tree at three seeds, compares it with the intent, lists views not yet looked at and the questions still open; with answers it returns the outcome: finished, fix, ask the user, or engine gap. It judges no picture: you look and answer.",
  inputSchema: { type: "object", required: ["session_code", "intent"], properties: {
    session_code: { type: "string" },
    intent: { type: "object", description: "What the tree is meant to be, written down before you judge it.", required: ["kind", "text"], properties: {
      kind: { type: "string", enum: ["species", "imaginary"] },
      text: { type: "string", description: "The scientific name with its marks to recognise it by, or the user's brief point by point." },
      height_m: { type: "array", items: { type: "number" }, description: "[low, high] at this age, from a source." },
      spread_m: { type: "array", items: { type: "number" }, description: "[low, high]" },
      leaf_length_m: { type: "array", items: { type: "number" }, description: "[low, high] of one blade or leaflet, in metres." },
      flowers_now: { type: "boolean", description: "Whether it flowers at the date shown." },
      sources: { type: "array", items: { type: "string" } } } },
    answers: { type: "object", description: "Question letter to {severity: ok|minor|major|fatal|unsure, see: what you see, no_parameter?: why no parameter can put it right}.", additionalProperties: { type: "object" } } } },
  annotations: { readOnlyHint: true, openWorldHint: false },
};

let intentAt = "";
export function check(args: any, measured: Measured[], looked: string[], params: any) {
  const { intent, answers = {} } = args;
  if (!intent?.text || !["species", "imaginary"].includes(intent.kind)) throw Error("bad-argument · intent needs kind (species or imaginary) and text");
  intentAt ||= JSON.stringify(intent);
  const facts: { question: string; severity: string; found: string }[] = [];
  for (const key of KEYS) {
    const range = intent[key];
    if (!Array.isArray(range) || range.length !== 2 || !(range[0] <= range[1])) continue;
    for (const m of measured) {
      const v = m[key], far = v > 1.5 * range[1] || v < .67 * range[0];
      if (v < range[0] || v > range[1]) facts.push({ question: key === "leaf_length_m" ? "Z" : "S", severity: far ? "major" : "minor", found: `seed ${m.seed}: ${key} ${v.toPrecision(3)}, you wrote ${range.join(" to ")}` });
    }
  }
  if (intent.flowers_now === true && !measured[0].flowers) facts.push({ question: "F", severity: "major", found: "no flowers on the tree, and you wrote that it flowers now" });
  if (!measured[0].leaves) facts.push({ question: "L", severity: "unsure", found: "no leaves at this date" });
  if (new Set(measured.map(m => `${m.height_m} ${m.leaves}`)).size < measured.length) facts.push({ question: "V", severity: "fatal", found: "two seeds grow the same tree" });
  const heights = measured.map(m => m.height_m).sort((a, b) => a - b);
  if (heights[0] < .55 * heights[1] || heights[2] > 1.8 * heights[1]) facts.push({ question: "V", severity: "major", found: `heights at three seeds: ${heights.map(h => h.toFixed(1)).join(", ")} m` });
  const missing = KEYS.filter(k => !Array.isArray(intent[k])).filter(() => intent.kind === "species");
  const unseen = rubric.views.filter(v => !looked.includes(v) && !(v === "front" && looked.includes("frame")));
  const open = rubric.questions.filter(q => (q.id !== "T" || intent.kind === "imaginary") && !rubric.severities[answers[q.id]?.severity as "ok"]);
  const said = Object.entries(answers as Record<string, any>).map(([question, a]) => ({ question, severity: a.severity, found: a.see, no_parameter: a.no_parameter }));
  const all = [...facts, ...said] as any[];
  const bad = all.filter(f => f.severity === "fatal" || f.severity === "major");
  const outcome = unseen.length || open.length ? "not finished: look and answer"
    : bad.some(f => f.no_parameter) ? "engine gap: follow the report-engine-gap prompt, and tell the user what the tree lacks"
    : bad.length ? "fix: change the tree and check again"
    : all.some(f => f.severity === "unsure") ? "ask the user" : "finished";
  return { rubric: rubric.version, outcome, good_enough: rubric.good_enough[intent.kind as "species"], rule: rubric.good_enough.rule,
    measured: measured.map(m => ({ seed: m.seed, height_m: +m.height_m.toFixed(1), spread_m: +m.spread_m.toFixed(1), trunk_m: +m.trunk_m.toFixed(2), crown_base_m: +m.crown_base_m.toFixed(1), leaf_length_m: +m.leaf_length_m.toFixed(3), leaves: m.leaves, flowers: m.flowers })),
    found_by_measuring: facts, ...(missing.length && { write_down_from_a_source: missing }),
    ...(JSON.stringify(intent) !== intentAt && { intent_changed: "The intent is not the one first written down. Change it only when the user or a source says so." }),
    look_at: unseen, ...(looked.length < 2 && { seeds: `Also look at the front at seeds ${measured[1].seed} and ${measured[2].seed}, then set the seed back.` }),
    answer: open.map(q => ({ id: q.id, ask: q.ask })), severities: rubric.severities,
    note: "This is the maker's own check, not an independent one. Say so when you report it.", age: params.family?.age };
}
