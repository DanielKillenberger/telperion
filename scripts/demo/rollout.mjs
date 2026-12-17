// Reads a Codex rollout (~/.codex/sessions/YYYY/MM/DD/rollout-*.jsonl) into
// the timed events a terminal replay draws: what the model thought, said, ran,
// read and called, each at the wall-clock millisecond it happened.
//
// A current rollout carries every item twice: as the raw `response_item` the
// model exchanged, and as an `event_msg` `item_completed` with the item's own
// start and end times and, for a script, the tools it ran inside. The items
// are read where they exist; a rollout without them is read from its
// `response_item` records.

/** @typedef {{ kind: "user", t: number, text: string, whole: boolean }
 *   | { kind: "thinking" | "say", t: number, end: number, text: string }
 *   | { kind: "shell", t: number, end: number, command: string, read: string | null, output: string, ok: boolean }
 *   | { kind: "mcp", t: number, end: number, server: string, tool: string, args: Record<string, unknown>,
 *       result: unknown, error: string | null, image: { mime: string, bytes: number } | null, published: string | null }
 *   | { kind: "search", t: number, end: number, query: string, results: { title: string, domain: string }[] }
 *   | { kind: "file", t: number, changes: { path: string, added: number, removed: number }[] }
 *   | { kind: "image", t: number, path: string }
 *   | { kind: "script", t: number, end: number, code: string, output: string }} Event */

const SECRETS = [
  /-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z ]*PRIVATE KEY-----/g,
  /\b(?:sk|pk|rk)-[A-Za-z0-9_-]{16,}/g,
  /\bgh[pousr]_[A-Za-z0-9]{20,}/g,
  /\bgithub_pat_[A-Za-z0-9_]{20,}/g,
  /\bxox[abprs]-[A-Za-z0-9-]{10,}/g,
  /\bAKIA[0-9A-Z]{16}\b/g,
  /\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{4,}/g,
];
const BEARER = /\b(Bearer\s+)[A-Za-z0-9._~+/-]{12,}=*/g;
const ASSIGNED = /((?:api[_-]?key|access[_-]?key|token|secret|password|passwd|authorization)["']?\s*[:=]\s*["']?)([^\s"',;&]{8,})/gi;

/** Text safe to film: a home directory reads `~`, and anything shaped like a
 *  credential reads `‹redacted›`.
 *  @param {string} text */
