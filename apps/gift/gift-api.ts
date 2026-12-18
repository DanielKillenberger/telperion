/* The gift page's calls to `library/gifts.ts`, typed as the server answers. */
import type { Family } from "telperion";

/** Where the face sits on the trunk, in the tree's metres and radians. */
export interface Carving {
  yMin: number;
  yMax: number;
  yaw: number;
  halfAngle: number;
  relief: number;
  burn: number;
}

export interface GiftState {
  id: string;
  status: "unused" | "draft" | "planted";
  slotIndex: number;
  turnsLeft: number;
  /** Bumped by every saved design; planting names the one it grew. */
  revision: number;
  species: string | null;
  family: Family | null;
  seed: number;
  age: number | null;
  carving: Carving | null;
  clue: string;
  recipientName: string;
  dedication: string;
  previewUrl: string | null;
  faceUrl: string | null;
  landscapeUrl: string | null;
  finderUrl: string | null;
}

export interface Designed extends GiftState {
  reply: string;
  offline: boolean;
}

export class GiftError extends Error {
  constructor(message: string, readonly status: number) { super(message); }
}

async function call<T>(path: string, init?: RequestInit): Promise<T> {
  let response: Response;
  try { response = await fetch("/api/gifts/" + path, init); }
  catch { throw new GiftError("The forest is out of reach. Check your connection and try again.", 0); }
  const body = await response.json().catch(() => ({})) as { error?: string };
  if (!response.ok) throw new GiftError(body.error ?? `Something went wrong (${response.status})`, response.status);
  return body as T;
}

export const loadGift = (token: string) => call<GiftState>(encodeURIComponent(token));

export const designGift = (token: string, words: string) => call<Designed>(`${encodeURIComponent(token)}/design`, {
  method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ words }),
});

/** Plants the designed tree: the details, the carving map and a snapshot,
 *  framed by two byte lengths as the server reads them. */
export function plantGift(token: string,
  details: { carving: Carving; recipientName: string; dedication: string; revision: number },
  face: Uint8Array, snapshot: Uint8Array | null) {
  const json = new TextEncoder().encode(JSON.stringify(details));
  const parts = [json, face, ...(snapshot ? [snapshot] : [])].map(part => part.slice().buffer);
  return call<GiftState>(`${encodeURIComponent(token)}/plant`, {
    method: "POST", body: new Blob(parts),
    headers: { "X-Gift-Json-Bytes": String(json.length), "X-Gift-Face-Bytes": String(face.length) },
  });
}

/** The token in a `/gift/<token>` path, or null. */
export function tokenOf(pathname: string): string | null {
  const match = /^\/gift\/([A-Za-z0-9_-]{43})\/?$/.exec(pathname);
  return match ? match[1] : null;
}
