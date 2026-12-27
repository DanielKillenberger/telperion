/* ------------------------------------------------------------------ *
 * GIFT TREES IN THE VALLEY
 *
 * Trees planted through a gift (`apps/gift`, `library/gifts.ts`) stand
 * in the valley's reserved clearings, grown from their own stored family
 * beside the native trees and turned so the face in their bark looks
 * toward the flight path. Nothing marks them: a visitor finds them or
 * walks past. A valley that cannot reach the list grows without them.
 * ------------------------------------------------------------------ */
import { WebForestRenderer } from "@telperion/render/bindings";
import { openTree } from "@telperion/render/module";
import type { Family } from "telperion";
import { wire } from "telperion/internal/wire";
import { decodeMap } from "../gift/face";
import type { Carving } from "../gift/gift-api";
import type { LandscapeTreeSpec } from "./landscape-tour";

export interface ValleyGift {
  readonly id: string;
  readonly slotIndex: number;
  readonly familyJson: Family;
  readonly seed: number;
  readonly age: number;
  readonly carving: Carving;
  readonly faceUrl: string;
  readonly recipientName: string;
  readonly dedication: string;
}

/** A gift tree as the valley grows it: its family as wire JSON and where it stands. */
export interface PlacedGift {
  readonly gift: ValleyGift;
  readonly family: string;
  readonly placement: [x: number, y: number, z: number, yaw: number];
}

const finite = (...values: unknown[]) => values.every(v => typeof v === "number" && Number.isFinite(v));

function valid(raw: unknown): raw is ValleyGift {
  const g = raw as ValleyGift | null;
  const c = g?.carving;
  return !!g && typeof g.id === "string" && Number.isInteger(g.slotIndex) && finite(g.seed, g.age) &&
    !!g.familyJson && typeof g.familyJson === "object" && typeof g.faceUrl === "string" &&
    g.faceUrl.startsWith("/api/gifts/assets/") && !!c &&
    finite(c.yMin, c.yMax, c.yaw, c.halfAngle, c.relief, c.burn);
}

/** The planted gifts, or none when the list is out of reach. */
export async function fetchGifts(signal?: AbortSignal, fresh = false): Promise<ValleyGift[]> {
  try {
    // A finder link often follows a planting by seconds: it asks again rather
    // than trust the minute the list may sit in the browser's cache.
    const response = await fetch("/api/landscape/gifts", { signal, cache: fresh ? "no-cache" : "default" });
    if (!response.ok) return [];
    const body = await response.json() as { gifts?: unknown[] };
    return Array.isArray(body.gifts) ? body.gifts.filter(valid) : [];
  } catch {
    return [];
  }
}

/** Each gift in its clearing, turned so its carving faces the flight path. */
export function placeGifts(gifts: readonly ValleyGift[]): PlacedGift[] {
  const clearings = JSON.parse(WebForestRenderer.landscapeGiftClearingsJson()) as
    { x: number; y: number; z: number; facing: number }[];
  const placed: PlacedGift[] = [];
  for (const gift of gifts) {
    const clearing = clearings[gift.slotIndex];
    if (!clearing) continue;
    let family: string;
    try { family = wire(openTree({ family: gift.familyJson, seed: gift.seed, age: gift.age })); } catch (error) {
      console.warn(`Gift tree ${gift.id} could not be opened`, error);
      continue;
    }
    // A tree turned by `yaw` shows its carving at world angle `carving.yaw − yaw`.
    placed.push({ gift, family, placement: [clearing.x, clearing.y, clearing.z, gift.carving.yaw - clearing.facing] });
  }
  return placed;
}

/** The native trees nearest each gift, up to `most` within `reach` metres,
 *  as indices into `specs`: the crowns a gift tree grows up beneath. */
export function giftNeighbors(placed: readonly PlacedGift[], specs: readonly LandscapeTreeSpec[],
  reach = 25, most = 8): number[][] {
  return placed.map(({ placement: [x, , z] }) => specs
    .map((spec, index) => ({ index, distance: Math.hypot(spec.x - x, spec.z - z) }))
    .filter(n => n.distance <= reach)
    .sort((a, b) => a.distance - b.distance)
    .slice(0, most)
    .map(n => n.index));
}

/** Cuts a gift's face into the trunk of forest tree `treeId`. A face that
 *  cannot be fetched leaves the bark plain; the tree still stands. */
export async function carveGift(renderer: WebForestRenderer, treeId: number, gift: ValleyGift,
  isCurrent: () => boolean): Promise<void> {
  try {
    const map = await decodeMap(gift.faceUrl);
    if (!isCurrent()) return;
    const c = gift.carving;
    renderer.setTreeTrunkCarving(treeId, map, c.yMin, c.yMax, c.yaw, c.halfAngle, c.relief, c.burn);
  } catch (error) {
    console.warn("A gift tree's carving could not be shown", error);
  }
}

/** Where a gift stands, for the finder: the clearing's ground point and
 *  the world angle its carving faces. */
export function giftSpot(gift: ValleyGift): { x: number; y: number; z: number; facing: number } | null {
  const clearings = JSON.parse(WebForestRenderer.landscapeGiftClearingsJson()) as
    { x: number; y: number; z: number; facing: number }[];
  return clearings[gift.slotIndex] ?? null;
}

/** The pose that stands a viewer in front of a gift's face. */
export function facePose(spot: { x: number; y: number; z: number; facing: number }, carving: Carving) {
  const height = (carving.yMin + carving.yMax) / 2;
  const distance = Math.max(2.25, 3.5 * (carving.yMax - carving.yMin));
  return {
    position: [spot.x + distance * Math.cos(spot.facing), spot.y + height + distance * 0.12,
      spot.z + distance * Math.sin(spot.facing)] as [number, number, number],
    target: [spot.x, spot.y + height, spot.z] as [number, number, number],
  };
}
