// Reports of offensive names (spec visitors-can-report-an-offensive-tree-name).
import { execFileSync } from "node:child_process";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, expect, it, vi } from "vitest";
import { ReportName } from "../apps/studio/ReportName";
import { reportable, reportName, trouble } from "../apps/studio/report-name";
import { FIND } from "../library/claim";
import { data, image, local } from "./fixtures/library-env";

afterEach(() => { vi.restoreAllMocks(); vi.unstubAllGlobals(); });

const bearer = { Authorization: "Bearer test-admin" };
/** A library with trees in it, and its answers to reports. */
async function library(names = ["Rude oak"], options = {}) {
  const at = local(options);
  const ids: string[] = [];
  for (const common_name of names) ids.push((await (await at.post({ ...data, common_name }, image, bearer)).json()).id);
  return {
    ...at, ids,
    report: (id: string, body: unknown = {}, headers = {}) => at.call(`trees/${id}/report`,
      { method: "POST", body: typeof body === "string" ? body : JSON.stringify(body), headers }),
    list: async () => (await (await at.call("admin/reports", { headers: bearer })).json()).reports,
    stored: () => at.sql.prepare("SELECT tree_id,reason,created_at FROM reports ORDER BY created_at").all(),
  };
}
const from = (ip: string) => ({ "CF-Connecting-IP": ip });

it("stores the tree, the reason and the time of a report, and nothing about who sent it", async () => {
  const { report, ids: [id], sql, call } = await library();
  vi.spyOn(Date, "now").mockReturnValue(5000);
  const response = await report(id, { reason: "  It insults a person.\nTwice. " });
  expect(response.status).toBe(201);
  expect(await response.json()).toEqual({ reported: true });
  const row = sql.prepare("SELECT * FROM reports").get()!;
  expect(row).toEqual({ id: expect.stringMatching(/^[0-9a-f-]{36}$/), tree_id: id, reason: "It insults a person.\nTwice.", created_at: 5000 });
  // The tree stands as it did, for everybody.
  expect((await call("trees/" + id)).status).toBe(200);
  expect((await (await call("trees")).json()).cards).toHaveLength(1);
});

it("takes a report without a reason, and one of a claimed find", async () => {
  const { post, report, stored } = await library();
  const { id } = await (await post({ ...data, tags: [FIND] }, image, bearer)).json();
  expect((await report(id)).status).toBe(201);
  expect(stored()).toMatchObject([{ tree_id: id, reason: "" }]);
});

it.each([
  ["a reason that is too long", { reason: "x".repeat(301) }, 400, "Invalid reason"],
  ["a reason that is no text", { reason: ["rude"] }, 400, "Invalid reason"],
  ["a reason with control characters", { reason: "a\u001b[2Jb" }, 400, "Invalid reason"],
  ["something that is no JSON", "rude", 400, "Invalid JSON"],
  ["a list", "[]", 400, "Invalid JSON"],
  ["a body past its size", { reason: "x".repeat(5000) }, 413, "Request too large"],
])("refuses %s and charges nothing", async (_, body, status, error) => {
  const { report, ids: [id], sql, stored } = await library();
  const response = await report(id, body);
  expect([response.status, await response.json()]).toEqual([status, { error }]);
  expect(stored()).toEqual([]);
  expect(sql.prepare("SELECT count(*) AS n FROM rate_limits").get()).toEqual({ n: 0 });
});

it("refuses a tree that is not there, not published or official", async () => {
  const { report, ids: [id], sql, stored } = await library();
  sql.exec(execFileSync(process.execPath, ["scripts/library-seed.mjs"], { encoding: "utf8" }));
  sql.exec("UPDATE trees SET status='hidden' WHERE id='" + id + "'");
  const refused = async (at: string) => {
    const response = await report(at);
    expect([response.status, await response.json()], at).toEqual([404, { error: "Tree unavailable" }]);
  };
  for (const at of [id, "silver-birch", "nobody"]) await refused(at);
  sql.exec("UPDATE trees SET status='stale' WHERE id='" + id + "'");
  await refused(id);
  expect(stored()).toEqual([]);
  expect(sql.prepare("SELECT count(*) AS n FROM rate_limits").get()).toEqual({ n: 0 });
});

it("does not thank for a second report of a tree deleted since the first", async () => {
  const { report, ids: [id], call } = await library();
  expect((await report(id)).status).toBe(201);
  expect((await call("admin/trees/" + id, { method: "DELETE", headers: bearer })).status).toBe(204);
  expect((await report(id)).status).toBe(404);
});

