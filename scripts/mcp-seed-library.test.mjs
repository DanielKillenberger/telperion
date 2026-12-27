import { expect, it, vi } from "vitest";
import { readFileSync } from "node:fs";
import saved from "../tests/fixtures/library-50684d316464c391.json" with { type: "json" };
import { TreeEngine } from "../src/browser/core.ts";
import { data, family, image, local } from "../tests/fixtures/library-env.ts";
import { CATALOGUE } from "../src/browser/presets.generated.ts";
import { validateFamily } from "../library/schema.ts";
import { entry, parse, parseValues, reset, seed, synthetic } from "./mcp-seed-library.mjs";

const options = parse([]);
const engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm"));
const open = tree => engine.open(tree);
// The fixture answers `/api/…` paths; the script asks whole URLs.
const through = call => (url, init) => call(new URL(url).pathname.slice(5) + new URL(url).search, init);
const batch = { LOCAL_DEV: "true", TELPERION_LOCAL_BATCH_PUBLISH: "1" };

it("reads its options and refuses the ones that could do harm", () => {
  expect(parse(["a.json", "dir", "--delay-ms", "120", "--synthetic", "500", "--url", "http://127.0.0.1:8788"]))
    .toMatchObject({ paths: ["a.json", "dir"], delayMs: 120, synthetic: 500, local: true, reset: false });
  expect(parse(["--reset-local", "--include-official"])).toMatchObject({ reset: true, official: true });
  for (const [argv, said] of [
    [["--delay-ms", "-5"], "whole number"], [["--delay-ms", "1.5"], "whole number"], [["--delay-ms"], "needs a value"],
    [["--delay-ms", "60001"], "0 to 60000"], [["--synthetic", "many"], "whole number"], [["--frobnicate"], "Unknown option"],
    [["--url", "file:///etc"], "http(s)"], [["--base", "elm"], "Unknown --base"], [["--include-official"], "goes with"],
    [["--reset-local", "--url", "https://telperion.killenberger.com"], "only empties a Library on localhost"],
    [["--reset-local", "--url", "http://localhost.example.org"], "only empties a Library on localhost"],
  ]) expect(() => parse(argv), argv.join(" ")).toThrow(said);
});

