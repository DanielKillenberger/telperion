import { execFileSync } from "node:child_process";
import { afterEach, expect, it, vi } from "vitest";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { LibraryCard } from "../apps/studio/Library";
import { build } from "vite";
import { onRequest } from "../functions/api/[[path]]";
import { CATALOGUE } from "../src/browser/presets.generated";
import { PRESETS, presetById } from "../src/browser/presets";
import { presetToParams } from "@telperion/render/family";
import { CORE_VERSION, PARAMETERS_REVISION } from "../src/browser/parameters.generated";
import { fromRecipe, libraryTree, recipe } from "../apps/studio/trees";
import { submission, validateFamily } from "../library/schema";
import { applyPatch, branch } from "../apps/studio/fit/tools";
import { OPENING_PARAMS } from "@telperion/render/params";
import { sameSecret } from "../library/publish";
import { FIND, mark } from "../library/claim";
import { data, family, image, local } from "./fixtures/library-env";

afterEach(() => { vi.restoreAllMocks(); vi.unstubAllGlobals(); });

it("publishes a Fit step's sourced rows as the tree's row citations", () => {
  const source = "Niklas 1992, table 2.1";
  const patched = applyPatch(OPENING_PARAMS, { "/traits/wood/rhoDry": 600 }, source);
  const step = branch([branch([], 0, OPENING_PARAMS, "start")], 0, patched.params, "Fit", patched.rows);
  const tree = submission({ ...data, provenance: { ...data.provenance, citations: step.rows } });
  expect(tree.provenance.citations).toEqual({ "/traits/wood/rhoDry": source });
});

it("seeds all compiled families twice without duplicates", async () => {
  const { sql, call } = local();
  const seed = execFileSync(process.execPath, ["scripts/library-seed.mjs"], { encoding: "utf8" });
  sql.exec(seed + seed);
  const official = (await (await call("trees?tier=official")).json()).cards;
  expect(official.map((card: { id: string }) => card.id).sort()).toEqual(PRESETS.map(p => p.id).sort());
  // A Library seeded before Ordinary left the lists holds its row; seeding again retires it.
  const older = seed.split("\n").find(line => line.startsWith("INSERT INTO trees VALUES ('oregon-white-oak','oregon-white-oak'"))!
    .replace("('oregon-white-oak','oregon-white-oak'", "('ordinary','ordinary'");
  sql.exec(older);
  expect((await (await call("trees/summary")).json()).total).toBe(PRESETS.length + 1);
  sql.exec(seed);
  expect((await (await call("trees/summary")).json()).total).toBe(PRESETS.length);
  expect((await call("trees/ordinary")).status).toBe(404);
  for (const entry of CATALOGUE) validateFamily(entry.family);
  expect((await call("admin/trees/oregon-white-oak", { method: "DELETE", headers: { Authorization: "Bearer test-admin" } })).status).toBe(404);
});

it("refuses a submission's retired fluting rows by their replacements", () => {
  for (const [row, replacement] of [["lobes", "cambialFluting"], ["lobeDepth", "cambialFluting"], ["twistRate", "spiralGrain"]])
    expect(() => validateFamily({ ...family, surface: { ...family.surface, [row]: 1 } })).toThrow(replacement);
});

it("adds every tree under one licence, refuses another, and leaves what is stored as it is", async () => {
  const { post, call, sql } = local({ TELPERION_LOCAL_BATCH_PUBLISH: "1" });
  const { licence: _, ...unsaid } = data;
  for (const tree of [unsaid, { ...data, licence: "CC0 1.0" }, { ...data, licence: "CC0" }, { ...unsaid, tags: [FIND] }]) {
    const response = await post(tree);
    expect(response.status).toBe(201);
    expect(await (await call("trees/" + (await response.json()).id)).json()).toMatchObject({ licence: "CC0 1.0", author: "@alba" });
  }
  for (const licence of ["CC BY 4.0", "CC BY-SA 4.0", "MIT", 7, null, ["CC0"], { toString: null }]) {
    const response = await post({ ...data, licence });
    expect(response.status).toBe(400);
    expect((await response.json()).error).toBe("Every tree added to the library is free for anyone to use (CC0 1.0), so it cannot have another licence");
  }
  expect(sql.prepare("SELECT count(*) AS n FROM trees").get()).toEqual({ n: 4 });
  // One that came before keeps what its maker chose.
  sql.exec("UPDATE trees SET licence='CC BY 4.0'");
  const { id } = sql.prepare("SELECT id FROM trees LIMIT 1").get() as { id: string };
  expect(await (await call("trees/" + id)).json()).toMatchObject({ licence: "CC BY 4.0" });
});

