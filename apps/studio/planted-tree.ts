import { presetById, type Family } from "telperion";
import { presetToParams } from "@telperion/render/family";
import { loadModule, openTree } from "@telperion/render/module";
import { orbitOf } from "@telperion/render/orbit";
import type { GrowerParams } from "@telperion/render/params";
import type { Stage } from "@telperion/render/rust-stage";
import { decodeMap } from "../gift/face";
import type { Carving } from "../gift/gift-api";
import type { StudioRoute } from "./router";
import { asPublished } from "./trees";

interface PlantedTree {
  id: string;
  recipientName: string;
  favoriteTree: string;
  familyJson: Family;
  seed: number;
  age: number;
  carving: Carving;
  faceUrl: string;
}

export interface Gift {
  id: string;
  name: string;
  carving: Carving;
  map: Uint8Array;
}

export interface RemoteTree {
  params: GrowerParams;
  gift?: Gift;
}

// A gift and a Library entry can have the same UUID. Only the latter
// may ever be looked up as a Library tree.
export function remoteKey(route: StudioRoute) {
  if (route.mode !== "tree") return null;
  return route.giftId ? "gift/" + route.giftId : route.communityId;
}

export async function plantedTree(id: string, signal: AbortSignal): Promise<RemoteTree> {
  const result = await fetch("/api/gifts/planted/" + encodeURIComponent(id), { signal });
  if (!result.ok) throw Error("This gift tree is unavailable");
  const tree: PlantedTree = await result.json();
  if (tree.id !== id || !tree.faceUrl.startsWith("/api/gifts/assets/")) throw Error("Invalid gift tree");
  const base = presetToParams(presetById(tree.favoriteTree));
  await loadModule();
  const family = openTree({ family: tree.familyJson, seed: tree.seed, age: tree.age });
  const map = await decodeMap(tree.faceUrl);
  signal.throwIfAborted();
  const name = tree.recipientName ? `${tree.recipientName}’s tree` : "Gift tree";
  return { params: { ...base, family, seed: tree.seed, ...asPublished(tree.familyJson) }, gift: { id, name, map, carving: tree.carving } };
}

export function portraitFor(route: StudioRoute, gift?: Gift) {
  return route.mode === "tree" && route.giftId === gift?.id ? gift : undefined;
}

export function showCarving(stage: Pick<Stage, "setTrunkCarving" | "clearTrunkCarving">, gift: Gift) {
  const { yMin, yMax, yaw, halfAngle, relief, burn } = gift.carving;
  stage.setTrunkCarving(gift.map, yMin, yMax, yaw, halfAngle, relief, burn);
  return () => stage.clearTrunkCarving();
}

export function focusCarving(stage: Pick<Stage, "look" | "trunkAt">, { yMin, yMax, yaw }: Carving, tall: boolean) {
  const height = (yMin + yMax) / 2;
  const trunk = stage.trunkAt(height);
  if (!trunk) return;
  const { x, z, radius } = trunk;
  const distance = Math.max(0.65, (yMax - yMin) * 1.95 + radius) * (tall ? 1.65 : 1);
  stage.look(orbitOf(
    [x + distance * Math.cos(yaw), height + distance * 0.12, z + distance * Math.sin(yaw)],
    [x, height, z],
  ));
}
