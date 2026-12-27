import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, expect, it, vi } from "vitest";
import { PRESETS, presetById } from "telperion";
import { presetToParams, toFamily } from "@telperion/render/family";
import { decodeMap } from "../gift/face";
import { Trees } from "./LookControls";
import { focusCarving, plantedTree, portraitFor, remoteKey, showCarving } from "./planted-tree";
import { decodeRoute, encodeRoute, routeFromStudioState } from "./router";

vi.mock("../gift/face", () => ({ decodeMap: vi.fn() }));
afterEach(() => { vi.unstubAllGlobals(); vi.resetAllMocks(); });

const id = "c85fa48e-4574-48c5-a279-02f0898098df";
const path = "/tree/gift/" + id;
const faceUrl = "/api/gifts/assets/" + id + "/face.webp";
const carving = { yMin: 1, yMax: 2, yaw: 0, halfAngle: 1, relief: 0.9, burn: 0.2 };
const map = new Uint8Array([1, 2, 3, 255]);
const favoriteTree = "silver-birch";
const familyJson = presetToParams(presetById(favoriteTree)).family;
familyJson.surface.flareRadius = 4.2;
familyJson.age = 34;
familyJson.skeleton.seed = 42;
const record = { id, favoriteTree, familyJson, carving, recipientName: "Jules", seed: 42, age: 34, faceUrl };

it("opens just the planted family, keeps its edits relative to the gift and leaves it out of the picker", async () => {
  const request = vi.fn(async () => Response.json(record));
  vi.stubGlobal("fetch", request);
  vi.mocked(decodeMap).mockResolvedValue(map);
  const { signal } = new AbortController();
  const { params, gift } = await plantedTree(id, signal);
  expect(request).toHaveBeenCalledExactlyOnceWith("/api/gifts/planted/" + id, { signal });
  expect(decodeMap).toHaveBeenCalledExactlyOnceWith(faceUrl);
  expect(toFamily(params)).toEqual(familyJson);
  expect(params.library).toBeUndefined();
  expect(gift).toEqual({ id, map, carving, name: "Jules’s tree" });
  const state = routeFromStudioState({
    params, tab: "Scene", view: "whole", wind: 0, colliders: false, panelHidden: false,
    giftId: id, communityId: null, look: null, baselineFamily: params.family,
    explorerIds: [], explorerWeights: [], twoTreesPair: null,
  });
  expect(encodeRoute(state, { seed: 42, age: 34 })).toBe(path + "?tab=scene");
  const picker = renderToStaticMarkup(createElement(Trees, {
    state: { opened: null, error: null, dismiss: vi.fn() }, params, apply: vi.fn(), select: vi.fn(), count: 1,
  }));
  expect(picker.match(/class="portrait"/g)).toHaveLength(PRESETS.length);
  expect(picker).not.toContain(id);
  expect(picker).not.toContain("Jules");
});

it("refuses a gift whose seed or age is not its family's", async () => {
  vi.mocked(decodeMap).mockResolvedValue(map);
  for (const [wrong, why] of [[{ seed: 43 }, '"seed" is 43'], [{ age: 35 }, '"age" is 35']] as const) {
    vi.stubGlobal("fetch", async () => Response.json({ ...record, ...wrong }));
    await expect(plantedTree(id, new AbortController().signal)).rejects.toThrow(why);
  }
});

it("never falls back to a library lookup or requests a face on a missing or unplanted gift", async () => {
  const request = vi.fn(async () => new Response(null, { status: 404 }));
  vi.stubGlobal("fetch", request);
  await expect(plantedTree(id, new AbortController().signal)).rejects.toThrow("unavailable");
  expect(request).toHaveBeenCalledTimes(1);
  expect(decodeMap).not.toHaveBeenCalled();
});

it("discards a portrait that finishes decoding after navigation", async () => {
  const task = new AbortController();
  vi.stubGlobal("fetch", async () => Response.json(record));
  vi.mocked(decodeMap).mockImplementation(async () => { task.abort(); return map; });
  await expect(plantedTree(id, task.signal)).rejects.toMatchObject({ name: "AbortError" });
});

it.each(["/tree/norway-spruce", "/blend", "/two-trees", "/tree/gift/another"])(
  "releases the carving when leaving the gift for %s", next => {
    const stage = { setTrunkCarving: vi.fn(), clearTrunkCarving: vi.fn(), look: vi.fn(),
      trunkAt: vi.fn(() => ({ x: 1, z: 2, radius: 0.4 })) };
    const route = decodeRoute(path, "").route;
    const gift = { id, carving, map, name: "Gift tree" };
    expect(remoteKey(route)).not.toBe(remoteKey(decodeRoute("/", "?tree=" + id).route));
    const portrait = portraitFor(route, gift)!;
    const release = showCarving(stage, portrait);
    expect(stage.setTrunkCarving).toHaveBeenCalledExactlyOnceWith(map, 1, 2, 0, 1, 0.9, 0.2);
    expect(stage.look).not.toHaveBeenCalled();
    focusCarving(stage, portrait.carving, false);
    expect(stage.trunkAt).toHaveBeenCalledWith(1.5);
    expect(stage.look).toHaveBeenCalledWith(expect.objectContaining({ target: [1, 1.5, 2] }));
    expect(portraitFor(decodeRoute(next, "").route, gift)).toBeUndefined();
    release();
    expect(stage.clearTrunkCarving).toHaveBeenCalledOnce();
  },
);