it("publishes instantly, pages cards, serves one immutable thumbnail and moderates", async () => {
  const { post, call, objects } = local();
  const response = await post();
  expect(response.status).toBe(201);
  const { id, url } = await response.json();
  expect(url).toBe("/?tree=" + id);
  const tree = await (await call("trees/" + id)).json();
  expect(tree).toMatchObject({ family_json: family, status: "published", provenance_json: data.provenance });
  await post();
  const path = "trees?q=quercus&tier=community&tag=oak&limit=1";
  const first = await (await call(path)).json();
  expect(first.cards).toHaveLength(1);
  expect(first.cards[0]).not.toHaveProperty("family_json");
  const second = await (await call(path + "&cursor=" + first.cursor)).json();
  expect(second.cards[0].id).not.toBe(first.cards[0].id);
  expect(second.cursor).toBeNull();
  const thumb = await call("thumbs/" + tree.thumb_key);
  expect(thumb.headers.get("Cache-Control")).toBe("public, max-age=31536000, immutable");
  expect(thumb.headers.get("Content-Type")).toBe("image/webp");
  expect(thumb.headers.get("X-Content-Type-Options")).toBe("nosniff");
  expect(thumb.headers.get("Content-Security-Policy")).toBe("default-src 'none'; sandbox");
  expect(Buffer.from(await thumb.arrayBuffer())).toEqual(image);
  const remove = "admin/trees/" + id;
  expect((await call(remove, { method: "DELETE" })).status).toBe(401);
  expect((await call(remove, { method: "DELETE", headers: { Authorization: "Bearer test-admin" } })).status).toBe(204);
  expect(objects.has(tree.thumb_key)).toBe(false);
  expect((await call("trees/" + id)).status).toBe(404);
});

it.each([["age", -1], ["age", 1.2], ["age", "5"], ["growth", {}], ["unknown", true], ["skeleton/seed", 3]])
("names invalid /%s", async (key, value) => {
  const response = await local().post({ ...data, family: { ...family, [key]: value } });
  expect(response.status).toBe(400);
  expect((await response.json()).error).toContain("/" + key);
});

it("bounds both byte streams and checks the frame and dimensions", async () => {
  const { post } = local();
  expect((await post({ ...data, summary: "é".repeat(16384) })).status).toBe(413);
  expect((await post(data, Buffer.alloc(61441))).status).toBe(413);
  expect((await post(data, Buffer.alloc(50))).status).toBe(400);
  const wide = Buffer.from(image);
  wide.writeUInt16LE(513, 26);
  expect((await post(data, wide)).status).toBe(400);
});

it("fails closed outside local dev and verifies Turnstile before charging storage", async () => {
  expect((await local({ LOCAL_DEV: undefined }).post()).status).toBe(503);
  const { post, objects } = local({ TURNSTILE_SECRET: "fake" });
  const verify = vi.fn().mockResolvedValueOnce(Response.json({ success: false }))
    .mockResolvedValueOnce(Response.json({ success: true, hostname: "localhost" }));
  vi.stubGlobal("fetch", verify);
  const headers = { "X-Turnstile-Token": "test" };
  expect((await post(data, image, headers)).status).toBe(403);
  expect(objects.size).toBe(0);
  expect((await post(data, image, headers)).status).toBe(201);
});

