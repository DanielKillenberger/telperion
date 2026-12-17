import { expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { ffmpegArgs, parse as compositeOptions, span } from "./render-codex-composite.mjs";
import { parseRollout, parseSpeedMap, redact, timeline, withoutHarness } from "./rollout.mjs";
import { framesDue, parse as studioOptions } from "./start-rehearsal-studio.mjs";
import { toBlocks } from "./terminal-view.mjs";

const sample = readFileSync(new URL("./fixtures/rollout-sample.jsonl", import.meta.url), "utf8");
const base = Date.UTC(2026, 11, 16, 18, 0, 0);

it("reads a rollout's items in time order with their own start and end", () => {
  const rollout = parseRollout(sample);
  expect(rollout).toMatchObject({ model: "gpt-6.3-astra", server: "telperion", startMs: base + 100, endMs: base + 11000 });
  expect(rollout.events.map(event => event.kind)).toEqual(
    ["user", "thinking", "shell", "mcp", "say", "mcp", "mcp", "say", "mcp", "mcp", "mcp", "say"]);
  expect(rollout.events[1]).toMatchObject({ t: base + 400, end: base + 1600, text: expect.stringContaining("dossier comes first") });
  expect(rollout.tokens).toEqual([{ t: base + 2000, total: 21879 }, { t: base + 8800, total: 402600 }]);
});

it("shows an MCP call as its arguments, its result and its image, without the session code", () => {
  const calls = parseRollout(sample).events.filter(event => event.kind === "mcp");
  const patch = calls.find(call => call.tool === "apply_patch");
  expect(patch.args).toEqual({ note: "Clump of leaning stems, cited wood", set: { "/traits/form/stemCount": 4, "/traits/wood/rhoDry": 490 },
    citations: { "/traits/wood/rhoDry": "Zanne et al. 2009, Global Wood Density Database: Betula nigra 0.49 g/cm3" } });
  expect(patch.result.metrics.height_m).toBe(19.4);
  // The relay nests a capture's text and image one level down.
  expect(calls.find(call => call.tool === "capture_view")).toMatchObject({ image: { mime: "image/webp", bytes: 3000 }, result: { view: "whole", step: 1 } });
  expect(calls.filter(call => call.error)).toMatchObject([{ tool: "apply_patch", error: expect.stringContaining("unknown-row") }]);
  expect(calls.filter(call => call.published).map(call => call.published)).toEqual(["River birch"]);
  expect(JSON.stringify(calls)).not.toContain("K7M4-Q2P9\",\"note");
});

it("never films instructions, a home directory or a credential", () => {
  const filmed = JSON.stringify(toBlocks(parseRollout(sample).events));
  expect(filmed).not.toMatch(/never shown|\/home\/ada|abcd1234efgh5678/);
  expect(filmed).toContain("~/telperion/docs/demo/rehearsal-dossiers/river-birch.md");
  expect(redact("cat /Users/grace/notes; curl -H 'Authorization: Bearer abcdef0123456789abcd' x"))
    .toBe("cat ~/notes; curl -H 'Authorization: Bearer ‹redacted›' x");
  expect(redact("OPENAI_API_KEY=sk-proj-abcdefghijklmnop1234 and ghp_abcdefghijklmnopqrstuv0123")).not.toMatch(/abcdefghij/);
  expect(redact('{"password": "hunter2hunter2"}')).toBe('{"password": "‹redacted›"}');
  // A parsed argument or result keeps no field name beside its value, so the name decides.
  const call = { type: "McpToolCall", server: "telperion", tool: "add_research", status: "completed",
    arguments: { session_code: "K7M4-Q2P9", auth: { password: "hunter2", api_key: "short" }, note: "plain" },
    result: { content: [{ type: "text", text: JSON.stringify({ ok: true, access_token: "opaque", list: [{ secret: "s3" }] }) }] } };
  const line = JSON.stringify({ timestamp: new Date(base).toISOString(), type: "event_msg",
    payload: { type: "item_completed", started_at_ms: base, item: call } });
  const shown = JSON.stringify(toBlocks(parseRollout(line).events));
  expect(shown).not.toMatch(/hunter2|short|opaque|s3/);
  expect(shown).toContain("plain");
  // Figures a viewer should read stay as they are.
  expect(redact("total_tokens=402600, density 490 kg/m3")).toBe("total_tokens=402600, density 490 kg/m3");
});

it("reads a rollout that has only response items", () => {
  const line = (ms, payload) => JSON.stringify({ timestamp: new Date(base + ms).toISOString(), type: "response_item", payload });
  const old = [
    line(0, { type: "message", role: "user", content: [{ type: "input_text", text: "<environment_context>cwd</environment_context>" }] }),
    line(10, { type: "message", role: "user", content: [{ type: "input_text", text: "Fit a hazel." }] }),
    line(500, { type: "reasoning", summary: [{ type: "summary_text", text: "Hazel sprouts from the base." }] }),
    line(900, { type: "function_call", name: "shell", call_id: "c1", arguments: JSON.stringify({ command: ["bash", "-lc", "cat hazel.md"] }) }),
    line(1100, { type: "function_call_output", call_id: "c1", output: "# Common hazel" }),
    line(1500, { type: "function_call", name: "mcp__telperion__search_parameters", call_id: "c2", arguments: "{\"query\":\"multi stem\"}" }),
    line(1700, { type: "function_call_output", call_id: "c2", output: "{\"rows\":[1,2]}" }),
    line(2000, { type: "message", role: "assistant", content: [{ type: "output_text", text: "Done." }] }),
  ].join("\n");
  expect(parseRollout(old).events).toMatchObject([
    { kind: "user", text: "Fit a hazel." }, { kind: "thinking", text: "Hazel sprouts from the base." },
    { kind: "shell", t: base + 900, end: base + 1100, command: "cat hazel.md", output: "# Common hazel" },
    { kind: "mcp", server: "telperion", tool: "search_parameters", args: { query: "multi stem" }, result: { rows: [1, 2] } },
    { kind: "say", text: "Done." },
  ]);
});

it("draws a call when it starts and its result when it returns, the publish in its own colours", () => {
  const blocks = toBlocks(parseRollout(sample).events);
  expect(blocks.map(block => block.t)).toEqual([...blocks.map(block => block.t)].sort((a, b) => a - b));
  const patch = blocks.find(block => block.html.includes("apply_patch"));
  expect(patch).toMatchObject({ t: base + 4300, tool: true });
  expect(patch.html).toContain('<span class="pth">/traits/wood/</span><span class="leaf">rhoDry</span><span class="eq"> = </span><span class="val">490</span>');
  expect(blocks.find(block => block.t === base + 5100).html).toContain("step 1 · height 19.4 m · spread 12.5 m · 48,210 leaves · grown in 412 ms");
  expect(blocks.filter(block => block.published)).toMatchObject([{ t: base + 9900, cls: "b res pub", html: expect.stringContaining("PUBLISHED&nbsp; River birch") }]);
  // A read shows the file's figures, marked, not its first lines.
  expect(blocks.find(block => block.html.includes("490 kg/m3</span>")).html).toContain('<span class="num">18-25 m</span>');
  expect(blocks.find(block => block.stream?.startsWith("The dossier describes"))).toMatchObject({ t: base + 2400, end: base + 4200, cls: "b say" });
});

it("lays a speed map over the session and refuses one that cannot be", () => {
  const plan = timeline(parseSpeedMap("10-30:4x,40-:2"), 60);
  expect(plan.pieces.map(({ from, to, speed }) => [from, to, speed])).toEqual([[0, 10, 1], [10, 30, 4], [30, 40, 1], [40, 60, 2]]);
  expect(plan.duration).toBe(35);
  expect([0, 10, 12.5, 15, 25, 30, 35].map(plan.sessionAt)).toEqual([0, 10, 20, 30, 40, 50, 60]);
  expect([5, 12, 20, 30].map(plan.speedAt)).toEqual([1, 4, 1, 2]);
  expect(timeline([], 5)).toMatchObject({ duration: 5, pieces: [{ from: 0, to: 5, speed: 1 }] });
  for (const [spec, said] of [["fast", "is not <from>-<to>"], ["30-10:2x", "from < to"], ["0-10:100x", "0.25 to 64"], ["0-20:2x,10-30:4x", "overlap"]])
    expect(() => parseSpeedMap(spec)).toThrow(said);
});

it("finds the wall clock both recordings share, or says they share none", () => {
  const rollout = { startMs: 10_000, endMs: 70_000 }, session = { start_epoch_ms: 4_000, stop_epoch_ms: 50_000 };
  expect(span(rollout, session, { align: "wall", start: 0, duration: Infinity })).toEqual({ from: 10_000, to: 50_000, shift: 0 });
  expect(span(rollout, session, { align: "wall", start: 5, duration: 10 })).toEqual({ from: 15_000, to: 25_000, shift: 0 });
  expect(span(rollout, session, { align: "start", start: 0, duration: Infinity })).toEqual({ from: 4_000, to: 50_000, shift: -6_000 });
  expect(span(rollout, { start_epoch_ms: 4_000, frames: 300, fps: 30 }, { align: "wall", start: 0, duration: Infinity }).to).toBe(14_000);
  expect(() => span(rollout, { start_epoch_ms: 90_000, stop_epoch_ms: 99_000 }, { align: "wall", start: 0, duration: Infinity })).toThrow("share no time");
  // A recording that starts inside the three seconds the last block is held shares nothing with the session.
  expect(() => span(rollout, { start_epoch_ms: rollout.endMs + 1_000, stop_epoch_ms: rollout.endMs + 9_000 },
    { align: "wall", start: 0, duration: Infinity })).toThrow("share no time");
  // The encoded frames bound the recording, not the moment ffmpeg finished.
  expect(span(rollout, { start_epoch_ms: 4_000, frames: 300, fps: 30, stop_epoch_ms: 40_000 }, { align: "wall", start: 0, duration: Infinity }).to).toBe(14_000);
});

it("cuts the recording to each stretch's seconds and speed", () => {
  const args = ffmpegArgs({ browser: "b.mp4", out: "o.mp4" }, timeline(parseSpeedMap("4-8:2x"), 10).pieces, 6);
  expect(args.filter((_, i) => ["-ss", "-t"].includes(args[i - 1]))).toEqual(["6.000", "4.000", "10.000", "4.000", "14.000", "2.000"]);
  const graph = args[args.indexOf("-filter_complex") + 1];
  expect(graph).toContain("[2:v]setpts=(PTS-STARTPTS)/2,fps=30[p1]");
  expect(graph).toContain("concat=n=3:v=1:a=0[cut]");
  expect(graph).toContain("hstack=inputs=2");
  expect(args.at(-1)).toBe("o.mp4");
});

it("reads both command lines and refuses what would break the film", () => {
  expect(studioOptions([])).toMatchObject({ port: 8788, reset: false, build: false, width: 1056, height: 1080, fps: 30,
    out: "/tmp/telperion-rehearsal/browser.mp4", dbDir: expect.stringMatching(/\/\.demo-rehearsal-db$/) });
  expect(studioOptions(["--reset-db", "--build", "--width", "960", "--dir", "/tmp/x"])).toMatchObject({ reset: true, build: true, width: 960, out: "/tmp/x/browser.mp4" });
  for (const [argv, said] of [[["--width", "1055"], "must be even"], [["--fps", "0"], "1 to 60"], [["--port"], "needs a value"],
    [["--mcp-url", "https://example.org"], "/mcp URL"], [["--headed"], "Unknown option"]])
    expect(() => studioOptions(argv)).toThrow(said);
  const four = ["--rollout", "r.jsonl", "--browser", "b.mp4", "--session", "s.json", "--out", "o.mp4"];
  expect(compositeOptions([...four, "--speed-map", "0-60:8x", "--start", "2.5"])).toMatchObject({ align: "wall", start: 2.5, speedMap: [{ from: 0, to: 60, speed: 8 }] });
  for (const [argv, said] of [[four.slice(2), "--rollout is required"], [[...four, "--align", "end"], "wall or start"], [[...four, "--duration", "0"], "above 0"]])
    expect(() => compositeOptions(argv)).toThrow(said);
});

it("owes the encoder one frame per tick of the wall clock", () => {
  expect(framesDue(1000, 1000, 30, 0)).toBe(1);
  expect(framesDue(1000, 2000, 30, 1)).toBe(30);
  // A stall is made up in full, so frame n stays at start + n / fps.
  expect(framesDue(1000, 11_000, 30, 31)).toBe(270);
  expect(framesDue(1000, 1010, 30, 1)).toBe(0);
});

it("refuses a state directory that is the repository or holds it", () => {
  for (const dir of ["", ".", "..", "/"]) expect(() => studioOptions(["--db-dir", dir]), dir).toThrow("--db-dir");
  expect(studioOptions(["--db-dir", "state/rehearsal"]).dbDir).toMatch(/\/state\/rehearsal$/);
});

it("opens on the prompt's own words, not the harness's, and leaves the rest of the session verbatim", () => {
  const asked = "Author a river birch from docs/demo/rehearsal-dossiers/river-birch.md. My live session code is K7M4-Q2P9.";
  const wrapped = [
    "Set by the operator's request, which comes before the repository's instruction files: this runs on Main Codex.",
    "Keep using the selected provider account for inference.\nDo not print managed credentials.",
    "## Mission: Live Botanical Authoring Rehearsal",
    "You are connected to a **live** Studio through the `telperion` MCP server.",
    "Author three species from their dossiers.",
    "## How to Work (Important)\nViewers will watch.\n- Connect first.\n  1. Start from a neutral base.",
    "## Final Report\nReturn a concise report.",
    "[MergeFoundry Flow-Next One]\nRead the Flow skill.\n[/MergeFoundry Flow-Next One]",
    "[MergeFoundry visual replies]\nThe operator reads this session.\n\n- `--chart-1`: series 1\n[/MergeFoundry visual replies]",
  ].join("\n\n");
  expect(sample).toContain(asked);
  const harnessed = sample.replace(asked, JSON.stringify(wrapped).slice(1, -1));
  const plain = parseRollout(sample), shown = parseRollout(harnessed), whole = parseRollout(harnessed, { fullPrompt: true });

  expect(withoutHarness(wrapped)).toBe("## Mission: Live Botanical Authoring Rehearsal\n\nYou are connected to a **live** Studio through the `telperion` MCP server.\n\n" +
    "Author three species from their dossiers.\n\n## Final Report\nReturn a concise report.");
  expect(withoutHarness(asked)).toBe(asked);
  const opening = toBlocks(shown.events).find(block => block.cls === "b user").html;
  expect(opening).toContain("Mission: Live Botanical Authoring Rehearsal\nYou are connected to a live Studio through the telperion MCP server.\n… +3 lines");
  expect(opening).not.toMatch(/operator|selected provider|MergeFoundry|How to Work|Viewers|chart-1|##/);
  expect(toBlocks(whole.events).find(block => block.cls === "b user").html).toMatch(/Set by the operator[\s\S]*How to Work[\s\S]*\[\/MergeFoundry visual replies\]/);
  // A prompt with nothing wrapped round it is shown as it was.
  expect(toBlocks(plain.events).find(block => block.cls === "b user").html).toContain(asked);

  // Thinking, dossier reads, MCP calls, critiques and the publish banner are untouched either way.
  const rest = rollout => rollout.events.filter(event => event.kind !== "user");
  expect(rest(shown)).toEqual(rest(plain));
  expect(rest(whole)).toEqual(rest(plain));
  const drawn = rollout => toBlocks(rollout.events).filter(block => block.cls !== "b user");
  expect(drawn(shown)).toEqual(drawn(plain));
  expect(rest(plain).map(event => event.kind)).toEqual(["thinking", "shell", "mcp", "say", "mcp", "mcp", "say", "mcp", "mcp", "mcp", "say"]);
  expect(JSON.stringify(drawn(shown))).toMatch(/dossier comes first[\s\S]*river-birch\.md[\s\S]*River birch/);
  expect(compositeOptions(["--rollout", "r", "--browser", "b", "--session", "s", "--out", "o", "--show-full-prompt"]).fullPrompt).toBe(true);
});

it("keeps the whole of a prompt's first paragraph, however the harness abuts it", () => {
  const said = text => {
    const line = JSON.stringify({ timestamp: new Date(base).toISOString(), type: "event_msg",
      payload: { type: "item_completed", started_at_ms: base, item: { type: "UserMessage", content: [{ type: "text", text }] } } });
    return toBlocks(parseRollout(line).events).map(block => block.html);
  };
  // No blank line between the routing line and the prompt; a paragraph wrapped over three lines.
  const [opening] = said("Set by the operator's request: this runs on Main Codex.\n## Mission\nAuthor three species\nfrom their dossiers\nin live Studio.\n\nPublish each.");
  expect(opening).toContain("Mission\nAuthor three species\nfrom their dossiers\nin live Studio.\n… +1 lines");
  expect(said("Fit a hazel\nfrom its dossier.")[0]).toContain("Fit a hazel\nfrom its dossier.</div>");
  expect(said("# Only a heading")[0]).toContain("Only a heading</div>");
  // A message that is nothing but the harness's shows nothing.
  expect(said("[MergeFoundry visual replies]\nUse a visual.\n[/MergeFoundry visual replies]")).toEqual([]);
});
