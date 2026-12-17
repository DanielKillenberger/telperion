// The Codex terminal a rollout is replayed in: each event as a block of HTML,
// and the page that shows the blocks a given millisecond has reached. The page
// is a pure function of that millisecond, so a frame is rendered once however
// often it is asked for.

/** @typedef {import("./rollout.mjs").Event} Event */
/** @typedef {{ t: number, end?: number, cls: string, html: string, stream?: string, tool?: boolean, published?: boolean }} Block */

const esc = text => String(text).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
const cut = (text, n) => text.length > n ? text.slice(0, n - 1) + "…" : text;
const span = (cls, text) => `<span class="${cls}">${esc(text)}</span>`;
const MEASURE = /(\d[\d,.]*(?:\s?[–-]\s?\d[\d,.]*)?\s?(?:kg\/m³|kg\/m3|kg m-3|g\/cm³|g\/cm3|g cm-3|GPa|MPa|cm|mm|m|years?|yr|%|°))(?![\w/])/g;

/** At most `n` lines, the rest counted. */
function lines(text, n, pick = all => all.slice(0, n)) {
  const all = text.replace(/\s+$/, "").split("\n");
  const kept = pick(all).map(line => cut(line, 180));
  return { kept, more: all.length - kept.length };
}

/** A read file's telling lines: its headings and the lines that carry a figure. */
const telling = n => all => {
  const picked = all.filter(line => /^#{1,3} /.test(line) || MEASURE.test(line) && (MEASURE.lastIndex = 0, true));
  return (picked.length >= 3 ? picked : all.filter(line => line.trim())).slice(0, n);
};

function output(text, { n = 6, read = false, bad = false } = {}) {
  if (!text.trim()) return "";
  const { kept, more } = lines(text, n, read ? telling(n) : undefined);
  const indent = Math.min(...kept.filter(line => line.trim()).map(line => line.search(/\S/)));
  const body = kept.map(line => line.slice(indent)).map(line => {
    const safe = esc(line);
    return `<div class="l">${read ? safe.replace(MEASURE, '<span class="num">$1</span>') : safe}</div>`;
  }).join("");
  return `<div class="out${bad ? " bad" : ""}">${body}${more > 0 ? `<div class="l more">… +${more} lines</div>` : ""}</div>`;
}

const value = v => typeof v === "string" ? JSON.stringify(cut(v, 96)) : cut(JSON.stringify(v) ?? "null", 96);

function path(text) {
  const at = text.lastIndexOf("/");
  return at < 0 ? span("leaf", text) : span("pth", text.slice(0, at + 1)) + span("leaf", text.slice(at + 1));
}

function rows(record, cls, n = 16) {
  const entries = Object.entries(record ?? {});
  return entries.slice(0, n).map(([key, v]) =>
    `<div class="kv ${cls}">${path(key)}<span class="eq"> ${cls === "cite" ? "←" : "="} </span>${span("val", cls === "cite" ? cut(String(v), 150) : value(v))}</div>`).join("") +
    (entries.length > n ? `<div class="kv more">… +${entries.length - n} more</div>` : "");
}

/** The arguments of an MCP call, the telling ones spelt out. */
function argsHtml({ tool, args }) {
  const { set, citations, source, sources, notes, note, ...rest } = args;
  const parts = [];
  if (set && typeof set === "object") parts.push(rows(set, "set"));
  if (typeof source === "string") parts.push(`<div class="kv cite">${span("pth", "source")}<span class="eq"> ← </span>${span("val", cut(source, 150))}</div>`);
  if (citations && typeof citations === "object") parts.push(rows(citations, "cite", 8));
  if (typeof notes === "string") parts.push(`<div class="notes">${esc(cut(notes.trim(), 420))}</div>`);
  for (const url of Array.isArray(sources) ? sources.slice(0, 8) : []) parts.push(`<div class="kv">${span("pth", "source ")}${span("url", cut(String(url), 84))}</div>`);
  const shown = tool === "publish_to_library" || tool === "set_tree_metadata" ? rest : Object.fromEntries(Object.entries(rest).slice(0, 6));
  if (Object.keys(shown).length) parts.push(rows(shown, "arg", 8));
  return parts.join("");
}

const count = n => Number(n).toLocaleString("en-US");

/** One line for what a call returned. */
function resultHtml({ tool, result, error, image, published }) {
  if (error) return `<div class="out bad"><div class="l">✗ ${esc(cut(error, 260))}</div></div>`;
  if (published) return `<div class="banner">✔ PUBLISHED&nbsp; ${esc(published)}</div>`;
  const facts = [];
  const r = result && typeof result === "object" && !Array.isArray(result) ? result : {};
  if (image) facts.push(`▣ frame ${image.mime.replace("image/", "")} ${Math.round(image.bytes / 1024)} KB`);
  if (typeof r.status === "string") facts.push(r.status.replaceAll("_", " "));
  if (Array.isArray(r.missing_fields) && r.missing_fields.length) facts.push("missing " + cut(r.missing_fields.join(", "), 110));
  if (r.step !== undefined && typeof r.step !== "object") facts.push("step " + r.step);
  const m = r.metrics;
  if (m && typeof m === "object") {
    if (m.height_m !== undefined) facts.push(`height ${m.height_m} m`);
    if (m.bounds?.min && m.bounds?.max) facts.push(`spread ${Math.round((m.bounds.max[0] - m.bounds.min[0]) * 10) / 10} m`);
    if (m.foliage_instances !== undefined) facts.push(`${count(m.foliage_instances)} leaves`);
    if (m.floret_instances) facts.push(`${count(m.floret_instances)} florets`);
    if (m.build_ms !== undefined) facts.push(`grown in ${count(m.build_ms)} ms`);
  }
  for (const key of ["rows", "presets", "steps", "trees"]) if (Array.isArray(r[key])) facts.push(`${r[key].length} ${key}`);
  if (!facts.length && result !== null && result !== undefined)
    facts.push(cut(typeof result === "string" ? result : JSON.stringify(result), 240));
  return facts.length ? `<div class="out"><div class="l">${tool === "capture_view" ? "" : "✓ "}${esc(facts.join(" · "))}</div></div>` : "";
}

/** A prompt's opening: its heading and the whole first paragraph, as plain lines. */
function opening(text) {
  const all = text.split("\n"), heading = line => /^#{1,6} /.test(line);
  const first = all.findIndex(line => line.trim() && !heading(line));
  const paragraph = [];
  for (let i = first; i >= 0 && all[i]?.trim() && !heading(all[i]); i++) paragraph.push(all[i]);
  const title = all.slice(0, first < 0 ? all.length : first).findLast(heading);
  const kept = [...(title ? [title] : []), ...paragraph].map(line => line.replace(/^#{1,6} /, "").replace(/\*\*|`/g, ""));
  return { kept, more: all.filter(line => line.trim()).length - kept.length };
}

/** The events as blocks: a call when it starts, its result when it returns.
 *  @param {Event[]} events @returns {Block[]} */
export function toBlocks(events) {
  /** @type {Block[]} */
  const blocks = [];
  const later = (event, html, extra = {}) => { if (html) blocks.push({ t: Math.max(event.end, event.t + 1), cls: "b res", html, ...extra }); };
  for (const event of events) {
    const { t } = event;
    if (event.kind === "user") {
      const { kept, more } = event.whole ? { kept: event.text.split("\n"), more: 0 } : opening(event.text);
      blocks.push({ t, cls: "b user", html: `<span class="m">›</span><div class="x">${esc(kept.join("\n"))}${more > 0 ? `\n… +${more} lines` : ""}</div>` });
    } else if (event.kind === "say") {
      blocks.push({ t, end: event.end, cls: "b say", html: `<span class="m">●</span><div class="x"></div>`, stream: event.text });
    } else if (event.kind === "thinking") {
      if (event.text) blocks.push({ t, end: event.end, cls: "b think", html: `<div class="lab">thinking</div><div class="x"></div>`, stream: event.text });
      else blocks.push({ t: event.end, cls: "b think quiet", html: `<div class="lab">✻ thought for ${((event.end - event.t) / 1000).toFixed(1)} s</div>` });
    } else if (event.kind === "shell") {
      const head = event.read ? `${span("verb", "read")} ${span("file", cut(event.read, 150))}`
        : `${span("p", "$")} ${esc(lines(event.command, 3).kept.join("\n"))}`;
      blocks.push({ t, cls: "b shell", html: `<div class="h">${head}</div>`, tool: true });
      later(event, output(event.output, { n: event.read ? 12 : 6, read: !!event.read, bad: !event.ok }));
    } else if (event.kind === "mcp") {
      const note = typeof event.args.note === "string" ? `<span class="note"> — ${esc(cut(event.args.note, 120))}</span>` : "";
      const pub = event.tool === "publish_to_library" ? " pub" : "";
      blocks.push({ t, cls: "b mcp" + pub, tool: true,
        html: `<div class="h">${span("srv", event.server)}<span class="dot">.</span>${span("tool", event.tool)}${note}</div>${argsHtml(event)}` });
      later(event, resultHtml(event), { cls: "b res" + (event.published ? " pub" : ""), published: !!event.published });
    } else if (event.kind === "search") {
      blocks.push({ t, cls: "b shell", tool: true, html: `<div class="h">${span("verb", "search")} ${esc(cut(event.query, 200))}</div>` +
        `<div class="out">${event.results.map(r => `<div class="l">${span("url", r.domain)} ${esc(cut(r.title, 90))}</div>`).join("")}</div>` });
    } else if (event.kind === "file") {
      blocks.push({ t, cls: "b shell", tool: true, html: event.changes.map(c =>
        `<div class="h">${span("verb", "edit")} ${span("file", cut(c.path, 120))} <span class="add">+${c.added}</span> <span class="del">−${c.removed}</span></div>`).join("") });
    } else if (event.kind === "image") {
      blocks.push({ t, cls: "b shell", tool: true, html: `<div class="h">${span("verb", "view")} ${span("file", cut(event.path, 150))}</div>` });
    } else if (event.kind === "script") {
      blocks.push({ t, cls: "b shell", tool: true, html: `<div class="h">${span("verb", "run")} ${esc(lines(event.code, 3).kept.join("\n"))}</div>` });
      later(event, output(event.output.replace(/^Script completed\nWall time [^\n]*\nOutput:\n/, "")));
    }
  }
  return blocks.sort((a, b) => a.t - b.t);
}

const CSS = `
*{box-sizing:border-box;margin:0}
html,body{width:864px;height:1080px;overflow:hidden;background:#0a0d12;color:#c9d1d9;
  font:15px/1.5 "JetBrains Mono","JetBrainsMono Nerd Font","JetBrainsMono NF","Cascadia Code","DejaVu Sans Mono",monospace;
  -webkit-font-smoothing:antialiased;text-rendering:geometricPrecision;font-variant-ligatures:none}
#top,#bot{position:absolute;left:0;right:0;height:44px;display:flex;align-items:center;gap:14px;padding:0 18px;background:#11151c;z-index:2;font-size:14px}
#top{top:0;border-bottom:1px solid #1e2530}#bot{bottom:0;border-top:1px solid #1e2530;color:#8b96a5}
.lights{display:flex;gap:7px}.lights i{width:11px;height:11px;border-radius:50%;background:#2a313c}
#title{color:#e6edf3;font-weight:600}#title .sep{color:#4b5563;padding:0 7px;font-weight:400}#title .dim{color:#9aa5b4;font-weight:500}
.grow{flex:1}#speed{color:#0a0d12;background:#e3b341;border-radius:4px;padding:1px 7px;font-weight:700;font-size:13px}
#clock{color:#e6edf3;font-variant-numeric:tabular-nums}
#bot b{color:#e6edf3;font-weight:600;font-variant-numeric:tabular-nums}
#pub{color:#3ddc97}#pub b{color:#3ddc97}#pub.flash{background:#0f3d2c;border-radius:5px;padding:2px 9px;margin:0 -9px}
#view{position:absolute;top:44px;bottom:44px;left:0;right:0;overflow:hidden}
#view::before{content:"";position:absolute;inset:0 0 auto 0;height:46px;background:linear-gradient(#0a0d12,#0a0d1200);z-index:1}
#col{position:absolute;left:0;right:0;bottom:0;padding:0 18px 14px}
.b{margin-top:13px;white-space:pre-wrap;overflow-wrap:anywhere}
.b.res{margin-top:3px}
.x{flex:1;min-width:0}
.say,.user{display:flex;gap:10px}
.say{color:#f4f7fa;font-size:16px;line-height:1.52}.say .m{color:#7d8794}
.say code,.think code{color:#9ecbff}.say b{color:#fff;font-weight:700}
.user{background:#141a24;border-left:3px solid #58a6ff;padding:8px 12px;color:#e6edf3;font-weight:600}.user .m{color:#58a6ff}
.think{border-left:2px solid #1f6f7a;padding-left:12px;color:#6fb6c2;font-style:italic;font-size:14.5px}
.think .lab{color:#3e8f9b;font-style:normal;font-size:12.5px;letter-spacing:.08em;text-transform:uppercase}
.think.quiet{border-left-color:#1c2a33}.think.quiet .lab{color:#4a6470;text-transform:none;letter-spacing:0;font-size:13.5px}
.cur{color:#9aa5b4;font-style:normal}
.shell .h,.mcp .h{color:#d5dbe3}.p{color:#3fb950;font-weight:700}
.verb{color:#0a0d12;background:#58a6ff;border-radius:3px;padding:0 6px;font-weight:700;font-size:13px}.file{color:#9ecbff}
.out{border-left:2px solid #222a35;margin-left:3px;padding-left:12px;color:#8b96a5;font-size:13.5px;line-height:1.45}
.out .l{white-space:pre;overflow:hidden;text-overflow:ellipsis}.out.bad{border-left-color:#8e2f2f;color:#f0888a}
.more{color:#566170}.num{color:#e3b341;font-weight:600}.url{color:#58a6ff}.add{color:#3fb950}.del{color:#f0888a}
.mcp{border-left:2px solid #6e56cf;padding-left:12px}
.srv{color:#8b7fd6}.dot{color:#566170}.tool{color:#c4b5fd;font-weight:700}.note{color:#9aa5b4;font-style:italic}
.kv{font-size:14px;line-height:1.45;padding-left:14px;text-indent:-14px}.pth{color:#6b7684}.leaf{color:#e6edf3;font-weight:600}
.eq{color:#566170}.val{color:#e3b341}.cite .val{color:#8fd0a8}.arg .val{color:#b8c2cf}.arg .leaf{font-weight:500;color:#b8c2cf}
.notes{color:#aab4c2;font-size:13.5px;border-left:2px solid #2a3340;padding-left:10px;margin:3px 0 3px 2px}
.mcp.pub{border-left:3px solid #3ddc97;background:#0c1f18;padding:8px 12px}.mcp.pub .tool{color:#3ddc97}.mcp.pub .srv{color:#2aa873}
.res.pub{margin-top:0}
.banner{background:#3ddc97;color:#04130c;font-weight:800;font-size:16px;padding:7px 12px;letter-spacing:.02em}
`;

/** Runs in the page: fills the column for a millisecond and names the frame. */
function client() {
  const WINDOW = 80, ENTER = 180;
  const $ = id => document.getElementById(id);
  const escape = text => text.replace(/[&<>]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;" }[c]));
  const fmt = text => escape(text).replace(/`([^`\n]+)`/g, "<code>$1</code>").replace(/\*\*([^*\n]+)\*\*/g, "<b>$1</b>");
  const until = (list, t) => { let lo = 0, hi = list.length; while (lo < hi) { const mid = lo + hi >> 1; if (list[mid].t <= t) lo = mid + 1; else hi = mid; } return lo; };
  const clock = ms => { const s = Math.max(0, Math.floor(ms / 1000)); return [s / 3600, s / 60 % 60, s % 60].map(n => String(Math.floor(n)).padStart(2, "0")).join(":"); };
  const short = n => n >= 1e6 ? (n / 1e6).toFixed(2) + "M" : n >= 1e3 ? (n / 1e3).toFixed(1) + "k" : String(n);
  let S, nodes = new Map(), shown = 0;
  window.setup = state => {
    S = state;
    let tools = 0, pubs = 0;
    for (const block of S.blocks) { block.tools = tools += block.tool ? 1 : 0; block.pubs = pubs += block.published ? 1 : 0; }
    S.pubTimes = S.blocks.filter(block => block.published).map(block => block.t);
    $("title").innerHTML = S.title.map((part, i) => `<span class="${i ? "dim" : ""}">${escape(part)}</span>`).join('<span class="sep">·</span>');
  };
  window.renderAt = (t, speed) => {
    const col = $("col"), now = until(S.blocks, t);
    if (now < shown) { col.textContent = ""; nodes.clear(); shown = Math.max(0, now - WINDOW); }
    for (let i = Math.max(shown, now - WINDOW); i < now; i++) {
      const node = document.createElement("div");
      node.className = S.blocks[i].cls;
      node.innerHTML = S.blocks[i].html;
      col.append(node);
      nodes.set(i, node);
    }
    shown = now;
    for (const [i, node] of nodes) if (i < now - WINDOW) { node.remove(); nodes.delete(i); }
    let offset = 0, typed = 0;
    for (const [i, node] of nodes) {
      const block = S.blocks[i];
      if (block.stream !== undefined) {
        const whole = block.stream.length, span = Math.max(1, (block.end ?? block.t) - block.t);
        const chars = t >= block.t + span ? whole : Math.floor(whole * (t - block.t) / span);
        if (node.chars !== chars) {
          node.querySelector(".x").innerHTML = fmt(block.stream.slice(0, chars)) + (chars < whole ? '<span class="cur">▍</span>' : "");
          node.chars = chars;
        }
        if (chars < whole) typed += chars + i;
        continue;
      }
      const age = t - block.t;
      if (age < ENTER) {
        const p = 1 - (1 - age / ENTER) ** 3;
        node.style.opacity = String(p);
        offset += (1 - p) * (node.offsetHeight + 13);
      } else if (node.style.opacity) node.style.opacity = "";
    }
    offset = Math.round(offset);
    col.style.transform = offset ? `translateY(${offset}px)` : "";
    const last = S.blocks[now - 1], tokens = S.tokens[until(S.tokens, t) - 1]?.total ?? 0;
    const flash = S.pubTimes.some(at => t >= at && t - at < 2500);
    const text = { clock: clock(t - S.t0), speed: speed === 1 ? "" : `${speed}×`, pubs: String(last?.pubs ?? 0),
      tools: String(last?.tools ?? 0), tokens: short(tokens) };
    for (const [id, value] of Object.entries(text)) if ($(id).textContent !== value) $(id).textContent = value;
    $("speed").style.display = text.speed ? "" : "none";
    $("pub").className = flash ? "flash" : "";
    return [now, offset, typed, flash, ...Object.values(text)].join("|");
  };
}

/** The terminal page; `window.setup(state)` then `window.renderAt(ms, speed)`. */
export const PAGE = `<!doctype html><meta charset="utf-8"><style>${CSS}</style>
<div id="top"><div class="lights"><i></i><i></i><i></i></div><div id="title"></div><div class="grow"></div><span id="speed"></span><span id="clock"></span></div>
<div id="view"><div id="col"></div></div>
<div id="bot"><span id="pub">● published <b id="pubs">0</b></span><span>tools <b id="tools">0</b></span><div class="grow"></div><span>tokens <b id="tokens">0</b></span></div>
<script>(${client})()</script>`;