it("enforces both sliding windows across simultaneous writes, pruning on expiry", async () => {
  const { post, sql } = local();
  const clock = vi.spyOn(Date, "now");
  for (let i = 0; i < 4; i++) {
    clock.mockReturnValue(i * 3600000);
    const responses = await Promise.all(Array.from({ length: 6 }, () => post()));
    expect(responses.filter(r => r.status === 201)).toHaveLength(5);
    expect(responses.find(r => r.status === 429)?.headers.get("Retry-After")).toBe(String(i === 3 ? 75600 : 3600));
  }
  clock.mockReturnValue(86400000);
  expect((await post()).status).toBe(201);
  expect(sql.prepare("SELECT min(window_start),ip_hash FROM rate_limits").get())
    .toMatchObject({ "min(window_start)": 3600000, ip_hash: expect.stringMatching(/^[0-9a-f]{64}$/) });
});

const bearer = { Authorization: "Bearer test-admin" };
const turnstile = { LOCAL_DEV: undefined, TURNSTILE_SECRET: "fake", IP_SALT: "salt" };

it("lets the admin token publish past Turnstile and both rate windows, and nobody else", async () => {
  const { post, sql } = local(turnstile);
  const verify = vi.fn(async () => Response.json({ success: false }));
  vi.stubGlobal("fetch", verify);
  for (let i = 0; i < 25; i++) expect((await post(data, image, bearer)).status).toBe(201);
  expect(verify).not.toHaveBeenCalled();
  expect(sql.prepare("SELECT count(*) AS n FROM rate_limits").get()).toEqual({ n: 0 });
  // Every other bearer is refused before Turnstile is asked, and stores nothing.
  for (const Authorization of ["Bearer test-admi", "Bearer test-admin1", "Bearer ", "bearer test-admin", "test-admin",
    "Bearer test-admin, Bearer x", "Basic dGVzdC1hZG1pbg==", ""]) {
    expect((await post(data, image, { Authorization })).status, Authorization).toBe(401);
  }
  // No bearer at all is the public path: Turnstile still decides.
  const cf = { "CF-Connecting-IP": "203.0.113.7" };
  expect((await post(data, image, cf)).status).toBe(403);
  expect((await post(data, image, { ...cf, "X-Turnstile-Token": "forged" })).status).toBe(403);
  expect(verify).toHaveBeenCalledTimes(1);
  expect(sql.prepare("SELECT count(*) AS n FROM trees").get()).toEqual({ n: 25 });
});

it("refuses every bearer when no admin token is configured", async () => {
  for (const ADMIN_TOKEN of [undefined, ""]) {
    const { post, call } = local({ ADMIN_TOKEN });
    for (const Authorization of ["Bearer ", "Bearer undefined", "Bearer test-admin"]) {
      expect((await post(data, image, { Authorization })).status).toBe(401);
      expect((await call("admin/trees", { method: "DELETE", headers: { Authorization } })).status).toBe(401);
    }
  }
});

it("holds a missing or wrong bearer to the public rate limits", async () => {
  const { post } = local();
  for (let i = 0; i < 5; i++) expect((await post()).status).toBe(201);
  expect((await post()).status).toBe(429);
  expect((await post(data, image, { Authorization: "Bearer wrong" })).status).toBe(401);
  expect((await post(data, image, bearer)).status).toBe(201);
  expect((await post()).status).toBe(429);
});

it("compares the bearer by digest, never by the strings themselves", async () => {
  const digest = vi.spyOn(crypto.subtle, "digest");
  expect(await sameSecret("Bearer test-admin", "Bearer test-admin")).toBe(true);
  for (const wrong of ["", "B", "Bearer test-admiN", "Bearer test-admin\0", "x".repeat(4096)])
    expect(await sameSecret(wrong, "Bearer test-admin")).toBe(false);
  // Two fixed-width digests per comparison, whatever the lengths.
  expect(digest).toHaveBeenCalledTimes(12);
  expect(digest.mock.calls.every(([algorithm]) => algorithm === "SHA-256")).toBe(true);
  digest.mockClear();
  await local(turnstile).post(data, image, { Authorization: "Bearer nope" });
  expect(digest).toHaveBeenCalledTimes(2);
});