it("counts one visitor's second report of a tree once, for as long as the ledger remembers", async () => {
  const { report, ids: [id, other], stored, list } = await library(["Rude oak", "Rude elm"]);
  const clock = vi.spyOn(Date, "now").mockReturnValue(1000);
  const both = await Promise.all([report(id, { reason: "one" }), report(id, { reason: "two" })]);
  expect(both.map(r => r.status)).toEqual([201, 201]);
  // Sent at the same moment, either may be the first.
  expect(stored()).toMatchObject([{ reason: expect.stringMatching(/^(one|two)$/) }]);
  // Saying it again uses up nothing, so the other trees can still be reported.
  for (let i = 0; i < 8; i++) expect((await report(id)).status).toBe(201);
  // Sent one after the other, the first is kept.
  for (const reason of ["first", "again"]) expect((await report(other, { reason })).status).toBe(201);
  expect(stored().filter(row => row.tree_id === other)).toMatchObject([{ reason: "first" }]);
  expect((await report(id, {}, from("203.0.113.9"))).status).toBe(201);
  expect(Object.fromEntries((await list()).map((r: { id: string; count: number }) => [r.id, r.count]))).toEqual({ [id]: 2, [other]: 1 });
  clock.mockReturnValue(1000 + 86400000);
  await report(id);
  expect(stored()).toHaveLength(4);
});

it("holds a visitor to publishing's limits and takes nothing from what they may publish", async () => {
  const { report, ids, post, sql } = await library(Array.from({ length: 21 }, (_, i) => "Tree " + i));
  const clock = vi.spyOn(Date, "now");
  for (let hour = 0; hour < 4; hour++) {
    clock.mockReturnValue(hour * 3600000 + 1);
    for (const id of ids.slice(hour * 5, hour * 5 + 5)) expect((await report(id)).status).toBe(201);
    const over = await report(ids[20]);
    expect(over.status).toBe(429);
    expect(over.headers.get("Retry-After")).toBe(hour === 3 ? "75600" : "3600");
    expect(await over.json()).toEqual({ error: "Report limit reached" });
  }
  expect((await report(ids[20], {}, from("203.0.113.9"))).status).toBe(201);
  for (let i = 0; i < 5; i++) expect((await post()).status).toBe(201);
  expect((await post()).status).toBe(429);
  const hashes = sql.prepare("SELECT ip_hash FROM rate_limits").all();
  expect(hashes.every(row => /^[0-9a-f]{64}$/.test(String(row.ip_hash)))).toBe(true);
});

it("passes the human check for this very site, or is not taken", async () => {
  const { report, ids: [id], stored } = await library(["Rude oak"], { TURNSTILE_SECRET: "fake" });
  const verify = vi.fn().mockResolvedValueOnce(Response.json({ success: true, hostname: "elsewhere.example" }))
    .mockResolvedValueOnce(Response.json({ success: true, hostname: "localhost" }));
  vi.stubGlobal("fetch", verify);
  expect((await report(id)).status).toBe(403);
  expect((await report(id, {}, { "X-Turnstile-Token": "t" })).status).toBe(403);
  expect(stored()).toEqual([]);
  expect((await report(id, {}, { "X-Turnstile-Token": "t" })).status).toBe(201);
  expect((await (await library(["Rude oak"], { LOCAL_DEV: undefined })).report(id)).status).toBe(503);
});

it("lists each reported tree once for the admin, the latest first", async () => {
  const { report, ids: [oak, elm, fir], list, call } = await library(["Rude oak", "Rude elm", "Fir"]);
  expect(await list()).toEqual([]);
  const clock = vi.spyOn(Date, "now");
  for (const [at, id, reason] of [[1000, oak, "old"], [2000, elm, ""], [3000, oak, "newest"], [4000, oak, ""]] as const) {
    clock.mockReturnValue(at);
    expect((await report(id, { reason }, from("203.0.113." + at / 1000))).status).toBe(201);
  }
  const names = { scientific_name: "Quercus", author: "@alba" };
  expect(await list()).toEqual([
    { id: oak, common_name: "Rude oak", ...names, count: 3, reason: "newest", latest: 4000 },
    { id: elm, common_name: "Rude elm", ...names, count: 1, reason: "", latest: 2000 },
  ]);
  expect((await call("admin/reports", { headers: bearer })).headers.get("Cache-Control")).toBe("no-store");
  // A deleted tree takes its reports with it, and no other's.
  expect((await call("admin/trees/" + oak, { method: "DELETE", headers: bearer })).status).toBe(204);
  expect((await list()).map((r: { id: string }) => r.id)).toEqual([elm]);
  expect(fir).toBeTruthy();
});