it("reads a preset's value file, a bare family, a submission and a Library row as the same submission", () => {
  const birch = CATALOGUE.find(tree => tree.id === "silver-birch");
  const text = readFileSync("crates/telperion-core/presets/silver-birch.values", "utf8");
  const rows = text.split("\n").filter(line => /^\//.test(line)).length;
  expect(rows).toBeGreaterThan(20);
  const over = parseValues(text, CATALOGUE.find(tree => tree.id === "ordinary").family);
  expect(over.skeleton.twigs.twig.diameter).toBe(0.003);
  expect(over.traits.form.twigDroopHi).toBe(birch.family.traits.form.twigDroopHi);
  expect(() => parseValues("/traits/form/noSuchRow = 1", family)).toThrow('line 1: expected "/row = value"');
  expect(() => parseValues("# fine\n/age = old", family)).toThrow("line 2");

  const bare = entry("runs/weeping_ash-7.json", JSON.stringify(birch.family), options, open);
  expect(bare).toMatchObject({ common_name: "Weeping ash 7", author: "Telperion", licence: undefined, family: birch.family,
    seed: birch.family.skeleton.seed, age: birch.family.age });
  expect(entry("x.json", JSON.stringify(data), options, open)).toMatchObject({ common_name: "Copper oak", author: "@alba", provenance: data.provenance });
  const row = { common_name: "Row oak", scientific_name: "Quercus", author: "@row", licence: "CC BY 4.0", summary: "s",
    tags_json: '["oak"]', family_json: family, provenance_json: data.provenance, params_revision: "retired" };
  expect(entry("x.json", JSON.stringify(row), options, open)).toMatchObject({ common_name: "Row oak", licence: "CC BY 4.0", tags: ["oak"], family,
    params_revision: data.params_revision, provenance: data.provenance });
  expect(entry("birch.values", text, { ...options, author: "ada" }, open)).toMatchObject({ common_name: "Birch", author: "ada" });
});

it.each([8, 50, 500])("makes %i synthetic species the Library admits, the same every time", count => {
  const species = synthetic(count);
  expect(species).toHaveLength(count);
  expect(new Set(species.map(tree => tree.common_name)).size).toBe(count);
  for (const tree of species) {
    validateFamily(tree.family);
    expect(tree.seed).toBe(tree.family.skeleton.seed);
    expect(tree.common_name.length).toBeLessThanOrEqual(80);
  }
  expect(synthetic(count)).toEqual(species);
  expect(synthetic(3)).toEqual(species.slice(0, 3));
});

it("publishes a paced batch past the rate limit only where the server allows it", async () => {
  const { call, sql } = local(batch);
  const waits = [], lines = [];
  const species = synthetic(12).map(tree => ({ tree, image }));
  const run = { send: through(call), sleep: async ms => { waits.push(ms); }, log: line => lines.push(JSON.parse(line)) };
  expect(await seed(species, { url: "http://localhost:8788", delayMs: 150 }, run)).toEqual({ published: 12, refused: 0 });
  expect(waits).toEqual(Array(11).fill(150));
  expect(lines.map(line => line.n)).toEqual(Array.from({ length: 12 }, (_, i) => i + 1));
  expect(lines.every(line => /^[0-9a-f-]{36}$/.test(line.id))).toBe(true);
  expect(sql.prepare("SELECT count(*) AS n FROM trees WHERE status='published'").get()).toEqual({ n: 12 });

  // Without the flag the same batch meets the public limit, and the run stops there.
  const limited = local();
  await expect(seed(species, { url: "http://localhost:8788", delayMs: 0 }, { ...run, send: through(limited.call) }))
    .rejects.toThrow(/Publishing stopped at .* \(429\): Publish limit reached\. Start the local Library/);
  expect(limited.sql.prepare("SELECT count(*) AS n FROM trees").get()).toEqual({ n: 5 });
  // A wrong token is refused before the first tree, a right one publishes them all.
  await expect(seed(species, { url: "http://localhost:8788", delayMs: 0, token: "guess" }, { ...run, send: through(limited.call) }))
    .rejects.toThrow("(401): Unauthorized");
  expect(await seed(species, { url: "http://localhost:8788", delayMs: 0, token: "test-admin" }, { ...run, send: through(limited.call) }))
    .toEqual({ published: 12, refused: 0 });
});

it("draws a missing portrait once, keeps it, and passes over a tree the Library refuses", async () => {
  const { call } = local(batch);
  const kept = [], lines = [];
  const draw = vi.fn(async () => ({ image, buildMs: 42 }));
  const [good, stale, unbuildable] = synthetic(3);
  stale.family = { ...stale.family, retiredRow: 1 };
  const species = [
    { tree: good, save: async bytes => { kept.push(bytes); } },
    { tree: stale, image },
    { tree: unbuildable, save: async () => { throw Error("never reached"); } },
    { tree: synthetic(4)[3], image: Buffer.alloc(61441) },
  ];
  draw.mockImplementationOnce(async () => ({ image, buildMs: 42 })).mockRejectedValueOnce(Error("generator refused"));
  const counts = await seed(species, { url: "http://localhost:8788", delayMs: 0 },
    { send: through(call), draw, log: line => lines.push(JSON.parse(line)) });
  expect(counts).toEqual({ published: 1, refused: 3 });
  expect(kept).toEqual([image]);
  expect(good.metrics).toEqual({ buildMs: 42 });
  expect(lines.map(line => line.refused)).toEqual([undefined, "Unknown or retired parameter /retiredRow",
    "No portrait: generator refused", "Picture exceeds 60 KiB"]);
});

it("publishes a tree of an earlier release as today's", async () => {
  const { call, sql } = local(batch);
  const older = saved.rosemary, tree = entry("rosemary.json", JSON.stringify({ family: older }), options, open);
  expect(await seed([{ tree, image }], { url: "http://localhost:8788", delayMs: 0 },
    { send: through(call), log: () => {} })).toEqual({ published: 1, refused: 0 });
  expect(JSON.parse(sql.prepare("SELECT family_json FROM trees").get().family_json)).toEqual(engine.open(older));
  const release = JSON.parse(readFileSync("tests/fixtures/saved-0.6.2.json", "utf8"));
  for (const [wrong, why] of [[{ schema_revision: 2 }, "newer Telperion"], [{ seed: 43 }, '"seed" is 43'], [{ age: 41 }, '"age" is 41']])
    expect(() => entry("cherry.json", JSON.stringify({ ...release, ...wrong }), options, open)).toThrow(why);
});

it("resets a local Library and reports a refusal in the server's words", async () => {
  const { call, post, sql } = local(batch);
  await post(); await post();
  expect(await reset({ url: "http://localhost:8788", official: false }, through(call))).toBe(2);
  expect(sql.prepare("SELECT count(*) AS n FROM trees").get()).toEqual({ n: 0 });
  const closed = local();
  await expect(reset({ url: "http://localhost:8788" }, through(closed.call))).rejects.toThrow("Reset refused (401): Unauthorized");
  expect(await reset({ url: "http://localhost:8788", token: "test-admin" }, through(closed.call))).toBe(0);
});