it("honours the local batch flag on a loopback dev host only", async () => {
  const flag = { TELPERION_LOCAL_BATCH_PUBLISH: "1" };
  const batch = local(flag);
  for (let i = 0; i < 25; i++) expect((await batch.post()).status).toBe(201);
  expect(batch.sql.prepare("SELECT count(*) AS n FROM rate_limits").get()).toEqual({ n: 0 });
  // Anything but the exact value, or a host that is not local development, changes nothing.
  for (const options of [{ TELPERION_LOCAL_BATCH_PUBLISH: "true" }, { TELPERION_LOCAL_BATCH_PUBLISH: "0" },
    { TELPERION_LOCAL_BATCH_PUBLISH: "" }]) {
    const { post } = local(options);
    for (let i = 0; i < 5; i++) expect((await post()).status).toBe(201);
    expect((await post()).status).toBe(429);
  }
  expect((await local({ ...flag, LOCAL_DEV: undefined }).post()).status).toBe(503);
  expect((await local({ ...flag, LOCAL_DEV: "false" }).post()).status).toBe(503);
  for (const origin of ["https://telperion.killenberger.com", "http://localhost.evil.example", "http://127.0.0.1.nip.io",
    "http://192.168.1.4:8788"]) {
    // A production host with the flag set by mistake, with and without a spoofed Host header.
    const { env, sql } = local({ ...flag, LOCAL_DEV: "true", TURNSTILE_SECRET: "fake", IP_SALT: "salt" });
    vi.stubGlobal("fetch", vi.fn(async () => Response.json({ success: false })));
    const json = Buffer.from(JSON.stringify(data));
    for (const Host of [undefined, "localhost"]) {
      const response = await onRequest({ env, request: new Request(origin + "/api/trees", { method: "POST",
        body: Buffer.concat([json, image]), headers: { "X-Tree-Bytes": String(json.length),
          "CF-Connecting-IP": "203.0.113.7", "X-Turnstile-Token": "t", ...(Host && { Host }) } }) });
      expect(response.status, origin).toBe(403);
    }
    expect((await onRequest({ env, request: new Request(origin + "/api/admin/trees", { method: "DELETE", headers: bearer }) })).status).toBe(403);
    expect(sql.prepare("SELECT count(*) AS n FROM trees").get()).toEqual({ n: 0 });
  }
});

it.each([["admin", {}, bearer], ["local batch", { TELPERION_LOCAL_BATCH_PUBLISH: "1" }, {}]])
("still validates, bounds and caps a trusted %s publish", async (_, options, headers) => {
  const { post, objects } = local({ MAX_COMMUNITY_TREES: "2", ...options });
  const refused = async (input: unknown, photo = image) => (await post(input, photo, headers)).status;
  expect(await refused({ ...data, family: { ...family, unknown: true } })).toBe(400);
  expect(await refused({ ...data, family: { ...family, age: -1 } })).toBe(400);
  expect(await refused({ ...data, params_revision: "retired" })).toBe(400);
  expect(await refused({ ...data, core_version: "0.0.0" })).toBe(400);
  expect(await refused({ ...data, seed: family.skeleton.seed + 1 })).toBe(400);
  expect(await refused({ ...data, common_name: "" })).toBe(400);
  expect(await refused({ ...data, summary: "é".repeat(16384) })).toBe(413);
  expect(await refused(data, Buffer.alloc(61441))).toBe(413);
  expect(await refused(data, Buffer.alloc(50))).toBe(400);
  expect(objects.size).toBe(0);
  expect((await Promise.all([0, 1, 2].map(() => post(data, image, headers)))).map(r => r.status).sort()).toEqual([201, 201, 503]);
  expect(objects.size).toBe(2);
});

