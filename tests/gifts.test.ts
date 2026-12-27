// Gift trees end to end on the in-memory Library: mint, design, plant,
// the valley's list and its assets, and every refusal on the way.
import { readFileSync } from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";
import { offline } from "../apps/gift/gift-design";
import { PARAMETERS } from "../src/browser/parameters.generated";
import { designWindow, nextSeed } from "../library/gift-rows";
import { MAX_TURNS } from "../library/gifts";
import { designFromWords } from "../library/gift-words";
import { CATALOGUE } from "../src/browser/presets.generated";
import { webpSize } from "../library/gift-webp";
import { local } from "./fixtures/library-env";
import saved from "./fixtures/library-50684d316464c391.json";

const fixture = (name: string) => new Uint8Array(readFileSync("tests/fixtures/gift/" + name));
const face = fixture("face-512.webp");
const carving = { yMin: 0.9, yMax: 1.6, yaw: 0.8, halfAngle: 0.7, relief: 0.8, burn: 0.4 };

type Library = ReturnType<typeof local>;

async function minted(lib: Library, headers: Record<string, string> = {}) {
  const response = await lib.call("admin/gifts", { method: "POST", headers });
  expect(response.status).toBe(201);
  return await response.json() as { id: string; token: string; url: string; slotIndex: number };
}

const draft = (lib: Library, token: string, data: unknown) => lib.call(`gifts/${token}/draft`, {
  method: "POST", body: JSON.stringify(data),
});
const session = (lib: Library, token: string) => lib.call(`gifts/${token}/session`, { method: "POST" });
async function designs(lib: Library, token: string, words: string) {
  const current = await (await lib.call("gifts/" + token)).json();
  const { design, clue } = offline(current, words);
  return draft(lib, token, { design, clue, revision: current.revision });
}

// One design saved: the draft the page grew is revision 1.
const details = { carving, recipientName: "Alba", dedication: "Frohe Weihnachten", revision: 1 };

function plants(lib: Library, token: string, data: unknown = details,
  map = face, preview = fixture("tree-320.webp")) {
  const json = new TextEncoder().encode(JSON.stringify(data));
  return lib.call(`gifts/${token}/plant`, {
    method: "POST", body: Buffer.concat([json, map, preview]),
    headers: { "X-Gift-Json-Bytes": String(json.length), "X-Gift-Face-Bytes": String(map.length) },
  });
}

afterEach(() => vi.unstubAllGlobals());

describe("gift tokens", () => {
  it("mints a high-entropy token, stores only its hash and reserves a clearing", async () => {
    const lib = local();
    const gift = await minted(lib);
    expect(gift.token).toMatch(/^[A-Za-z0-9_-]{43}$/);
    expect(gift.url).toBe("http://localhost/gift/" + gift.token);
    expect(gift.slotIndex).toBe(0);
    const stored = JSON.stringify(lib.sql.prepare("SELECT * FROM gifts").all());
    expect(stored).not.toContain(gift.token);
    expect((await minted(lib)).slotIndex).toBe(1);
  });

  it("refuses a seventeenth gift once every clearing is taken", async () => {
    const lib = local();
    for (let i = 0; i < 16; i++) await minted(lib);
    expect((await lib.call("admin/gifts", { method: "POST" })).status).toBe(409);
  });

  it("gates minting and deletion behind the admin token or a loopback dev host", async () => {
    const remote = local({ LOCAL_DEV: undefined });
    expect((await remote.call("admin/gifts", { method: "POST" })).status).toBe(401);
    const lib = local();
    expect((await lib.call("admin/gifts", { method: "POST", headers: { Authorization: "Bearer wrong" } })).status).toBe(401);
    const gift = await minted(remote, { Authorization: "Bearer test-admin" });
    expect((await remote.call("admin/gifts/" + gift.id, { method: "DELETE" })).status).toBe(401);
    expect((await remote.call("admin/gifts/" + gift.id, { method: "DELETE", headers: { Authorization: "Bearer test-admin" } })).status).toBe(204);
    expect((await remote.call("gifts/" + gift.token)).status).toBe(404);
  });

  it("answers an unknown or malformed token with 404 and never another gift", async () => {
    const lib = local();
    const gift = await minted(lib);
    expect((await lib.call("gifts/" + "A".repeat(43))).status).toBe(404);
    expect((await lib.call("gifts/short")).status).toBe(404);
    const state = await (await lib.call("gifts/" + gift.token)).json();
    expect(state).toMatchObject({ id: gift.id, status: "unused", turnsLeft: MAX_TURNS, family: null });
    expect(JSON.stringify(state)).not.toMatch(/token|hash/i);
  });
});

