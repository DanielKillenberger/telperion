import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtempSync, readdirSync, rmSync } from "node:fs";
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
      cwd, env: { HOME: cwd, PATH: process.env.PATH, NODE_ENV: "production" },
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
