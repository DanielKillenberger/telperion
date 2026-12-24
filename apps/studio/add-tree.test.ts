import { describe, expect, it, vi } from "vitest";
import { presetById } from "telperion";
import { presetToParams } from "@telperion/render/family";
import { provenance, submission } from "../../library/schema";
import { data } from "../../tests/fixtures/library-env";
import { LICENCE, LICENCES, maker, origin, remember, trouble, unchanged } from "./add-tree";
import { transfer } from "./Explorer";
import { publish, Refused } from "./publish";
import { sameEntry } from "./trees";
import { blend, spaceOf } from "./tree-space";

const beech = presetToParams(presetById("european-beech"));

/** What the library itself says to a tree it does not take. */
function said(change: object) {
  try { submission({ ...data, ...change }); } catch (error) { return error; }
  throw Error("The library took it");
}

describe("adding a tree", () => {
  it("puts each of the library's refusals beside its field, with what to do next", () => {
    for (const [change, at] of [
      [{ common_name: "" }, "name"], [{ author: "" }, "author"], [{ licence: "" }, "licence"],
      [{ scientific_name: "x".repeat(200) }, "species"], [{ tags: Array(13).fill("a") }, "tags"],
      [{ provenance: { ...data.provenance, notes: "x".repeat(5000) } }, "notes"],
      [{ provenance: { ...data.provenance, sources: ["my garden"] } }, "sources"],
      [{ params_revision: "older" }, "send"],
    ] as const) {
      const { at: place, say } = trouble(said(change), true);
      expect(place, JSON.stringify(change)).toBe(at);
      expect(say).not.toMatch(/^Invalid|was not added/);
    }
  });

  it("tells a lost connection, a failed check, the hourly limit and a silent library apart", () => {
    expect(trouble(new Refused("Publishing is offline.", 0), true).say).toContain("connection was lost");
    expect(trouble(new Refused("Human check failed", 403), true)).toMatchObject({ at: "human" });
    expect(trouble(new Refused("Too many", 429, 1500), true).say).toContain("in 25 minutes");
    expect(trouble(new Refused("Too many", 429, 86400), true).say).toContain("in 24 hours");
    expect(trouble(new Refused("Library unavailable", 503), true).say).toContain("not answering");
    expect(trouble(Error("Something new"), true).say).toContain("Something new");
  });

  it("remembers the maker and the licence on this device, or asks again", () => {
    const kept = new Map<string, string>();
    const store = () => ({ getItem: (k: string) => kept.get(k) ?? null, setItem: (k: string, v: string) => void kept.set(k, v) }) as unknown as Storage;
    expect(maker(store)).toEqual({ author: "", licence: LICENCE });
    remember({ author: "Mira", licence: "CC0 1.0" }, store);
    expect(maker(store)).toEqual({ author: "Mira", licence: "CC0 1.0" });
    const closed = () => { throw Error("No storage"); };
    remember({ author: "Mira", licence: "CC0 1.0" }, closed);
    expect(maker(closed)).toEqual({ author: "", licence: LICENCE });
    expect(LICENCES[LICENCE]).toBeTruthy();
  });

  it("fills in where the tree came from, in words the library takes", () => {
    const library = { name: "Copper oak", author: "Alba", licence: "CC0 1.0", provenance: { notes: "", sources: [], citations: {} } };
    const link = "https://telperion.test/?tree=1";
    expect(origin(beech, null, "")).toEqual({ scientific_name: "Fagus sylvatica", tags: ["european-beech"], notes: "Started from European beech.", sources: [] });
    expect(origin(presetToParams(presetById("telperion")), null, "").scientific_name).toBe("");
    expect(origin(beech, ["Silver birch", "Scots pine"], "").notes).toBe("Blended from Silver birch, Scots pine.");
    // A blend taken into the editor stands on its first tree, and is not that tree.
    // These two share every wood row, so no citation tells of the blend.
    const mixed = blend(spaceOf([beech.family, presetToParams(presetById("telperion")).family]), [0.5, 0.5], 1);
    transfer({ names: ["European beech", "Telperion"], weights: [0.5, 0.5], params: mixed }, taken => {
      const edited = { ...taken, family: { ...taken.family, age: 60 } };
      expect(origin(edited, null, "")).toEqual({ scientific_name: "", tags: ["blend"], notes: "Blended from European beech 50% & Telperion 50%.", sources: [] });
    });
    const { notes, sources } = origin({ ...beech, library }, null, link);
    expect(provenance({ notes, sources, citations: {} })).toMatchObject({ notes: "Started from Copper oak by Alba (CC0 1.0).", sources: [link] });
  });

  it("offers a tree once its shape has changed", () => {
    expect(unchanged(beech)).toContain("our European beech as it comes");
    const library = { name: "Copper oak", author: "Alba", licence: "CC0 1.0", provenance: { notes: "", sources: [], citations: {} } };
    expect(unchanged({ ...beech, library })).toContain("“Copper oak” by Alba is in the library already");
    const family = structuredClone(beech.family);
    family.traits.form.shootMaxM += 0.1;
    expect(unchanged({ ...beech, family })).toBeNull();
  });

  it("knows a library entry by who made it and what it grows, whatever was changed since", () => {
    const library = { name: "Copper oak", author: "Alba", licence: "CC0 1.0", provenance: { notes: "", sources: ["https://example.org"], citations: {} } };
    const copper = { ...beech, library };
    expect(sameEntry(copper, structuredClone({ ...copper, seed: 9, family: { ...beech.family, age: 12 } }))).toBe(true);
    // The same tree under another name is another entry, and so is another tree under this one.
    expect(sameEntry(copper, { ...copper, library: { ...library, name: "Red oak" } })).toBe(false);
    expect(sameEntry(copper, { ...copper, preset: { ...beech.preset, age: 12 } })).toBe(false);
    expect(sameEntry(beech, beech)).toBe(false);
  });

  it("carries the library's status and wait out of a refused post", async () => {
    const send = vi.fn().mockResolvedValue(Response.json({ error: "Too many" }, { status: 429, headers: { "Retry-After": "120" } }));
    const job = vi.fn().mockResolvedValue({ blob: new Blob(["x"], { type: "image/webp" }), buildMs: 1 });
    const fields = { common_name: "a", scientific_name: "", tags: [], author: "b", licence: "c", summary: "", notes: "", sources: [], citations: {} };
    const add = () => publish(beech, fields, "token", new AbortController().signal, { send, job });
    await expect(add()).rejects.toMatchObject({ status: 429, retry: 120 });
    send.mockRejectedValue(TypeError("fetch failed"));
    await expect(add()).rejects.toMatchObject({ status: 0 });
    // The headers came, the answer did not.
    const cut = new ReadableStream({ start: at => at.error(TypeError("network error")) });
    send.mockResolvedValue(new Response(cut, { headers: { "Content-Type": "application/json" } }));
    await expect(add()).rejects.toMatchObject({ status: 0 });
  });
});