it("summarises the Library in one query and serves only what is newer", async () => {
  const { post, call, sql } = local({ TELPERION_LOCAL_BATCH_PUBLISH: "1" });
  const summary = async () => (await call("trees/summary")).json();
  expect(await summary()).toEqual({ total: 0, latestCreatedAt: null, finds: 0, revision: "0+0:" });
  const clock = vi.spyOn(Date, "now");
  for (let i = 1; i <= 60; i++) { clock.mockReturnValue(i * 1000); await post({ ...data, common_name: "Tree " + i }); }
  expect(await summary()).toEqual({ total: 60, latestCreatedAt: 60000, finds: 0, revision: "60+0:60000" });
  expect((await call("trees/summary")).headers.get("Cache-Control")).toBe("no-store");
  sql.exec("UPDATE trees SET status='hidden' WHERE common_name='Tree 60'");
  expect(await summary()).toEqual({ total: 59, latestCreatedAt: 59000, finds: 0, revision: "59+0:59000" });
  const fresh = await (await call("trees?since=57000")).json();
  expect(fresh.cards.map((c: { common_name: string }) => c.common_name)).toEqual(["Tree 59", "Tree 58", "Tree 57"]);
  expect(fresh.cards[0]).not.toHaveProperty("family_json");
  const page = await (await call("trees?since=1000&limit=48&families=1")).json();
  expect(page.cards).toHaveLength(48);
  expect(page.cards[0].family_json).toEqual(family);
  const rest = await (await call("trees?since=1000&limit=48&families=1&cursor=" + page.cursor)).json();
  expect(rest.cards).toHaveLength(11);
  expect(rest.cursor).toBeNull();
  for (const bad of ["since=-1", "since=abc", "since=1e9", "since=" + "9".repeat(17)])
    expect((await call("trees?" + bad)).status).toBe(400);
});

it("keeps a claimed find off the species shelf and knows the same tree again", async () => {
  const { post, call } = local({ TELPERION_LOCAL_BATCH_PUBLISH: "1" });
  const cards = async (query: string) => (await (await call("trees" + query)).json()).cards as { id: string; tags_json?: unknown }[];
  await post();
  const forged = "find-" + "0".repeat(24);
  const find = { ...data, common_name: "Lantern", tags: ["windswept", FIND, forged, "find"] };
  const first = await post(find);
  expect(first.status).toBe(201);
  const { id } = await first.json() as { id: string };
  const own = await mark(data.family);
  // Its own mark is worked out here; the one that was sent finds nothing.
  expect((await cards("?tag=" + own)).map(card => card.id)).toEqual([id]);
  expect(await cards("?tag=" + forged)).toEqual([]);
  expect((await cards("?tag=" + FIND)).map(card => card.id)).toEqual([id]);
  expect((await cards("")).map(card => card.id)).not.toContain(id);
  expect(await cards("?q=lantern")).toEqual([]);
  expect(await (await call("trees/summary")).json()).toMatchObject({ total: 1, finds: 1 });
  // Claimed at another age or under another name, it is still that tree.
  const older = { ...find, common_name: "Mine", age: 90, family: { ...data.family, age: 90 } };
  const again = await post(older);
  expect(again.status).toBe(409);
  expect(await again.json()).toEqual({ error: "Somebody has claimed this tree", id });
  // Another seed is a sibling, and a plain tree is never asked about.
  const sibling = structuredClone(find);
  sibling.family.skeleton.seed = sibling.seed = 4242;
  expect((await post(sibling)).status).toBe(201);
  expect((await post()).status).toBe(201);
});

it("lets one of two claims made at the same moment stand", async () => {
  const { post, sql } = local({ TELPERION_LOCAL_BATCH_PUBLISH: "1" });
  const find = { ...data, tags: [FIND] };
  const both = await Promise.all([post(find), post(find)]);
  const lost = both.find(response => response.status !== 201)!;
  expect(both.filter(response => response.status === 201)).toHaveLength(1);
  // The other is told either way, whether the winner's picture was stored already or not.
  expect([409, 503]).toContain(lost.status);
  // While a claim is not published nobody has claimed the tree, and nobody else can.
  sql.exec("UPDATE trees SET status='reserved'");
  const during = await post(find);
  expect(during.status).toBe(503);
  expect((await during.json()).error).toBe("Somebody is claiming this tree at this moment");
});