describe("designing in words", () => {
  it("grows a valid draft from keywords offline and remembers it", async () => {
    const lib = local();
    const gift = await minted(lib);
    const first = await (await designs(lib, gift.token, "A tall weeping willow with red leaves")).json();
    expect(first).toMatchObject({ status: "draft", species: "weeping-willow", turnsLeft: MAX_TURNS - 1 });
    expect(first.family.material.leafFrontRed).toBeCloseTo(0.34);
    expect(first.family.age).toBeGreaterThanOrEqual(12);
    expect(offline(first, "red").reply).toBeTruthy();
    expect(first.clue).toBeTruthy();
    const again = await (await designs(lib, gift.token, "make it old")).json();
    expect(again.species).toBe("weeping-willow");
    expect(again.family.age).toBe(58);
    expect(again.family.material.leafFrontRed).toBeCloseTo(0.34);
  });

  it("reads each starter chip as the tree it names, and a colour never as another species", () => {
    const fresh = { family: null, species: "european-beech" };
    const chips: [string, string][] = [
      ["A tall silver birch with golden autumn leaves", "silver-birch"],
      ["An ancient, gnarled oak with a wide crown", "oregon-white-oak"],
      ["A weeping willow in pink blossom", "weeping-willow"],
      ["Ein verzauberter Kirschbaum mit dunkler Rinde", "yoshino-cherry"],
    ];
    for (const [words, species] of chips) expect(designFromWords(words, fresh).species).toBe(species);
    const oak = { family: CATALOGUE.find(e => e.id === "oregon-white-oak")!.family, species: "oregon-white-oak" };
    expect(designFromWords("give it golden leaves", oak).species).toBe("oregon-white-oak");
    expect(designFromWords("a golden tree", fresh).species).toBe("laurelin");
  });

  it("opens a draft an earlier release saved, then changes and plants it", async () => {
    const lib = local();
    const { token } = await minted(lib);
    await designs(lib, token, "a cherry");
    const older = saved["yoshino-cherry"];
    lib.sql.prepare("UPDATE gifts SET family_json=?,seed=?,age=?").run(JSON.stringify(older), older.skeleton.seed, older.age);
    const opened = await (await lib.call("gifts/" + token)).json();
    expect(opened.family.bloom).toMatchObject({ displayPhase: 0.5, opens: 0.47 });
    expect(opened.family.canopy).not.toHaveProperty("divergence");
    expect((await designs(lib, token, "older")).status).toBe(200);
    const changed = await (await lib.call("gifts/" + token)).json();
    expect(changed.family.bloom).toEqual(opened.family.bloom);
    expect((await plants(lib, token, { ...details, revision: changed.revision })).status).toBe(201);
  });

  it("refuses a design the core cannot open before it is saved, and a stored gift by its reason", async () => {
    const lib = local(), { token } = await minted(lib);
    await designs(lib, token, "a cherry");
    const before = await (await lib.call("gifts/" + token)).json();
    const rows = [["Low", 0.4], ["High", 0]].map(([end, value]) => ({ path: "/material/hueRange" + end, value }));
    const refused = await draft(lib, token, { design: { rows }, revision: before.revision });
    expect(refused.status).toBe(400);
    expect((await refused.json()).error).toContain("leaf hue range");
    expect(await (await lib.call("gifts/" + token)).json()).toEqual(before);
    lib.sql.prepare("UPDATE gifts SET age=age+1").run();
    const stored = await lib.call("gifts/" + token);
    expect(stored.status).toBe(500);
    expect((await stored.json()).error).toContain('"age" is');
  });

  it("holds the turn cap atomically and refuses with 429 after the last turn", async () => {
    expect(MAX_TURNS).toBe(100);
    const lib = local();
    const gift = await minted(lib);
    for (let i = 0; i < MAX_TURNS - 1; i++) expect((await designs(lib, gift.token, "an oak")).status).toBe(200);
    const all = await Promise.all(Array.from({ length: 3 }, () => designs(lib, gift.token, "an oak")));
    expect(all.filter(r => r.status === 200)).toHaveLength(1);
    expect((await designs(lib, gift.token, "another oak")).status).toBe(429);
    expect((await session(lib, gift.token)).status).toBe(429);
  });

  it("refuses oversized and invalid designs", async () => {
    const lib = local();
    const gift = await minted(lib);
    for (const design of [{}, { seed: -1 }, { seed: 1.2 }, { seed: 2 ** 32 }, { rows: [null] }, { species: "no such tree" }, { newSpecimen: "yes" }])
      expect((await draft(lib, gift.token, { revision: 0, design })).status).toBe(400);
    expect((await draft(lib, gift.token, { words: "x".repeat(16384) })).status).toBe(413);
  });

  it("keeps catalogue bounds, blocks wood and persists explicit u32 seeds across rich drafts", async () => {
    for (const row of PARAMETERS)
      expect(designWindow(row.path)).toEqual(row.path.startsWith("/traits/wood/") ? undefined : [row.low, row.high]);
    const lib = local(), { token } = await minted(lib);
    const rows = Array.from({ length: 160 }, () => ({ path: "/surface/cambialFluting", value: 0.42 }));
    rows.push({ path: "/traits/wood/rhoDry", value: 501 });
    const response = await draft(lib, token, { revision: 0, design: { seed: 0, newSpecimen: true, rows } });
    expect(response.status).toBe(200);
    const saved = await (await lib.call("gifts/" + token)).json();
    expect(saved.family.surface.cambialFluting).toBe(0.42);
    expect(saved.family.traits.wood).toEqual(CATALOGUE.find(e => e.id === saved.species)!.family.traits.wood);
    expect(saved.family.skeleton.seed).toBe(0);
    const max = await draft(lib, token, { revision: 1, design: { seed: 0xffffffff } });
    expect((await max.json()).seed).toBe(0xffffffff);
    const another = await draft(lib, token, { revision: 2, design: { newSpecimen: true } });
    expect((await another.json()).seed).toBe(nextSeed(0xffffffff));
  });

  it("rechecks even a direct draft, saving only admitted rows and its own seed", async () => {
    const lib = local();
    const gift = await minted(lib);
    const first = await (await lib.call("gifts/" + gift.token)).json();
    const design = { species: "japanese-maple", age: 500,
      rows: [{ path: "/age", value: 500 }, { path: "/skeleton/seed", value: 99 },
        { path: "/canopy/clumpSystemOrder", value: 1e20 }, { path: "/material/barkRed", value: 7 }, { path: "/traits/wood/density", value: 1 },
        { path: "/element/lobeCount", value: 4.6 }, { path: "/canopy/size", value: "big" }] };
    const designed = await (await draft(lib, gift.token, { design, revision: 0, clue: "Rot im Tal." })).json();
    expect(designed).toMatchObject({ species: "japanese-maple", clue: "Rot im Tal.", seed: first.seed });
    const maple = CATALOGUE.find(e => e.id === "japanese-maple")!.family;
    expect(designed.family.age).toBe(maple.age);
    expect(designed.family.material.barkRed).toBe(maple.material.barkRed);
    expect(designed.family.canopy.clumpSystemOrder).toBe(maple.canopy.clumpSystemOrder);
    expect(designed.family.canopy.size).toBe(maple.canopy.size);
    expect(designed.family.element.lobeCount).toBe(5);
    expect((await draft(lib, gift.token, { revision: 1, carving })).status).toBe(200);
    expect(await (await lib.call("gifts/" + gift.token)).json()).toMatchObject({
      carving, revision: 2, turnsLeft: MAX_TURNS - 1, family: designed.family,
    });
  });
});