export function redact(text) {
  let safe = text.replace(/(?:file:\/\/)?\/(?:home|Users)\/[^/\s"'`:,)]+/g, "~");
  for (const pattern of SECRETS) safe = safe.replace(pattern, "‹redacted›");
  return safe.replace(BEARER, "$1‹redacted›").replace(ASSIGNED, "$1‹redacted›");
}

const SENSITIVE = /api[_-]?key|access[_-]?key|token|secret|passw|authorization|credential/i;
/** A parsed value safe to film: a string under a credential's field name is
 *  redacted whole, since its own shape gives nothing away. */
const clean = (value, hidden = false) => typeof value === "string" ? (hidden ? "‹redacted›" : redact(value))
  : Array.isArray(value) ? value.map(part => clean(part, hidden))
  : value && typeof value === "object"
    ? Object.fromEntries(Object.entries(value).map(([k, v]) => [k, clean(v, hidden || SENSITIVE.test(k))]))
  : value;

const texts = parts => (Array.isArray(parts) ? parts : [])
  .map(part => typeof part === "string" ? part : part?.text ?? "").filter(Boolean).join("\n");

/** An MCP result's text and image, through the relay's own nesting. */
function unwrap(content, found = { texts: [], image: null }) {
  for (const part of Array.isArray(content) ? content : []) {
    if (part?.type === "image" && typeof part.data === "string")
      found.image = { mime: part.mimeType ?? "image", bytes: Math.floor(part.data.length * 3 / 4) };
    if (typeof part?.text !== "string") continue;
    let inner;
    try { inner = JSON.parse(part.text); } catch { found.texts.push(part.text); continue; }
    if (Array.isArray(inner?.content)) unwrap(inner.content, found);
    else found.texts.push(inner);
  }
  return found;
}

function mcp(item, t, end, names) {
  const { session_code: _, ...args } = item.arguments ?? {};
  const { texts: found, image } = unwrap(item.result?.content);
  const result = found.length === 1 ? found[0] : found.length ? found : null;
  const failed = item.status === "failed" || item.result?.isError === true || !!item.error;
  if (typeof args.common_name === "string") names.last = args.common_name;
  const published = item.tool === "publish_to_library" && result?.status === "published";
  return { kind: "mcp", t, end, server: String(item.server ?? ""), tool: String(item.tool ?? ""), args: clean(args),
    result: clean(result), error: failed ? redact(String(item.error?.message ?? (typeof result === "string" ? result : "failed"))) : null,
    image, published: published ? redact(String(result.common_name ?? names.last ?? "tree")) : null };
}

function shell(item, t, end) {
  const command = Array.isArray(item.command) ? item.command.at(-1) : String(item.command ?? "");
  const reads = (item.parsed_cmd ?? []).filter(part => part.type === "read");
  return { kind: "shell", t, end, command: redact(command), read: reads.length ? redact(reads.map(r => r.path ?? r.name).join(", ")) : null,
    output: redact(String(item.aggregated_output ?? "")), ok: (item.exit_code ?? 0) === 0 };
}

function diffStat(change) {
  const lines = String(change.unified_diff ?? change.content ?? "").split("\n");
  return { added: lines.filter(l => /^\+(?!\+\+)/.test(l)).length, removed: lines.filter(l => /^-(?!--)/.test(l)).length };
}

/** One `item_completed` as events. */
function fromItem(payload, names, full) {
  const { item } = payload;
  const end = payload.completed_at_ms, t = payload.started_at_ms ?? end;
  switch (item.type) {
    case "UserMessage": return prompt(texts(item.content), end, full);
    case "AgentMessage": return [{ kind: "say", t, end, text: redact(texts(item.content)) }];
    case "Reasoning": return [{ kind: "thinking", t, end, text: redact(texts([...(item.summary_text ?? []), ...(item.raw_content ?? [])])) }];
    case "CommandExecution": return [shell(item, t, end)];
    case "McpToolCall": return [mcp(item, t, end, names)];
    case "FileChange": return [{ kind: "file", t: end, changes: Object.entries(item.changes ?? {})
      .map(([path, change]) => ({ path: redact(path), ...diffStat(change) })) }];
    case "ImageView": return [{ kind: "image", t: end, path: redact(String(item.path ?? "")) }];
    case "Extension": return item.kind === "web.search" && (item.query || item.action?.queries?.length) ? [{ kind: "search", t, end,
      query: redact(item.query || item.action.queries.join(" · ")),
      results: (item.results ?? []).slice(0, 4).map(r => ({ title: redact(String(r.title ?? "")), domain: String(r.domain ?? "") })) }] : [];
    default: return [];
  }
}

const HARNESS = [
  /\[MergeFoundry[^\]\n]*\][\s\S]*?(?:\[\/MergeFoundry[^\]\n]*\]|$)/g,
  /^(?:Set by the operator's request|Keep using the selected provider|Do not print (?:or copy )?managed)[^\n]*/gm,
  /^#{1,6} How to Work[^\n]*\n[\s\S]*?(?=^#{1,6} |$(?![\s\S]))/gm,
];
/** A prompt without what the harness wrapped round it: its routing lines, its
 *  bracketed sections and the working rules it hands the agent.
 *  @param {string} text */
export function withoutHarness(text) {
  let own = text;
  for (const pattern of HARNESS) own = own.replace(pattern, "");
  return own.replace(/\n{3,}/g, "\n\n").trim();
}
/** A prompt as an event; none when it was the harness speaking throughout. */
function prompt(said, t, full) {
  const text = redact(full ? said : withoutHarness(said));
  return text ? [{ kind: "user", t, text, whole: full }] : [];
}

/** A harness note the model was handed as a user turn, not a person's prompt. */
const injected = text => /^\s*<(?:user_instructions|environment_context|system-reminder|turn_aborted|multi_agent)/.test(text);

/** A call a `response_item` names, for rollouts with no item events. */
function fromCall(payload, t, output, end) {
  const name = String(payload.name ?? payload.type);
  let args = payload.arguments ?? payload.input ?? payload.action ?? {};
  if (typeof args === "string") { try { args = JSON.parse(args); } catch { /* a custom tool's free-form input */ } }
  const out = redact(typeof output === "string" ? output : texts(output));
  const tool = /^mcp__(.+?)__(.+)$/.exec(name);
  if (tool) return mcp({ server: tool[1], tool: tool[2], arguments: args, result: { content: [{ type: "text", text: out }] } }, t, end, {});
  const command = args?.command ?? args?.cmd;
  if (command) return { kind: "shell", t, end, command: redact(Array.isArray(command) ? command.at(-1) : String(command)), read: null, output: out, ok: true };
  return { kind: "script", t, end, code: redact(typeof args === "string" ? args : name + " " + JSON.stringify(args)), output: out };
}

/** The rollout as events in time order, with its model, the MCP server it
 *  called most and the running token total.
 *  @param {string} text the JSONL file
 *  @param {{ fullPrompt?: boolean }} [options] fullPrompt keeps each prompt as the harness sent it */
export function parseRollout(text, { fullPrompt = false } = {}) {
  const records = [];
  for (const line of text.split("\n")) {
    if (!line.trim()) continue;
    try { records.push(JSON.parse(line)); } catch { /* a line cut off mid-write */ }
  }
  const stamp = record => Date.parse(record.timestamp);
  const items = records.filter(r => r.type === "event_msg" && r.payload?.type === "item_completed" && r.payload.item);
  /** @type {Event[]} */
  const events = [];
  const names = { last: null };
  for (const record of items) events.push(...fromItem({ completed_at_ms: stamp(record), ...record.payload }, names, fullPrompt));

  const calls = new Map(), outputs = new Map();
  for (const record of records) {
    if (record.type !== "response_item") continue;
    const { payload } = record;
    if (/_call$/.test(payload.type)) calls.set(payload.call_id ?? payload.id, record);
    if (/_call_output$/.test(payload.type)) outputs.set(payload.call_id, record);
  }
  for (const [id, record] of calls) {
    const done = outputs.get(id), t = stamp(record), end = done ? stamp(done) : t;
    // A script whose inner tools were itemised is already on screen through them.
    if (items.length && events.some(e => e.kind !== "user" && e.kind !== "say" && e.kind !== "thinking" && e.t >= t - 50 && e.t <= end + 50)) continue;
    events.push(fromCall(record.payload, t, done?.payload.output ?? "", end));
  }
  if (!items.length) for (const record of records) {
    if (record.type !== "response_item") continue;
    const { payload } = record, t = stamp(record);
    if (payload.type === "reasoning") events.push({ kind: "thinking", t, end: t, text: redact(texts(payload.summary)) });
    if (payload.type !== "message") continue;
    const said = texts(payload.content);
    if (payload.role === "assistant") events.push({ kind: "say", t, end: t, text: redact(said) });
    if (payload.role === "user" && !injected(said)) events.push(...prompt(said, t, fullPrompt));
  }
  events.sort((a, b) => a.t - b.t);

  const tokens = records.filter(r => r.type === "event_msg" && r.payload?.type === "token_count" && r.payload.info?.total_token_usage)
    .map(r => ({ t: stamp(r), total: r.payload.info.total_token_usage.total_tokens }));
  const servers = new Map();
  for (const event of events) if (event.kind === "mcp") servers.set(event.server, (servers.get(event.server) ?? 0) + 1);
  const model = records.findLast(r => r.type === "turn_context" && r.payload?.model)?.payload.model ?? "codex";
  return { model: String(model), server: [...servers].sort((a, b) => b[1] - a[1])[0]?.[0] ?? null, events, tokens,
    startMs: events[0]?.t ?? 0, endMs: events.reduce((last, e) => Math.max(last, "end" in e ? e.end : e.t), 0) };
}

/** `0-120:1x,120-900:8x,900-:1x`: speeds over stretches of the session clock,
 *  in seconds from the composite's start; an open end runs to the finish.
 *  @param {string} spec */
export function parseSpeedMap(spec) {
  const pieces = spec.split(",").map(part => {
    const found = /^\s*(\d+(?:\.\d+)?)-(\d+(?:\.\d+)?)?:(\d+(?:\.\d+)?)x?\s*$/.exec(part);
    if (!found) throw Error(`--speed-map piece "${part}" is not <from>-<to>:<speed>x`);
    const piece = { from: Number(found[1]), to: found[2] === undefined ? Infinity : Number(found[2]), speed: Number(found[3]) };
    if (piece.to <= piece.from || piece.speed < 0.25 || piece.speed > 64) throw Error(`--speed-map piece "${part}" needs from < to and a speed from 0.25 to 64`);
    return piece;
  }).sort((a, b) => a.from - b.from);
  for (let i = 1; i < pieces.length; i++)
    if (pieces[i].from < pieces[i - 1].to) throw Error("--speed-map pieces overlap at " + pieces[i].from + " s");
  return pieces;
}

/** The session's seconds laid over the output's: every stretch with its speed
 *  (1 where the map names none), the output's length, and the session second
 *  and speed showing at an output second.
 *  @param {{ from: number, to: number, speed: number }[]} map @param {number} seconds the session's length */
export function timeline(map, seconds) {
  const pieces = [];
  let at = 0;
  for (const piece of [...map, { from: seconds, to: seconds, speed: 1 }]) {
    const from = Math.min(piece.from, seconds), to = Math.min(piece.to, seconds);
    if (from > at) pieces.push({ from: at, to: from, speed: 1 });
    if (to > from) pieces.push({ from, to, speed: piece.speed });
    at = Math.max(at, to);
  }
  let out = 0;
  for (const piece of pieces) { piece.out = out; out += (piece.to - piece.from) / piece.speed; }
  const piece = second => pieces.findLast(p => p.out <= second) ?? pieces[0];
  return { pieces, duration: out,
    sessionAt: second => { const p = piece(second); return p ? Math.min(p.to, p.from + (second - p.out) * p.speed) : 0; },
    speedAt: second => piece(second)?.speed ?? 1 };
}