it("empties a local Library for either credential and nothing else", async () => {
  const { post, call, sql, objects } = local();
  sql.exec(execFileSync(process.execPath, ["scripts/library-seed.mjs"], { encoding: "utf8" }));
  await post(); await post();
  expect((await call("admin/trees", { method: "DELETE" })).status).toBe(401);
  expect((await call("admin/trees", { method: "DELETE", headers: { Authorization: "Bearer wrong" } })).status).toBe(401);
  expect(objects.size).toBe(2);
  expect(await (await call("admin/trees", { method: "DELETE", headers: bearer })).json()).toEqual({ removed: 2 });
  expect(objects.size).toBe(0);
  expect(sql.prepare("SELECT trees,bytes FROM capacity").get()).toEqual({ trees: 0, bytes: 0 });
  expect(sql.prepare("SELECT count(*) AS n FROM rate_limits").get()).toEqual({ n: 0 });
  expect((await (await call("trees/summary")).json()).total).toBe(PRESETS.length);
  const flagged = local({ TELPERION_LOCAL_BATCH_PUBLISH: "1" });
  flagged.sql.exec(execFileSync(process.execPath, ["scripts/library-seed.mjs"], { encoding: "utf8" }));
  await flagged.post();
  expect(await (await flagged.call("admin/trees?tier=all", { method: "DELETE" })).json()).toEqual({ removed: PRESETS.length + 1 });
  expect((await (await flagged.call("trees/summary")).json()).total).toBe(0);
});

it.each([{ MAX_COMMUNITY_TREES: "1" }, { MAX_R2_BYTES: String(image.length) }])
("reserves before R2 and refuses concurrent overflow %j", async limits => {
  const { post, objects } = local(limits);
  expect((await Promise.all([post(), post()])).map(r => r.status).sort()).toEqual([201, 503]);
  expect(objects.size).toBe(1);
});

it("reclaims storage when R2 fails", async () => {
  const { post, env } = local({ MAX_COMMUNITY_TREES: "1" });
  vi.spyOn(env.THUMBS, "put").mockRejectedValueOnce(Error("offline"));
  expect((await post()).status).toBe(503);
  expect((await post()).status).toBe(201);
});