const channelUrl = "https://chnl.dev/amber-lynx-4k9#" + "A".repeat(22);
const platform = { CHNL_PLATFORM_TOKEN: "pk_test", CHNL_PLATFORM_DESK: "trees" };
const ready = {
  session_id: "ses.trees.example", status: "ready", expected_max_peers: 2, channel_url: channelUrl,
  deadline_at: "2030-12-24T00:00:00Z", channel_expires_at: "2030-12-24T01:00:00Z",
};

describe("gift sessions", () => {
  it("allows offline keywords only in local dev and requires admin for a direct invite", async () => {
    const lib = local();
    const gift = await minted(lib);
    expect(await (await session(lib, gift.token)).json()).toEqual({ mode: "local_dev" });
    const patch = (url: unknown, headers = {}) => lib.call(`admin/gifts/${gift.id}/channel`, {
      method: "PATCH", headers, body: JSON.stringify({ channelUrl: url }),
    });
    const admin = { Authorization: "Bearer test-admin" };
    expect((await patch(channelUrl)).status).toBe(401);
    expect((await patch(channelUrl.replace("chnl.dev", "wrong.test"), admin)).status).toBe(400);
    expect((await patch(channelUrl, admin)).status).toBe(204);
    lib.env.LOCAL_DEV = undefined;
    expect(await (await session(lib, gift.token)).json()).toEqual({ mode: "chnl", channelUrl });
    expect(await (await lib.call("gifts/" + gift.token)).text()).not.toContain(channelUrl);
    expect((await patch(null, admin)).status).toBe(204);
    expect((await session(lib, gift.token)).status).toBe(503);
  });

  it("dispatches Mode A with just the gift ID and returns the two-peer invite once without storage", async () => {
    const lib = local(platform);
    const gift = await minted(lib);
    const fetch = vi.fn(async () => Response.json(ready, { status: 201 }));
    vi.stubGlobal("fetch", fetch);
    const response = await session(lib, gift.token);
    expect(response.headers.get("Cache-Control")).toBe("no-store");
    expect(await response.json()).toEqual({ mode: "chnl", sessionId: ready.session_id, channelUrl,
      deadlineAt: ready.deadline_at, expiresAt: ready.channel_expires_at });
    const [url, init] = fetch.mock.calls[0] as unknown as [string, RequestInit];
    expect(url).toBe("https://platform.chnl.dev/v1/sessions");
    expect(init.redirect).toBe("manual");
    expect(init.headers).toMatchObject({ Authorization: "Bearer pk_test" });
    expect(JSON.parse(String(init.body))).toEqual({
      desk: "trees", customer_id: "gift:" + gift.id, summary: "Telperion gift tree design session",
      client_meta: { app_version: "telperion-gift", os: "other" },
    });
    expect(JSON.stringify(lib.sql.prepare("SELECT * FROM gifts").all())).not.toContain(channelUrl);
  });

  it("allows an HTTP rehearsal broker only on loopback in local dev", async () => {
    const lib = local({ ...platform, CHNL_PLATFORM_URL: "http://127.0.0.1:8787/" });
    const gift = await minted(lib);
    const fetch = vi.fn(async () => Response.json(ready, { status: 201 }));
    vi.stubGlobal("fetch", fetch);
    expect((await session(lib, gift.token)).status).toBe(200);
    expect(fetch).toHaveBeenCalledWith("http://127.0.0.1:8787/v1/sessions", expect.anything());
    lib.env.LOCAL_DEV = undefined;
    expect((await session(lib, gift.token)).status).toBe(503);
    lib.env.LOCAL_DEV = "true";
    lib.env.CHNL_PLATFORM_URL = "http://example.com";
    expect((await session(lib, gift.token)).status).toBe(503);
    expect(fetch).toHaveBeenCalledOnce();
  });

  it.each([403, 429, 503, 504])("handles %s without leaking upstream text or falling back", async status => {
    const lib = local(platform);
    const gift = await minted(lib);
    vi.stubGlobal("fetch", async () => new Response(channelUrl, { status, headers: { "Retry-After": "12" } }));
    const response = await session(lib, gift.token);
    expect(response.status).toBe(status);
    if (status === 429) expect(response.headers.get("Retry-After")).toBe("12");
    expect(response.headers.get("Cache-Control")).toBe("no-store");
    expect(await response.text()).not.toContain(channelUrl);
  });

  it("refuses upstream 3xx redirects without following them or leaking Location", async () => {
    const lib = local(platform);
    const gift = await minted(lib);
    vi.stubGlobal("fetch", async () => new Response(null, { status: 302, headers: { Location: "https://evil.invalid/steal" } }));
    const response = await session(lib, gift.token);
    expect(response.status).toBe(503);
    expect(response.headers.get("Location")).toBeNull();
    expect(await response.text()).not.toContain("evil.invalid");
  });

  it("accepts self-serve cp_partner_ tokens from platform.chnl.dev", async () => {
    const lib = local({ CHNL_PLATFORM_TOKEN: "cp_partner_test123", CHNL_PLATFORM_DESK: "trees" });
    const gift = await minted(lib);
    const fetch = vi.fn(async () => Response.json(ready, { status: 201 }));
    vi.stubGlobal("fetch", fetch);
    const response = await session(lib, gift.token);
    expect(response.status).toBe(200);
    expect((fetch.mock.calls[0] as unknown as [string, RequestInit])[1].headers)
      .toMatchObject({ Authorization: "Bearer cp_partner_test123" });
  });

  it("rejects group rooms, invalid invites, unready sessions and wrong token types", async () => {
    const lib = local(platform);
    const gift = await minted(lib);
    for (const invalid of [{ expected_max_peers: 3 }, { channel_url: "invalid" }, { status: "dispatching" }]) {
      vi.stubGlobal("fetch", async () => Response.json({ ...ready, ...invalid }, { status: 201 }));
      expect((await session(lib, gift.token)).status).toBe(502);
    }
    const fetch = vi.fn(async () => Response.json(ready, { status: 201 }));
    vi.stubGlobal("fetch", fetch);
    for (const badToken of [
      "rt_test", "cp_runner_test", "cp_admin_test", "cp_direct_test",
      "pk_", "cp_partner_", "cp_partner_bad token", "cp_partner_bad\u0000tok", "cp_partner_bad\u007ftok",
    ]) {
      lib.env.CHNL_PLATFORM_TOKEN = badToken;
      expect((await session(lib, gift.token)).status).toBe(503);
    }
    expect(fetch).not.toHaveBeenCalled();
  });
});

