// CHNL invite format. Keep both the relay host and socket path fixed.
// A fragment key must never become part of a network address.
import { fromBase64Url } from "./encoding";

export const PSK_BYTES = 16, LEGACY_PSK_BYTES = 32;
export const isValidPskBytes = (key: Uint8Array) => key.length === PSK_BYTES || key.length === LEGACY_PSK_BYTES;
export const isValidChannelId = (id: string) =>
  /^(?:[a-z]{3,12}-[a-z]{3,12}-[0-9a-hjkmnp-tv-z]{3}|[A-Za-z0-9_-]{16})$/.test(id);

export function parseInvite(value: unknown) {
  if (typeof value !== "string") return null;
  const match = /^https:\/\/chnl\.dev\/([^/#?]+)#([\w-]{22}|[\w-]{43})$/.exec(value);
  if (!match || !isValidChannelId(match[1])) return null;
  try {
    return { channelId: match[1], psk: fromBase64Url(match[2]) };
  } catch { return null; }
}
