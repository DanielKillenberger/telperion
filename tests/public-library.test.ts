import { DatabaseSync } from "node:sqlite";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { afterEach, expect, it, vi } from "vitest";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { Library } from "../apps/studio/Library";
import { build } from "vite";
import { onRequest } from "../functions/api/[[path]]";
import { CATALOGUE } from "../src/browser/presets.generated";
import { CORE_VERSION, PARAMETERS_REVISION } from "../src/browser/parameters.generated";
import { fromRecipe, libraryTree, recipe } from "../apps/studio/trees";
import { submission, validateFamily } from "../library/schema";
import { applyPatch, branch } from "../apps/studio/fit/tools";
import { OPENING_PARAMS } from "@telperion/render/params";
import { sameSecret, type Env } from "../library/publish";

const image = Buffer.from("UklGRjgAAABXRUJQVlA4ICwAAADQAQCdASoCAAIAAgA0JaACdLoB+AADsAD+8Oj3/yC5YXXI1/5sCua5+agAAA==", "base64");
const family = CATALOGUE[0].family;
const data = {
  common_name: "Copper oak", scientific_name: "Quercus", author: "@alba", licence: "CC0",
  tags: ["oak"], summary: "", family, seed: family.skeleton.seed, age: family.age,
  core_version: CORE_VERSION, params_revision: PARAMETERS_REVISION, metrics: { height: 8 },
  provenance: { notes: "field", sources: ["https://example.org"], citations: { "/age": "2026" } },
};

function local(options: Partial<Env> = {}) {
  const sql = new DatabaseSync(":memory:");
  sql.exec(readFileSync("migrations/0001_init.sql", "utf8"));
  const objects = new Map<string, Uint8Array>();
  function prepare(query: string) {
    const stmt = sql.prepare(query);
    let values: (string | number)[] = [];
    return {
      bind(...args: typeof values) { values = args; return this; },
      execute() {
        const results = stmt.all(...values);
        return { results, meta: sql.prepare("SELECT changes() AS changes").get() };
      },
      async run() { return this.execute(); },
      async all() { return this.execute(); },
      async first() { return stmt.get(...values); },
    };
  }
  const env = {
    DB: { prepare, async batch(statements: ReturnType<typeof prepare>[]) {
      sql.exec("BEGIN");
      const results = statements.map(s => s.execute());
      sql.exec("COMMIT");
      return results;
    } },
    THUMBS: {
      async get(key: string) { return objects.has(key) ? { body: objects.get(key) } : null; },
      async put(key: string, bytes: Uint8Array) { objects.set(key, bytes); },
      async delete(key: string) { objects.delete(key); },
    },
    LOCAL_DEV: "true", ADMIN_TOKEN: "test-admin", ...options,
  } as unknown as Env;
  const call = (path: string, init?: RequestInit) => onRequest({ request: new Request("http://localhost/api/" + path, init), env });
  function post(input: unknown = data, photo = image, headers = {}) {
    const json = Buffer.from(JSON.stringify(input));
    return call("trees", { method: "POST", headers: { "X-Tree-Bytes": String(json.length), ...headers },
      body: Buffer.concat([json, photo]) });
  }
  return { post, call, objects, sql, env };
}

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
  expect((await (await call("trees?tier=official")).json()).cards).toHaveLength(CATALOGUE.length);
  for (const entry of CATALOGUE) validateFamily(entry.family);
  expect((await call("admin/trees/ordinary", { method: "DELETE", headers: { Authorization: "Bearer test-admin" } })).status).toBe(404);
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
  expect(await summary()).toEqual({ total: 0, latestCreatedAt: null, revision: "0:" });
  const clock = vi.spyOn(Date, "now");
  for (let i = 1; i <= 60; i++) { clock.mockReturnValue(i * 1000); await post({ ...data, common_name: "Tree " + i }); }
  expect(await summary()).toEqual({ total: 60, latestCreatedAt: 60000, revision: "60:60000" });
  expect((await call("trees/summary")).headers.get("Cache-Control")).toBe("no-store");
  sql.exec("UPDATE trees SET status='hidden' WHERE common_name='Tree 60'");
  expect(await summary()).toEqual({ total: 59, latestCreatedAt: 59000, revision: "59:59000" });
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
  expect((await (await call("trees/summary")).json()).total).toBe(CATALOGUE.length);
  const flagged = local({ TELPERION_LOCAL_BATCH_PUBLISH: "1" });
  flagged.sql.exec(execFileSync(process.execPath, ["scripts/library-seed.mjs"], { encoding: "utf8" }));
  await flagged.post();
  expect(await (await flagged.call("admin/trees?tier=all", { method: "DELETE" })).json()).toEqual({ removed: CATALOGUE.length + 1 });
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
    "limbLift",
    "apicalRelax",
    "apicalRelaxHeightM",
    "sympodialOrderDecay",
    "crownClearStrength",
    "oppositeBranching",
  ]) Reflect.deleteProperty(old.traits.form, path);
  Reflect.deleteProperty(old.canopy, "oppositeLeaves");
  for (const path of ["leafletFanSpread", "leafletFanArc", "leafletTaper"]) Reflect.deleteProperty(old.canopy, path);
  Reflect.deleteProperty(old.element, "scaleAppress");
  Reflect.deleteProperty(old.canopy, "sprayFlatten");
  vi.stubGlobal("fetch", async () => Response.json({ ...data, family_json: old }));
  const check = vi.fn(async value => { validateFamily(value); return { blob: new Blob(), buildMs: 0 }; });
  const { params } = await libraryTree("?tree=legacy", new AbortController().signal, check);
  expect(params.family).toEqual(family);
  expect(fromRecipe(recipe(params)).family).toEqual(family);
});

it("opens ?tree in place and forwards exact stale refusal to the notice", async () => {
  const { call, post } = local();
  const { url } = await (await post()).json();
  vi.stubGlobal("fetch", (path: string) => call(path.slice(5)));
  const signal = new AbortController().signal;
  const check = vi.fn().mockResolvedValueOnce({}).mockRejectedValueOnce(Error("invalid /age"));
  const { params } = await libraryTree(url.slice(1), signal, check);
  expect(params.family).toEqual(family);
  const html = renderToStaticMarkup(createElement(Library, { params, select: () => {} }));
  expect(html).toContain("Copper oak · @alba · CC0");
  expect(html).toContain("https://example.org");
  expect(html).toContain("/age · 2026");
  expect(check).toHaveBeenCalledWith(family, false, signal);
  await expect(libraryTree(url.slice(1), signal, check)).rejects.toThrow("Stale tree · invalid /age");
});

it("keeps server secrets out of all built browser chunks", async () => {
  const result = await build({ configFile: "vite.site.config.ts", logLevel: "silent", build: { write: false } });
  const chunks = result.output.map(item => item.code ?? "").join("");
  expect(chunks).toContain("Publish to Library");
  expect(chunks).not.toMatch(/TURNSTILE_SECRET|ADMIN_TOKEN|IP_SALT/);
});
