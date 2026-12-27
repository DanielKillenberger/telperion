import { afterEach, describe, expect, it, vi } from "vitest";
import { presetById } from "telperion/presets";
import { facePose, fetchGifts, giftNeighbors, type PlacedGift, type ValleyGift } from "./landscape-gifts";
import type { LandscapeTreeSpec } from "./landscape-tour";

const carving = { yMin: 0.9, yMax: 1.6, yaw: 0.5, halfAngle: 0.8, relief: 0.8, burn: 0.3 };
const gift: ValleyGift = {
  id: "0f8fad5b-d9cb-469f-a165-70867728950e", slotIndex: 3, familyJson: presetById("silver-birch"), seed: 7, age: 40,
  carving, faceUrl: "/api/gifts/assets/x-face-y.webp", recipientName: "", dedication: "",
};

afterEach(() => vi.unstubAllGlobals());

describe("valley gifts", () => {
  it("keeps only well-formed gifts and grows none when the list is out of reach", async () => {
    vi.stubGlobal("fetch", vi.fn(async () => Response.json({ gifts: [gift, { ...gift, faceUrl: "https://evil.example/x.webp" },
      { ...gift, carving: { ...carving, yaw: "north" } }, null] })));
    expect(await fetchGifts()).toEqual([gift]);
    vi.stubGlobal("fetch", vi.fn(async () => { throw new TypeError("offline"); }));
    expect(await fetchGifts()).toEqual([]);
    vi.stubGlobal("fetch", vi.fn(async () => new Response("no", { status: 503 })));
    expect(await fetchGifts()).toEqual([]);
  });

  it("asks past the browser's cache for a finder link, and through it otherwise", async () => {
    const fetch = vi.fn(async () => Response.json({ gifts: [] }));
    vi.stubGlobal("fetch", fetch);
    await fetchGifts(undefined, true);
    await fetchGifts();
    const modes = (fetch.mock.calls as unknown as [string, RequestInit][]).map(([, init]) => init.cache);
    expect(modes).toEqual(["no-cache", "default"]);
  });

  it("shades a gift under its nearest native crowns only", () => {
    const spec = (x: number, z: number) => ({ x, y: 0, z, yaw: 0, seed: 1, age: 30, stand: "knoll" }) as LandscapeTreeSpec;
    const specs = [spec(100, 0), spec(3, 4), spec(0, 20), spec(30, 0)];
    const placed = [{ gift, family: "{}", placement: [0, 0, 0, 0] }] as PlacedGift[];
    expect(giftNeighbors(placed, specs)).toEqual([[1, 2]]);
    expect(giftNeighbors(placed, specs, 25, 1)).toEqual([[1]]);
  });

  it("stands a viewer in front of the face, looking at it", () => {
    const pose = facePose({ x: 10, y: 5, z: -4, facing: Math.PI / 2 }, carving);
    expect(pose.target).toEqual([10, 6.25, -4]);
    expect(pose.position[0]).toBeCloseTo(10);
    expect(pose.position[2]).toBeCloseTo(-4 + 2.45);
  });
});