it("opens and round-trips trees published before the limb, relaxation, light and leaflet fan rows", async () => {
  const old = structuredClone(family);
  for (const path of ["lustre", "throat"]) Reflect.deleteProperty(old.supernatural.light, path);
  for (const path of [
    "apicalRelax",
    "apicalRelaxHeightM",
    "sympodialOrderDecay",
    "oppositeBranching",
    "basitony",
    "basalStoolSpread",
    "basalBudRelease",
    "basalDecumbency",
    "crownArrest",
  ]) Reflect.deleteProperty(old.traits.form, path);
  for (const path of ["flowering", "axillaryShare", "corollaFusion", "bilateralSymmetry", "lowerLipScale"]) Reflect.deleteProperty(old.bloom, path);
  Reflect.deleteProperty(old.canopy, "oppositeLeaves");
  Reflect.deleteProperty(old.canopy, "axillaryFlush");
  Reflect.deleteProperty(old.canopy, "apicalTuft");
  Reflect.deleteProperty(old.canopy, "basalShedding");
  Reflect.deleteProperty(old.canopy, "caulineStemShare");
  Reflect.deleteProperty(old.canopy, "leafSplay");
  Reflect.deleteProperty(old.traits.form, "shootOrthotropy");
  Reflect.deleteProperty(old.canopy, "branchRosette");
  for (const path of ["storageParenchyma", "storageFocus"]) Reflect.deleteProperty(old.traits.wood, path);
  for (const path of ["leafletFanSpread", "leafletFanArc", "leafletTaper", "leafletJoin", "pinnaContinuation"]) Reflect.deleteProperty(old.canopy, path);
  Reflect.deleteProperty(old.element, "scaleAppress");
  Reflect.deleteProperty(old.element, "marginRoll");
  Reflect.deleteProperty(old.material, "leafBackPubescence");
  Reflect.deleteProperty(old.canopy, "sprayFlatten");
  for (const path of ["cambialFluting", "spiralGrain"]) Reflect.deleteProperty(old.surface, path);
  // Simulate a frozen pre-retirement entry still carrying retired legacy rows.
  const legacy = old as unknown as Record<string, unknown>;
  // It stated how high its trunk was bare, not how it grew among neighbours.
  Reflect.deleteProperty(old.traits.form, "neighbourCloseness");
  Object.assign(old.traits.form, { crownClearFrac: 0 });
  legacy.shellDepth = 1;
  (legacy.radii as Record<string, unknown>).forkExponent = 2.0;
  const sk = legacy.skeleton as Record<string, unknown>;
  sk.habit = { apicalDominance: 0.5 };
  sk.envelope = { height: 24 };
  sk.growth = { maxNodes: 250000 };
  sk.attractors = 500;
  (sk.bias as Record<string, unknown>).gravitropism = 0.7;
  (sk.twigs as Record<string, unknown>).hang = 0;
  ((sk.twigs as Record<string, unknown>).twig as Record<string, unknown>).length = 0.25;
  vi.stubGlobal("fetch", async () => Response.json({ ...data, family_json: old }));
  const check = vi.fn(async value => { validateFamily(value); return { blob: new Blob(), buildMs: 0 }; });
  const { params } = await libraryTree("?tree=legacy", new AbortController().signal, check);
  const opened = structuredClone(family);
  Object.assign(opened.traits.form, { neighbourCloseness: 0, apicalRelax: 0, apicalRelaxHeightM: 0, crownArrest: 0, sympodialOrderDecay: 0 });
  expect(params.family).toEqual(opened);
  expect(fromRecipe(recipe(params)).family).toEqual(opened);
});

it("opens an older ?tree=ordinary link offline as the unlisted baseline", async () => {
  vi.stubGlobal("fetch", async () => new Response(null, { status: 404 }));
  const signal = new AbortController().signal;
  const { name, params } = await libraryTree("?tree=ordinary", signal);
  expect(name).toBe("Ordinary");
  expect(params.family).toEqual(presetToParams(presetById("ordinary")).family);
  await expect(libraryTree("?tree=elm", signal)).rejects.toThrow("This library tree is unavailable.");
});

it("opens ?tree in place and forwards exact stale refusal to the notice", async () => {
  const { call, post } = local();
  const { url } = await (await post()).json();
  vi.stubGlobal("fetch", (path: string) => call(path.slice(5)));
  const signal = new AbortController().signal;
  const check = vi.fn().mockResolvedValueOnce({}).mockRejectedValueOnce(Error("invalid /age"));
  const { params } = await libraryTree(url.slice(1), signal, check);
  expect(params.family).toEqual(family);
  const html = renderToStaticMarkup(createElement(LibraryCard, { params, open: () => {}, add: true }));
  expect(html).toContain("Copper oak · @alba · CC0 1.0");
  expect(html).toContain("https://example.org");
  expect(html).toContain("/age · 2026");
  expect(check).toHaveBeenCalledWith(family, false, signal);
  await expect(libraryTree(url.slice(1), signal, check)).rejects.toThrow("Stale tree · invalid /age");
});

it("keeps server secrets out of all built browser chunks", async () => {
  const result = await build({ configFile: "vite.site.config.ts", logLevel: "silent", build: { write: false } });
  const chunks = result.output.map(item => item.code ?? "").join("");
  expect(chunks).toContain("Add your tree to the library");
  expect(chunks).not.toMatch(/TURNSTILE_SECRET|ADMIN_TOKEN|IP_SALT/);
});