it("refuses the list without the admin token", async () => {
  const { report, ids: [id], call } = await library();
  await report(id, { reason: "secret" });
  for (const headers of [{}, { Authorization: "Bearer wrong" }, { Authorization: "test-admin" }] as Record<string, string>[]) {
    const response = await call("admin/reports", { headers });
    expect([response.status, await response.json()]).toEqual([401, { error: "Unauthorized" }]);
  }
  expect((await local({ ADMIN_TOKEN: undefined }).call("admin/reports", { headers: bearer })).status).toBe(401);
});

it("says so while its table is not there, and leaves the rest of the library alone", async () => {
  const { report, ids: [id], sql, call, post } = await library();
  sql.exec("DROP TABLE reports");
  const unavailable = [503, { error: "Reports are not available yet" }];
  const sent = await report(id);
  expect([sent.status, await sent.json()]).toEqual(unavailable);
  const listed = await call("admin/reports", { headers: bearer });
  expect([listed.status, await listed.json()]).toEqual(unavailable);
  expect((await call("admin/reports")).status).toBe(401);
  expect(sql.prepare("SELECT count(*) AS n FROM rate_limits").get()).toEqual({ n: 0 });
  expect((await call("trees/" + id)).status).toBe(200);
  expect((await post()).status).toBe(201);
  expect((await call("admin/trees/" + id, { method: "DELETE", headers: bearer })).status).toBe(204);
});

const entry = { id: "0f8fad5b-d9cb-469f-a165-70867728950e", name: "Rude oak", author: "Alba" };
const claim = { ...entry, id: "find", at: 1 };

it("offers the report on a tree of the library and a claimed find, on no other", () => {
  expect(reportable(entry, false, null, null)).toBe(entry);
  expect(reportable(undefined, false, null, null)).toBeNull();
  expect(reportable({ ...entry, id: "silver-birch" }, false, null, null)).toBeNull();
  // In the explorer the name on the screen is the one that is reported.
  expect(reportable(undefined, true, claim, null)).toBe(claim);
  for (const nobody of ["nobody", "unknown", null] as const) expect(reportable(entry, true, nobody, null)).toBeNull();
  expect(reportable(entry, true, null, { name: "Rude oak", by: "Alba" })).toBe(entry);
  expect(reportable(entry, true, null, { name: "Silver birch" })).toBeNull();
});

it("asks with the name on the screen, and needs no reason", () => {
  const html = renderToStaticMarkup(createElement(ReportName, { tree: entry, close: () => {} }));
  expect(html).toContain("Report this name");
  expect(html).toContain("Rude oak");
  expect(html).toContain("Alba");
  expect(html).toMatch(/<textarea[^>]*maxLength="300"/);
  expect(html).toContain("(optional)");
  expect(html).not.toMatch(/ disabled=""/);
});

it("sends the report to the library and hands over its refusal in words", async () => {
  const { ids: [id], call, stored, sql } = await library();
  const send = ((path: string, init: RequestInit) => call(path.slice(5), init)) as typeof fetch;
  await reportName(id, "rude", "token", send);
  expect(stored()).toMatchObject([{ tree_id: id, reason: "rude" }]);
  const words = async (id: string, by = send) => trouble(await reportName(id, "", "", by).then(() => null, error => error));
  expect(await words("gone")).toEqual({ at: "send", say: expect.stringContaining("no longer in the library") });
  sql.exec("DROP TABLE reports");
  expect(await words(id)).toEqual({ at: "send", say: expect.stringContaining("not available yet") });
  const answer = (status: number, headers = {}) => (async () => Response.json({ error: "x" }, { status, headers })) as typeof fetch;
  expect((await words(id, answer(429, { "Retry-After": "2040" }))).say).toContain("in 34 minutes");
  expect((await words(id, answer(403))).at).toBe("human");
  expect((await words(id, answer(503))).say).toContain("not answering");
  // A page that serves no library answers with a page, or not at all.
  expect((await words(id, async () => new Response("<html>"))).say).toContain("connection");
  expect((await words(id, async () => { throw TypeError("Failed to fetch"); })).say).toContain("connection");
});
