import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { expect, it } from "vitest";

const handler = fileURLToPath(new URL("./gift-turn-handler.mjs", import.meta.url));
const setup = fileURLToPath(new URL("./gift-platform-setup.mjs", import.meta.url));

function run(script, input = "") {
  const cwd = mkdtempSync(join(tmpdir(), "gift-runner-"));
  try {
    const result = spawnSync(process.execPath, [script], {
      cwd, env: { HOME: cwd, PATH: process.env.PATH, NODE_ENV: "production", GIFT_DESIGNER_MODE: "offline" },
      encoding: "utf8", input,
    });
    // Never include the setup output in an assertion or error report.
    expect(result.status).toBe(0);
    expect(result.stderr.length).toBe(0);
    expect(readdirSync(cwd)).toEqual([]);
    return result.stdout;
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
}

function credentials() {
  const output = run(setup);
  const partner = /^CHNL_PLATFORM_TOKEN=(pk_[\w-]{43})$/m.exec(output)?.[1];
  const runner = /^RUNNER_TOKEN=(rt_[\w-]{43})$/m.exec(output)?.[1];
  const config = /^DESKS_CONFIG_JSON='(.+)'$/m.exec(output)?.[1];
  if (!partner || !runner || !config) throw Error("Missing gift setup assignment");
  expect(output.split(partner).length === 2 && output.split(runner).length === 2).toBe(true);
  const desk = "desk_telperion_gift";
  expect(output.includes(`CHNL_PLATFORM_DESK=${desk}\n`)).toBe(true);
  for (const cli of ["chnl-desk-runner", "packages/runner/dist/cli.js"]) {
    expect(output.split("\n").some(line => line.includes(cli)
      && line.includes(`--harness-cmd 'node ${handler.replaceAll("'", "'\\''")}'`))).toBe(true);
  }
  const digest = token => createHash("sha256").update(token).digest("hex");
  const hashes = [digest(partner), digest(runner)];
  // Guard JSON parsing too, since parse errors can quote the offending input.
  let desks;
  try { desks = JSON.parse(config); } catch { throw Error("Invalid desk JSON"); }
  expect(isDeepStrictEqual(desks, [{
    desk,
    credentials: { partner_caller_hashes: [hashes[0]], runner_hashes: [hashes[1]] },
    peer_join_timeout_sec: 600,
    session_ttl_sec: 1800,
  }])).toBe(true);
  return hashes;
}

it("creates fresh partner and runner tokens, placing only their full digests on the desk", () => {
  expect(new Set([...credentials(), ...credentials()]).size).toBe(4);
});

const request = {
  type: "gift_design_request", requestId: "first",
  species: null, age: null, seed: 42, rows: [],
  words: "old, wide maple with red leaves and white bark",
};
const done = { type: "gift_session_done" };

function turn(...batch) {
  return JSON.parse(run(handler, JSON.stringify({
    history: [JSON.stringify(done)],
    incoming_messages: batch.map(value => ({ text: typeof value === "string" ? value : JSON.stringify(value) })),
  })));
}

it("returns one JSON text update for the latest design request in the isolated runner", () => {
  const decision = turn({ ...request, requestId: "old" }, request, "unrelated");
  expect(decision.finish).toBeUndefined();
  const update = JSON.parse(decision.reply);
  expect(update).toMatchObject({
    type: "gift_design_update", requestId: "first", species: "japanese-maple", age: 58,
    reply: expect.stringMatching(/maple/), clue: expect.stringMatching(/maple/),
  });
  expect(update.rows).toEqual(expect.arrayContaining([
    { path: "/material/leafFrontRed", value: 0.34 },
    { path: "/material/barkRed", value: 0.72 },
    { path: "/traits/form/lateralAngleTarget", value: expect.any(Number) },
  ]));
});

it("keeps designing when a peer omits the seed or sends a seed outside u32", () => {
  for (const seed of [undefined, -1, 0x100000000]) {
    const update = JSON.parse(turn({ ...request, species: "silver-birch", seed }).reply);
    expect(update.type).toBe("gift_design_update");
  }
});

it("nudges the current species within the server's design windows", () => {
  const update = JSON.parse(turn({
    ...request, words: "Noch breiter, rosa, anderes Exemplar", age: 31, species: "silver-birch",
    rows: [{ path: "/traits/form/lateralAngleTarget", value: 1.4, window: [0, 3] }],
  }).reply);
  expect(update).toMatchObject({ species: "silver-birch", age: 31, newSpecimen: true });
  expect(update.rows).toEqual(expect.arrayContaining([
    { path: "/bloom/flowering", value: 0.7 },
    { path: "/traits/form/lateralAngleTarget", value: 1.5 },
  ]));
});

it("finishes only on the structured planting signal", () => {
  expect(turn("gift_session_done", "{", { type: "other" })).toEqual({});
  expect(turn(request, done)).toEqual({
    finish: { outcome: "resolved", symptom: "gift_planted", summary: expect.stringMatching(/planted/) },
  });
});

const mcp = { url: "https://telperion.killenberger.com/mcp", sessionCode: "ABCD-1234" };
const final = { type: "gift_design_update", requestId: "first", species: "silver-birch",
  age: 30, rows: [{ path: "/surface/cambialFluting", value: 0.5 }], newSpecimen: false,
  reply: " A birch. ", clue: "Look for silver." };

function visual(connection = mcp, update = final, flags = [], extra = {}) {
  const dir = mkdtempSync(join(tmpdir(), "gift-test-"));
  try {
    const bin = join(dir, "stub"), report = join(dir, "report");
    writeFileSync(bin, `#!/usr/bin/env node
      const fs = require("node:fs"), args = process.argv.slice(2);
      const file = key => args[args.indexOf(key) + 1];
      fs.writeFileSync(${JSON.stringify(report)}, JSON.stringify({
        args, env: Object.keys(process.env), home: process.env.CODEX_HOME, isolated: process.env.HOME,
        cwd: process.cwd(), files: fs.readdirSync("."), prompt: fs.readFileSync(0, "utf8"),
        schema: JSON.parse(fs.readFileSync(file("--output-schema"), "utf8")),
      }));
      console.error("private diagnostic");
      fs.writeFileSync(file("--output-last-message"), JSON.stringify(${JSON.stringify(update)}));
    `, { mode: 0o700 });
    const message = { ...request, mcp: connection, model: "peer-model", codexHome: "peer-home" };
    const input = JSON.stringify({
      incoming_messages: [{ text: JSON.stringify(message) }],
      history: [JSON.stringify({ ...request, requestId: "old", words: "earlier wish", mcp: { sessionCode: "HIDE-ME00" } }),
        "unstructured secret", JSON.stringify(message)],
    });
    const result = spawnSync(process.execPath, [handler, ...flags], {
      cwd: dir, input, encoding: "utf8",
      env: { PATH: process.env.PATH, GIFT_CODEX_BIN: bin, RUNNER_TOKEN: "private", ADMIN_TOKEN: "private",
        CHNL_PLATFORM_TOKEN: "private", GIFT_CODEX_HOME: "/dedicated", ...extra },
    });
    expect(result.stderr).toBe(result.status ? "Could not process gift turn.\n" : "");
    if (result.status) expect(result.stdout).toBe("");
    const called = existsSync(report) ? JSON.parse(readFileSync(report, "utf8")) : null;
    if (called) expect(existsSync(called.cwd)).toBe(false);
    return { called, status: result.status, output: result.stdout };
  } finally { rmSync(dir, { recursive: true, force: true }); }
}

it("runs only the configured Codex in an empty directory with bounded conversation context", () => {
  const { called, output } = visual();
  expect(JSON.parse(JSON.parse(output).reply)).toEqual({ ...final, reply: "A birch." });
  expect(called.files).toEqual([]);
  expect(called.env.sort()).toEqual(["CODEX_HOME", "HOME", "PATH"]);
  expect(called.cwd).toBe(join(called.isolated, "work"));
  expect(called.home).toBe("/dedicated");
  expect(called.args.slice(0, 7)).toEqual(["exec", "--model", "gpt-6.3-astra", "--sandbox", "read-only",
    "--ephemeral", "--skip-git-repo-check"]);
  expect(called.args).toContain('mcp_servers.telperion.url="' + mcp.url + '"');
  expect(called.schema.additionalProperties).toBe(false);
  expect(called.schema.required.sort()).toEqual(Object.keys(final).sort());
  for (const item of [mcp.sessionCode, request.words, "earlier wish", "capture_view"]) expect(called.prompt).toContain(item);
  expect(called.prompt).not.toMatch(/HIDE-ME00|unstructured secret/);
});

it("rejects untrusted endpoints and codes before spawning and checks the final JSON", () => {
  for (const url of ["http://localhost:8787/mcp", "https://user@telperion.killenberger.com/mcp",
    "https://other.example/mcp", mcp.url + "?x", mcp.url + "#", mcp.url + "/../mcp",
    mcp.url + '"\nother="x', "--model", mcp.url + "\u0000"]) {
    expect(visual({ ...mcp, url })).toMatchObject({ status: 1, called: null });
  }
  for (const sessionCode of ["abcd-1234", "ABCD-1234\n", "ABCD-123", "--model", null])
    expect(visual({ ...mcp, sessionCode })).toMatchObject({ status: 1, called: null });
  for (const wrong of [{ age: 90 }, { requestId: "other" }, { clue: mcp.sessionCode }, { reply: "ABCD-I234" },
    { rows: [{ path: "/traits/wood/rhoDry", value: 400 }] }])
    expect(visual(mcp, { ...final, ...wrong }).status).toBe(1);
});

it("supports dedicated runner flags and explicitly allowed endpoints", () => {
  const local = { ...mcp, url: "http://127.0.0.1:8787/mcp" };
  const { called } = visual(local, final, ["--allow-local-mcp", "--codex-home", "/runner", "--model", "chosen"]);
  expect(called.home).toBe("/runner");
  expect(called.args[2]).toBe("chosen");
  const url = "https://relay.example/mcp";
  expect(visual({ ...mcp, url }, final, [], { GIFT_ALLOWED_MCP_URLS: url }).status).toBe(0);
  expect(visual(mcp, final, ["--offline"])).toMatchObject({ called: null, status: 0 });
});