describe("planting", () => {
  it("refuses to plant an undesigned tree", async () => {
    const lib = local();
    const gift = await minted(lib);
    expect((await plants(lib, gift.token)).status).toBe(409);
  });

  it("opens one planted Studio tree by ID without publishing it in the Library", async () => {
    const lib = local();
    const gift = await minted(lib);
    const path = "gifts/planted/" + gift.id;
    expect((await lib.call(path)).status).toBe(404);
    await designs(lib, gift.token, "an oak");
    expect((await lib.call(path)).status).toBe(404);
    const planted = await (await plants(lib, gift.token)).json();
    const response = await lib.call(path);
    expect(response.status).toBe(200);
    expect(await response.json()).toEqual({
      id: gift.id, recipientName: "Alba", favoriteTree: planted.species, dedication: details.dedication,
      familyJson: planted.family, seed: planted.seed, age: planted.age, carving, faceUrl: planted.faceUrl,
    });
    const browse = await lib.call("trees");
    expect(browse.status).toBe(200);
    expect(await browse.text()).not.toContain(gift.id);
    expect((await lib.call("trees/" + gift.id)).status).toBe(404);
    expect((await lib.call("gifts/planted/" + gift.token)).status).toBe(404);
    await lib.call("admin/gifts/" + gift.id, { method: "DELETE" });
    expect((await lib.call(path)).status).toBe(404);
  });

  it("locks an unlisted tree and serves its Studio assets without listing it in the valley", async () => {
    const lib = local();
    const gift = await minted(lib);
    await designs(lib, gift.token, "an oak");
    expect((await plants(lib, gift.token, { ...details, inLandscape: "false" })).status).toBe(400);
    const saved = await plants(lib, gift.token, { ...details, inLandscape: false });
    expect(saved.status).toBe(201);
    const certificate = await saved.json();
    expect(certificate).toMatchObject({
      status: "planted", inLandscape: false, landscapeUrl: null, finderUrl: null, carving,
    });
    expect(await (await lib.call("gifts/" + gift.token)).json()).toEqual(certificate);
    expect((await designs(lib, gift.token, "a birch")).status).toBe(409);
    expect((await plants(lib, gift.token)).status).toBe(409);
    expect(await (await lib.call("gifts/planted/" + gift.id)).json()).toMatchObject({
      id: gift.id, familyJson: certificate.family, carving, faceUrl: certificate.faceUrl,
    });
    for (const path of [certificate.faceUrl, certificate.previewUrl])
      expect((await lib.call(path.slice("/api/".length))).status).toBe(200);
    const other = await minted(lib);
    await designs(lib, other.token, "a birch");
    expect((await plants(lib, other.token, { ...details, inLandscape: true })).status).toBe(201);
    const { gifts } = await (await lib.call("landscape/gifts")).json();
    expect(gifts.map((g: { id: string }) => g.id)).toEqual([other.id]);
  });

  it("plants once, serves the valley list and assets, and refuses every later change with 409", async () => {
    const lib = local();
    const gift = await minted(lib);
    await designs(lib, gift.token, "a cherry in blossom");
    const certificate = await plants(lib, gift.token);
    expect(certificate.status).toBe(201);
    const planted = await certificate.json();
    expect(planted).toMatchObject({ status: "planted", inLandscape: true, landscapeUrl: "/landscape", finderUrl: "/landscape?gift=" + gift.id });
    expect((await plants(lib, gift.token)).status).toBe(409);
    expect((await lib.call(`gifts/${gift.token}/plant`, { method: "POST" })).status).toBe(409);
    expect((await designs(lib, gift.token, "an oak")).status).toBe(409);
    expect((await session(lib, gift.token)).status).toBe(409);
    const valley = await lib.call("landscape/gifts");
    expect(valley.headers.get("Cache-Control")).toMatch(/max-age/);
    const { gifts } = await valley.json();
    expect(gifts).toHaveLength(1);
    expect(gifts[0]).toMatchObject({ id: gift.id, slotIndex: 0, carving, recipientName: "Alba" });
    expect(JSON.stringify(gifts)).not.toContain(gift.token);
    const asset = await lib.call(gifts[0].faceUrl.slice("/api/".length));
    expect(asset.headers.get("Content-Type")).toBe("image/webp");
    expect(asset.headers.get("Content-Security-Policy")).toBe("default-src 'none'; sandbox");
    expect(asset.headers.get("X-Content-Type-Options")).toBe("nosniff");
    expect(lib.objects.size).toBe(2);
    await lib.call("admin/gifts/" + gift.id, { method: "DELETE" });
    expect(lib.objects.size).toBe(0);
  });

  it("lets one of two racing plants win and cleans up the loser's objects", async () => {
    const lib = local();
    const gift = await minted(lib);
    await designs(lib, gift.token, "a beech");
    const results = await Promise.all([plants(lib, gift.token), plants(lib, gift.token)]);
    expect(results.map(r => r.status).sort()).toEqual([201, 409]);
    expect(lib.objects.size).toBe(2);
  });

  it("refuses to plant a draft another window has changed since this one grew it", async () => {
    const lib = local();
    const gift = await minted(lib);
    await designs(lib, gift.token, "an oak");
    await designs(lib, gift.token, "a weeping willow");
    const stale = await plants(lib, gift.token);
    expect(stale.status).toBe(409);
    expect((await stale.json()).error).toMatch(/another window/);
    expect(lib.objects.size).toBe(0);
    expect((await plants(lib, gift.token, { ...details, revision: 2 })).status).toBe(201);
  });

  it("refuses a concurrent design based on a stale revision", async () => {
    const lib = local();
    const gift = await minted(lib);
    // Both start from one reading: a window that reads after the other saved is not stale.
    const current = await (await lib.call("gifts/" + gift.token)).json();
    const [oak, willow] = await Promise.all(["an oak", "a weeping willow"].map(words =>
      draft(lib, gift.token, { ...offline(current, words), revision: current.revision })));
    expect([oak.status, willow.status].sort()).toEqual([200, 409]);
    expect((await plants(lib, gift.token, { ...details, revision: 1 })).status).toBe(201);
  });

  it("removes the face it stored when the snapshot cannot be stored", async () => {
    const lib = local();
    const gift = await minted(lib);
    await designs(lib, gift.token, "a beech");
    const put = lib.env.THUMBS.put;
    lib.env.THUMBS.put = async (key: string, bytes: Uint8Array) => {
      if (key.includes("-tree-")) throw new Error("R2 down");
      return put(key, bytes);
    };
    expect((await plants(lib, gift.token)).status).toBe(503);
    expect(lib.objects.size).toBe(0);
    expect((await (await lib.call("gifts/" + gift.token)).json()).status).toBe("draft");
  });

  it("refuses a face map that is no WebP, the wrong size or too large, and a bad carving window", async () => {
    const lib = local();
    const gift = await minted(lib);
    await designs(lib, gift.token, "a beech");
    const jpeg = new Uint8Array(readFileSync("apps/site-assets/og-telperion.jpg").subarray(0, 600));
    expect((await plants(lib, gift.token, undefined, jpeg)).status).toBe(400);
    expect((await plants(lib, gift.token, undefined, fixture("face-256.webp"))).status).toBe(400);
    const header = fixture("face-512-alpha.webp").slice(0, 30);
    new DataView(header.buffer, header.byteOffset).setUint32(4, 22, true);
    expect((await plants(lib, gift.token, undefined, header)).status).toBe(400);
    const empty = fixture("tree-320.webp");
    empty.fill(0, 26, 28);
    expect((await plants(lib, gift.token, undefined, face, empty)).status).toBe(400);
    const huge = new Uint8Array(257 * 1024);
    expect((await plants(lib, gift.token, undefined, huge)).status).toBe(413);
    const wide = { ...details, carving: { ...carving, yMax: carving.yMin + 5 } };
    expect((await plants(lib, gift.token, wide)).status).toBe(400);
    const thin = { ...details, carving: { ...carving, yMax: carving.yMin + 1e-9 } };
    expect((await plants(lib, gift.token, thin)).status).toBe(400);
    expect((await plants(lib, gift.token, { ...details, dedication: "x".repeat(300) })).status).toBe(400);
    expect((await plants(lib, gift.token, { ...details, revision: "1" })).status).toBe(400);
    expect(lib.objects.size).toBe(0);
    expect((await plants(lib, gift.token, undefined, fixture("face-512-alpha.webp"), new Uint8Array())).status).toBe(201);
  });
});

describe("gift WebP check", () => {
  it("reads lossless, lossy and extended frames and refuses tampered ones", () => {
    expect(webpSize(face, "face")).toEqual([512, 512]);
    expect(webpSize(fixture("tree-320.webp"), "tree")).toEqual([320, 200]);
    expect(webpSize(fixture("face-512-alpha.webp"), "face")).toEqual([512, 512]);
    const cut = fixture("tree-320.webp").slice(0, 100);
    expect(() => webpSize(cut, "tree")).toThrow();
    const animated = fixture("face-512-alpha.webp");
    animated[20] |= 0x02;
    expect(() => webpSize(animated, "face")).toThrow();
  });
});
