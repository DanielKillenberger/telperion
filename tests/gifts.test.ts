// Gift trees end to end on the in-memory Library: mint, design, plant,
// the valley's list and its assets, and every refusal on the way.
import { readFileSync } from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";
import { MAX_TURNS } from "../library/gifts";
import { designFromWords } from "../library/gift-words";
import { CATALOGUE } from "../src/browser/presets.generated";
import { webpSize } from "../library/gift-webp";
import { local } from "./fixtures/library-env";

const fixture = (name: string) => new Uint8Array(readFileSync("tests/fixtures/gift/" + name));
const face = fixture("face-512.webp");
const carving = { yMin: 0.9, yMax: 1.6, yaw: 0.8, halfAngle: 0.7, relief: 0.8, burn: 0.4 };

type Library = ReturnType<typeof local>;

async function minted(lib: Library, headers: Record<string, string> = {}) {
  const response = await lib.call("admin/gifts", { method: "POST", headers });
  expect(response.status).toBe(201);
  return await response.json() as { id: string; token: string; url: string; slotIndex: number };
}

const designs = (lib: Library, token: string, words: string) => lib.call(`gifts/${token}/design`, {
  method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ words }),
});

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
    expect(first).toMatchObject({ status: "draft", species: "weeping-willow", turnsLeft: MAX_TURNS - 1, offline: true });
    expect(first.family.material.leafFrontRed).toBeCloseTo(0.34);
    expect(first.family.age).toBeGreaterThanOrEqual(12);
    expect(first.reply).toBeTruthy();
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

  it("holds the turn cap atomically and refuses with 429 after the last turn", async () => {
    const lib = local();
    const gift = await minted(lib);
    const all = await Promise.all(Array.from({ length: MAX_TURNS + 3 }, () => designs(lib, gift.token, "an oak")));
    expect(all.filter(r => r.status === 200)).toHaveLength(MAX_TURNS);
    expect(all.filter(r => r.status === 429)).toHaveLength(3);
  });

  it("refuses oversized and empty words", async () => {
    const lib = local();
    const gift = await minted(lib);
    expect((await designs(lib, gift.token, "")).status).toBe(400);
    expect((await designs(lib, gift.token, "x".repeat(501))).status).toBe(400);
    const big = await lib.call(`gifts/${gift.token}/design`, { method: "POST", body: "x".repeat(5000) });
    expect(big.status).toBe(413);
  });

  it("refuses with 503 in production when no model key is configured, keeping the turn", async () => {
    const lib = local({ LOCAL_DEV: undefined });
    const gift = await minted(lib, { Authorization: "Bearer test-admin" });
    expect((await designs(lib, gift.token, "an oak")).status).toBe(503);
    expect((await (await lib.call("gifts/" + gift.token)).json()).turnsLeft).toBe(MAX_TURNS);
  });

  it("checks every row a model returns and drops what the catalogue refuses", async () => {
    const lib = local({ ANTHROPIC_API_KEY: "test-key" });
    const answer = { species: "japanese-maple", age: 500, newSpecimen: false, reply: "Ein Ahorn!", clue: "Rot im Tal.",
      rows: [{ path: "/material/barkRed", value: 7 }, { path: "/traits/wood/density", value: 1 },
        { path: "/element/lobeCount", value: 4.6 }, { path: "/canopy/size", value: "big" }] };
    const fetch = vi.fn(async () => Response.json({ stop_reason: "end_turn",
      content: [{ type: "text", text: JSON.stringify(answer) }] }));
    vi.stubGlobal("fetch", fetch);
    const gift = await minted(lib);
    const designed = await (await designs(lib, gift.token, "Ein roter Ahorn")).json();
    expect(designed).toMatchObject({ species: "japanese-maple", reply: "Ein Ahorn!", clue: "Rot im Tal.", offline: false });
    // Out of range or of the wrong type is dropped, not moved inside: the
    // maple keeps its own age and bark, and a count rounds.
    const maple = CATALOGUE.find(e => e.id === "japanese-maple")!.family;
    expect(designed.family.age).toBe(maple.age);
    expect(designed.family.material.barkRed).toBe(maple.material.barkRed);
    expect(designed.family.canopy.size).toBe(maple.canopy.size);
    expect(designed.family.element.lobeCount).toBe(5);
    const [url, init] = fetch.mock.calls[0] as unknown as [string, RequestInit];
    expect(url).toBe("https://api.anthropic.com/v1/messages");
    expect((init.headers as Record<string, string>)["x-api-key"]).toBe("test-key");
  });

  it("falls back to the keyword reading when a model answers without JSON, and refunds a failed call", async () => {
    const lib = local({ OPENAI_API_KEY: "k", LOCAL_DEV: undefined });
    vi.stubGlobal("fetch", vi.fn(async () => Response.json({ choices: [{ message: { content: "I cannot." } }] })));
    const gift = await minted(lib, { Authorization: "Bearer test-admin" });
    const designed = await (await designs(lib, gift.token, "a birch")).json();
    expect(designed).toMatchObject({ species: "silver-birch", offline: true });
    vi.stubGlobal("fetch", vi.fn(async () => new Response("down", { status: 500 })));
    expect((await designs(lib, gift.token, "a pine")).status).toBe(502);
    expect((await (await lib.call("gifts/" + gift.token)).json()).turnsLeft).toBe(MAX_TURNS - 1);
  });
});

describe("planting", () => {
  it("refuses to plant an undesigned tree", async () => {
    const lib = local();
    const gift = await minted(lib);
    expect((await plants(lib, gift.token)).status).toBe(409);
  });

  it("plants once, serves the valley list and assets, and refuses every later change with 409", async () => {
    const lib = local();
    const gift = await minted(lib);
    await designs(lib, gift.token, "a cherry in blossom");
    const certificate = await plants(lib, gift.token);
    expect(certificate.status).toBe(201);
    const planted = await certificate.json();
    expect(planted).toMatchObject({ status: "planted", landscapeUrl: "/landscape", finderUrl: "/landscape?gift=" + gift.id });
    expect((await plants(lib, gift.token)).status).toBe(409);
    expect((await designs(lib, gift.token, "an oak")).status).toBe(409);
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

  it("tells two overlapping designs apart by the revision each saved", async () => {
    const lib = local();
    const gift = await minted(lib);
    const [oak, willow] = await Promise.all([designs(lib, gift.token, "an oak"), designs(lib, gift.token, "a weeping willow")]);
    const revisions = [(await oak.json()).revision, (await willow.json()).revision].sort();
    expect(revisions).toEqual([1, 2]);
    expect((await plants(lib, gift.token, { ...details, revision: 1 })).status).toBe(409);
    expect((await plants(lib, gift.token, { ...details, revision: 2 })).status).toBe(201);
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
