/* The wire between the relay and a Studio tab, shared by both ends so the
 * limits and message shapes are stated once. */

/** The subprotocol the relay speaks; the host token rides as the second. */
export const SUBPROTOCOL = "telperion.v1";
/** A request body, or a tab's reply without its screenshot, in bytes. */
export const JSON_MAX = 64 * 1024;
/** A screenshot's decoded bytes. */
export const SCREENSHOT_MAX = 256 * 1024;
/** What the tab sends for a judge or a filing: two pictures and their case, or a gap's proof. */
export const ASK_MAX = 2 * 1024 * 1024;
/** How long a tool call waits for the tab. */
export const CALL_TIMEOUT_MS = 25_000;
/** How long a session lives without activity. */
export const SESSION_TTL_MS = 30 * 60_000;
/** How often the tab pings so proxies keep the socket open. */
export const KEEPALIVE_MS = 30_000;

export const LIVE_TOOLS = [
  "begin_tree", "start_tree", "look_at_tree", "tree_causes", "improve_tree", "finish_tree",
  "get_studio_state", "list_presets", "get_parameters", "search_parameters", "get_timeline",
  "select_preset", "set_tree_basics", "apply_patch", "revert_to_step",
  "find_new_tree", "more_like_this", "go_further_out", "claim_tree", "add_research", "remove_research",
  "set_view", "set_scene", "capture_view", "set_tree_metadata", "get_publish_payload", "publish_to_library",
  "try_parameters", "check_tree", "file_engine_gap",
] as const;
export type LiveTool = typeof LIVE_TOOLS[number];

export interface Image { mimeType: string; data: string }
/** Relay to tab. */
export interface Call { type: "call"; id: string; tool: LiveTool; args: Record<string, unknown> }
/** Tab to relay. */
export type Reply =
  | { type: "result"; id: string; ok: true; result: Record<string, unknown>; image?: Image }
  | { type: "result"; id: string; ok: false; error: string };

/** What a session's creation returns to the tab. */
export interface Created { sessionCode: string; hostToken: string; wsUrl: string; mcpUrl: string; expiresAt: number }

// Crockford base32: no I, L, O or U, so a code read aloud survives.
const ALPHABET = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/** Eight symbols, 40 bits, shown as XXXX-XXXX. */
export function newCode(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(5));
  let bits = 0n;
  for (const byte of bytes) bits = (bits << 8n) | BigInt(byte);
  let code = "";
  for (let i = 0; i < 8; i++) code = ALPHABET[Number(bits & 31n)] + code, bits >>= 5n;
  return code.slice(0, 4) + "-" + code.slice(4);
}

/** A code as a person may type it, or null when it cannot be one. */
export function normalizeCode(raw: unknown): string | null {
  if (typeof raw !== "string") return null;
  const plain = raw.toUpperCase().replace(/[\s-]/g, "").replace(/[IL]/g, "1").replace(/O/g, "0");
  if (!/^[0-9A-HJKMNP-TV-Z]{8}$/.test(plain)) return null;
  return plain.slice(0, 4) + "-" + plain.slice(4);
}

/** Decoded bytes of base64 text. */
export function base64Bytes(data: string): number {
  const padding = data.endsWith("==") ? 2 : data.endsWith("=") ? 1 : 0;
  return Math.floor(data.length * 3 / 4) - padding;
}

export const byteLength = (text: string) => new TextEncoder().encode(text).length;
