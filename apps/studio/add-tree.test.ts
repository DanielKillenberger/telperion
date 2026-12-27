import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { loadModule } from "@telperion/render/module";
import { presetById } from "telperion";
import { presetToParams } from "@telperion/render/family";
import { provenance, submission } from "../../library/schema";
import { data } from "../../tests/fixtures/library-env";
import { claim, maker, origin, remember, trouble, unchanged } from "./add-tree";
import { transfer } from "./Explorer";
import { publish, Refused } from "./publish";
import { asFound } from "./explore/finds";
import { fromKept } from "./explore/kept";
import { far, near } from "./explore/steps";
import { entryOf, recipe } from "./trees";
import { blend, spaceOf } from "./tree-space";

// The core blends, in the renderer's module.
beforeAll(loadModule);

const beech = presetToParams(presetById("european-beech"));
const library = { id: "1", name: "Copper oak", author: "Alba", licence: "CC0 1.0", provenance: { notes: "", sources: [], citations: {} } };

afterEach(() => { vi.unstubAllGlobals(); });

/** What the library itself says to a tree it does not take. */
function said(change: object) {
  try { submission({ ...data, ...change }); } catch (error) { return error; }
  throw Error("The library took it");
}

describe("adding a tree", () => {
  it("puts each of the library's refusals beside its field, with what to do next", () => {
    for (const [change, at] of [
      [{ common_name: "" }, "name"], [{ author: "" }, "author"],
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

  it("remembers the maker on this device, or asks again, and never an old choice of licence", () => {
    const kept = new Map<string, string>();
    const store = () => ({ getItem: (k: string) => kept.get(k) ?? null, setItem: (k: string, v: string) => void kept.set(k, v) }) as unknown as Storage;
    expect(maker(store)).toEqual({ author: "" });
    kept.set("telperion.maker.v1", JSON.stringify({ author: "Mira", licence: "CC BY 4.0" }));
    expect(maker(store)).toEqual({ author: "Mira" });
    remember({ author: "Alba" }, store);
    expect([...kept.values()]).toEqual(['{"author":"Alba"}']);
    const closed = () => { throw Error("No storage"); };
    remember({ author: "Mira" }, closed);
    expect(maker(closed)).toEqual({ author: "" });
  });

  it("fills in where the tree came from, in words the library takes", () => {
    vi.stubGlobal("location", { origin: "https://telperion.test" });
    expect(origin(beech, null)).toEqual({ scientific_name: "Fagus sylvatica", tags: ["european-beech"], notes: "Started from European beech.", sources: [] });
    expect(origin(presetToParams(presetById("telperion")), null).scientific_name).toBe("");
    expect(origin(beech, ["Silver birch", "Scots pine"]).notes).toBe("Blended from Silver birch, Scots pine.");
    // A blend taken into the editor stands on its first tree, and is not that tree.
    // These two share every wood row, so no citation tells of the blend.
    const mixed = blend(spaceOf([beech.family, presetToParams(presetById("telperion")).family]), [0.5, 0.5], 1);
    transfer({ names: ["European beech", "Telperion"], weights: [0.5, 0.5], params: mixed }, taken => {
      const edited = { ...taken, family: { ...taken.family, age: 60 } };
      expect(origin(edited, null)).toEqual({ scientific_name: "", tags: ["blend"], notes: "Blended from European beech 50% & Telperion 50%.", sources: [] });
    });
    // One whose maker asked to be named goes on naming them and their licence.
    expect(origin({ ...beech, library: { ...library, licence: "CC BY 4.0" } }, null).notes).toBe("Started from Copper oak by Alba (CC BY 4.0).");
    expect(claim({ ...beech, seed: 9, library: { ...library, licence: "CC BY 4.0" } }, "Lantern", "Mira"))
      .toMatchObject({ common_name: "Lantern", author: "Mira", notes: "Started from Copper oak by Alba (CC BY 4.0).", sources: ["https://telperion.test/?tree=1"] });
    // So does a tree some steps on from it, claimed or shaped by hand.
    const theirs = { ...beech, library: { ...library, licence: "CC BY 4.0" } }, on = far(near(theirs, [], 3), [], 5, 4);
    expect(on.library).toBeUndefined();
    for (const next of [on, { ...on, seed: 9 }, asFound(on), fromKept({ key: "t_1", recipe: recipe(on), seed: 9, age: 9, picture: "", at: 1, from: on.from }).params])
      for (const { notes, sources } of [claim(next, "Lantern", "Mira"), origin(next, null)])
        expect({ notes, sources }).toEqual({ notes: "Started from Copper oak by Alba (CC BY 4.0).", sources: ["https://telperion.test/?tree=1"] });
    expect(claim(beech, "Lantern", "Mira")).toMatchObject({ notes: "Found in the explorer.", sources: [] });
    const { notes, sources } = origin({ ...beech, library }, null);
    expect(provenance({ notes, sources, citations: {} })).toMatchObject({ notes: "Started from Copper oak by Alba (CC0 1.0).", sources: ["https://telperion.test/?tree=1"] });
  });

  it("offers a tree once its shape has changed", () => {
    expect(unchanged(beech)).toContain("our European beech as it comes");
    expect(unchanged({ ...beech, library })).toContain("“Copper oak” by Alba is in the library already");
    const family = structuredClone(beech.family);
    family.traits.form.shootMaxM += 0.1;
    expect(unchanged({ ...beech, family })).toBeNull();
  });

  it("knows a library entry as it was published, whatever was changed since", () => {
    const copper = { ...beech, library };
    expect(entryOf({ ...copper, seed: 9, family: { ...beech.family, age: 12 } })).toEqual(copper);
  });

  it("carries the library's status and wait out of a refused post", async () => {
    const send = vi.fn().mockResolvedValue(Response.json({ error: "Too many" }, { status: 429, headers: { "Retry-After": "120" } }));
    const job = vi.fn().mockResolvedValue({ blob: new Blob(["x"], { type: "image/webp" }), buildMs: 1 });
    const fields = { common_name: "a", scientific_name: "", tags: [], author: "b", summary: "", notes: "", sources: [], citations: {} };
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
