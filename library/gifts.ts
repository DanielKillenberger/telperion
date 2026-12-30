/* ------------------------------------------------------------------ *
 * GIFT TREES
 *
 * An admin mints a one-time token for one of the valley's 16 reserved
 * clearings. Its holder designs a tree in words (at most 100 turns), puts
 * a carved face on its trunk and saves it once. The tree is read-only
 * and optionally visible in /landscape. Only the token's
 * SHA-256 is stored, the designed family is the server's own (a planter
 * never sends parameters), and the raw photo never leaves the browser:
 * only the processed 512 × 512 carving map and a snapshot arrive here.
 * ------------------------------------------------------------------ */

import { parseInvite } from "../apps/gift/chnl/url";
import { openSession } from "./gift-session";
import { applyDesign, DEFAULT_SPECIES, speciesId, type Design } from "./gift-rows";
import { webpSize } from "./gift-webp";
import { admin, loopback, type Env } from "./publish";
import { opener } from "./opener";
import { Refusal, validateFamily } from "./schema";

export const MAX_TURNS = 100;
export const GIFT_SLOTS = 16;
export const TOKEN = /^[A-Za-z0-9_-]{43}$/;
const NO_STORE = { "Cache-Control": "no-store" };
const LIMITS = { json: 16 * 1024, face: 256 * 1024, preview: 512 * 1024 };

type Row = Record<string, string | number | null>;

function base64url(bytes: Uint8Array) {
  return btoa(String.fromCharCode(...bytes)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

async function hash(token: string) {
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(token));
  return Array.from(new Uint8Array(digest), b => b.toString(16).padStart(2, "0")).join("");
}

/** Mint and delete: the admin bearer, or a loopback dev host with no bearer.
 *  A bearer that is not the token is refused, never treated as local. */
async function gate(request: Request, env: Env) {
  if (request.headers.has("Authorization") ? !await admin(request, env) : !loopback(request, env))
    throw new Refusal("Unauthorized", 401);
}

export async function mint(request: Request, env: Env) {
  await gate(request, env);
  const token = base64url(crypto.getRandomValues(new Uint8Array(32)));
  const id = crypto.randomUUID();
  const seed = crypto.getRandomValues(new Uint32Array(1))[0];
  const now = Date.now();
  const slots = JSON.stringify(Array.from({ length: GIFT_SLOTS }, (_, i) => i));
  const row = await env.DB.prepare(`INSERT INTO gifts (id,token_hash,status,slot_index,seed,created_at,updated_at)
    SELECT ?,?,'unused',value,?,?,? FROM json_each(?) WHERE value NOT IN (SELECT slot_index FROM gifts)
    ORDER BY value LIMIT 1 RETURNING slot_index`).bind(id, await hash(token), seed, now, now, slots).first();
  if (!row) throw new Refusal("Every valley clearing already holds a gift", 409);
  const url = new URL("/gift/" + token, request.url).href;
  return Response.json({ id, token, url, slotIndex: Number(row.slot_index) }, { status: 201, headers: NO_STORE });
}

export async function removeGift(request: Request, env: Env, id: string) {
  await gate(request, env);
  const row = await env.DB.prepare("DELETE FROM gifts WHERE id=? RETURNING face_key,preview_key").bind(id).first();
  if (!row) return Response.json({ error: "Gift unavailable" }, { status: 404 });
  for (const key of [row.face_key, row.preview_key]) if (key) await env.THUMBS.delete(String(key));
  return new Response(null, { status: 204 });
}

async function find(env: Env, token: string): Promise<Row> {
  const row = await env.DB.prepare("SELECT * FROM gifts WHERE token_hash=?").bind(await hash(token)).first();
  if (!row) throw new Refusal("Gift unavailable", 404);
  return row;
}

const assetUrl = (key: unknown) => key ? "/api/gifts/assets/" + String(key).slice("gifts/".length) : null;
const parsed = (json: unknown) => json == null ? null : JSON.parse(String(json));
/** A gift's family by the core, whole in today's parameters, or refused with its reason. */
async function opened(family: unknown, seed: number, age: number, status: number) {
  const engine = await opener();
  try { return engine.open({ family, seed, age }); }
  catch (error) { throw new Refusal("This tree cannot be opened: " + (error as Error).message, status); }
}
// A draft can be older than the rows this release added.
const familyOf = async (row: Record<string, unknown>) => row.family_json == null ? null :
  opened(parsed(row.family_json), Number(row.seed), Number(row.age), 500);

/** A gift as its holder sees it: never its hash, never another gift. */
async function view(row: Row) {
  const inLandscape = Boolean(row.in_landscape);
  const listed = row.status === "planted" && inLandscape;
  return {
    id: row.id, status: row.status, slotIndex: Number(row.slot_index),
    turnsLeft: MAX_TURNS - Number(row.design_turns), revision: Number(row.revision), species: row.favorite_tree || null,
    family: await familyOf(row), seed: Number(row.seed), age: row.age == null ? null : Number(row.age),
    carving: parsed(row.carving_json), clue: row.clue, recipientName: row.recipient_name, dedication: row.dedication,
    previewUrl: assetUrl(row.preview_key), faceUrl: assetUrl(row.face_key),
    inLandscape, landscapeUrl: listed ? "/landscape" : null, finderUrl: listed ? "/landscape?gift=" + row.id : null,
  };
}

export async function giftState(env: Env, token: string) {
  return Response.json(await view(await find(env, token)), { headers: NO_STORE });
}

/** The body, refused past `max` bytes before it is all read. */
export async function capped(request: Request, max: number) {
  const bytes = new Uint8Array(max);
  let used = 0;
  const reader = request.body?.getReader();
  for (;;) {
    const chunk = reader && await reader.read();
    if (!chunk || chunk.done) break;
    if (used + chunk.value.length > max) { void reader!.cancel(); throw new Refusal("Request too large", 413); }
    bytes.set(chunk.value, used);
    used += chunk.value.length;
  }
  return bytes.subarray(0, used);
}

export function json(bytes: Uint8Array): Record<string, unknown> {
  try {
    const value = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
    if (value && typeof value === "object" && !Array.isArray(value)) return value;
  } catch { /* refused below */ }
  throw new Refusal("Invalid JSON");
}

export function words(value: unknown, field: string, max: number) {
  if (value === undefined || value === null) return "";
  // eslint-disable-next-line no-control-regex
  if (typeof value !== "string" || value.length > max || /[\u0000-\u0008\u000b-\u001f\u007f]/.test(value))
    throw new Refusal("Invalid " + field);
  return value.trim();
}

export async function assignChannel(request: Request, env: Env, id: string) {
  if (!await admin(request, env)) throw new Refusal("Unauthorized", 401);
  const { channelUrl } = json(await capped(request, LIMITS.json));
  if (channelUrl !== null && (typeof channelUrl !== "string" || !parseInvite(channelUrl)))
    throw new Refusal("Invalid channel invite");
  const saved = await env.DB.prepare("UPDATE gifts SET chnl_url=?,updated_at=? WHERE id=? AND status!='planted'")
    .bind(channelUrl, Date.now(), id).run();
  if (!saved.meta.changes) {
    const gift = await env.DB.prepare("SELECT id FROM gifts WHERE id=?").bind(id).first();
    if (!gift) throw new Refusal("Gift unavailable", 404);
    throw new Refusal("This tree is already planted", 409);
  }
  return new Response(null, { status: 204, headers: NO_STORE });
}

async function editable(env: Env, token: string) {
  const row = await find(env, token);
  if (row.status === "planted") throw new Refusal("This tree is already planted", 409);
  return row;
}

export async function giftSession(env: Env, token: string) {
  const row = await editable(env, token);
  if (Number(row.design_turns) >= MAX_TURNS) throw new Refusal("No design turns left. Plant your tree.", 429);
  return openSession(env, String(row.id), row.chnl_url);
}

function checkedDesign(input: unknown): Design {
  if (!input || typeof input !== "object" || Array.isArray(input)) throw new Refusal("Invalid design");
  const { species, age, rows, newSpecimen, seed, fromPreset } = input as Design;
  if ((species !== undefined && !speciesId(species)) || (age !== undefined && !Number.isFinite(age)) ||
      (newSpecimen !== undefined && typeof newSpecimen !== "boolean") ||
      (rows !== undefined && (!Array.isArray(rows) || rows.some(r => typeof r?.path !== "string"))) ||
      (fromPreset !== undefined && typeof fromPreset !== "boolean") ||
      !(species || age || seed !== undefined || newSpecimen || rows?.length)) throw new Refusal("Invalid design");
  return { species, age, rows, newSpecimen, seed, fromPreset };
}

/** Rebuild the tree from allowed changes. The client never supplies a
 *  complete family. Moving the carving alone costs no design turn. */
export async function draft(request: Request, env: Env, token: string) {
  const row = await editable(env, token);
  const data = json(await capped(request, LIMITS.json));
  const stale = () => new Refusal("Your tree changed in another window. Reload to see it.", 409);
  if (data.revision !== row.revision) throw stale();
  const carving = data.carving == null ? null : JSON.stringify(carvingWindow(data.carving));
  let saved;
  if (data.design === undefined) {
    if (!carving || !row.family_json) throw new Refusal("Design your tree first");
    saved = await env.DB.prepare(`UPDATE gifts SET carving_json=?,updated_at=?,revision=revision+1
      WHERE id=? AND status='draft' AND revision=? RETURNING *`)
      .bind(carving, Date.now(), row.id, row.revision).first();
  } else {
    if (Number(row.design_turns) >= MAX_TURNS) throw new Refusal("No design turns left. Plant your tree.", 429);
    const { family, species } = applyDesign(checkedDesign(data.design), {
      family: await familyOf(row), seed: Number(row.seed), species: speciesId(row.favorite_tree) ?? DEFAULT_SPECIES,
    });
    await opened(family, family.skeleton.seed, family.age, 400);
    const clue = words(data.clue, "clue", 200) || String(row.clue);
    saved = await env.DB.prepare(`UPDATE gifts SET status='draft',family_json=?,seed=?,age=?,favorite_tree=?,
      clue=?,carving_json=?,revision=revision+1,design_turns=design_turns+1,updated_at=?
      WHERE id=? AND status!='planted' AND revision=? AND design_turns<? RETURNING *`)
      .bind(JSON.stringify(family), family.skeleton.seed, family.age, species, clue, carving,
        Date.now(), row.id, row.revision, MAX_TURNS).first();
  }
  if (!saved) throw stale();
  return Response.json(await view(saved), { headers: NO_STORE });
}

/** The carving window on the trunk, in metres and radians, as the renderer admits it. */
export function carvingWindow(input: unknown) {
  if (!input || typeof input !== "object") throw new Refusal("Invalid carving");
  const c = input as Record<string, unknown>;
  const keys = ["yMin", "yMax", "yaw", "halfAngle", "relief", "burn"] as const;
  const [yMin, yMax, yaw, halfAngle, relief, burn] = keys.map(k => c[k]);
  if (!keys.every(k => typeof c[k] === "number" && Number.isFinite(c[k]))) throw new Refusal("Invalid carving");
  const n = (v: unknown) => v as number;
  // At least 10 cm tall, so the window stays open in the renderer's float32.
  if (n(yMin) < 0 || n(yMin) > 12 || n(yMax) < n(yMin) + 0.1 || n(yMax) > n(yMin) + 4 || Math.abs(n(yaw)) > 2 * Math.PI ||
      n(halfAngle) < 0.05 || n(halfAngle) > Math.PI || [relief, burn].some(s => n(s) < 0 || n(s) > 1))
    throw new Refusal("Carving window out of range");
  return { yMin: n(yMin), yMax: n(yMax), yaw: n(yaw), halfAngle: n(halfAngle), relief: n(relief), burn: n(burn) };
}

/** A plant request: the JSON, the face map and an optional snapshot, framed
 *  by two byte lengths so no part is parsed past its ceiling. */
async function plantParts(request: Request) {
  const jsonBytes = Number(request.headers.get("X-Gift-Json-Bytes"));
  const faceBytes = Number(request.headers.get("X-Gift-Face-Bytes"));
  if (!Number.isSafeInteger(jsonBytes) || jsonBytes <= 0 || jsonBytes > LIMITS.json) throw new Refusal("Invalid X-Gift-Json-Bytes");
  if (!Number.isSafeInteger(faceBytes) || faceBytes <= 0) throw new Refusal("Invalid X-Gift-Face-Bytes");
  if (faceBytes > LIMITS.face) throw new Refusal("Face carving exceeds 256 KiB", 413);
  const body = await capped(request, jsonBytes + faceBytes + LIMITS.preview);
  if (body.length < jsonBytes + faceBytes) throw new Refusal("Truncated plant request");
  return {
    data: json(body.subarray(0, jsonBytes)),
    face: body.slice(jsonBytes, jsonBytes + faceBytes),
    preview: body.slice(jsonBytes + faceBytes),
  };
}

export async function plant(request: Request, env: Env, token: string) {
  const gift = await editable(env, token);
  if (gift.status !== "draft" || gift.family_json == null) throw new Refusal("Design your tree before planting it", 409);
  const { data, face, preview } = await plantParts(request);
  if (data.inLandscape !== undefined && typeof data.inLandscape !== "boolean")
    throw new Refusal("Invalid landscape choice");
  const [width, height] = webpSize(face, "face carving");
  if (width !== 512 || height !== 512) throw new Refusal("The face carving must be 512 × 512");
  if (preview.length && webpSize(preview, "snapshot").some(side => side > 1024))
    throw new Refusal("The snapshot must fit within 1024 × 1024");
  const carving = carvingWindow(data.carving);
  const name = words(data.recipientName, "name", 40), dedication = words(data.dedication, "dedication", 280);
  // The saved design the page grew and carved: another window's later
  // design must not be planted under this face and snapshot.
  const revision = data.revision;
  if (!Number.isSafeInteger(revision) || (revision as number) < 1) throw new Refusal("Invalid revision");
  validateFamily(await familyOf(gift));
  const suffix = base64url(crypto.getRandomValues(new Uint8Array(9)));
  const faceKey = `gifts/${gift.id}-face-${suffix}.webp`;
  const previewKey = preview.length ? `gifts/${gift.id}-tree-${suffix}.webp` : null;
  const now = Date.now();
  const cleanup = async () => {
    await env.THUMBS.delete(faceKey);
    if (previewKey) await env.THUMBS.delete(previewKey);
  };
  // The one lock-in: only the draft this page designed moves to planted, so
  // of two racing plants one wins, and a loser removes the objects it wrote.
  let planted;
  try {
    await env.THUMBS.put(faceKey, face);
    if (previewKey) await env.THUMBS.put(previewKey, preview);
    planted = await env.DB.prepare(`UPDATE gifts SET status='planted',chnl_url=NULL,carving_json=?,face_key=?,preview_key=?,
      recipient_name=?,dedication=?,in_landscape=?,planted_at=?,updated_at=? WHERE id=? AND status='draft' AND revision=?
      RETURNING *`)
      .bind(JSON.stringify(carving), faceKey, previewKey, name, dedication, data.inLandscape === false ? 0 : 1,
        now, now, String(gift.id), revision as number).first();
  } catch (error) { await cleanup(); throw error; }
  if (!planted) {
    await cleanup();
    const current = await find(env, token);
    throw current.status === "planted" ? new Refusal("This tree is already planted", 409)
      : new Refusal("Your tree changed in another window. Reload to see it before planting.", 409);
  }
  return Response.json(await view(planted), { status: 201, headers: NO_STORE });
}

/** Fields shared by the unlisted Studio view and the valley. */
function publicTree(row: Record<string, unknown>) {
  return {
    id: row.id, familyJson: parsed(row.family_json), seed: Number(row.seed), age: Number(row.age),
    carving: parsed(row.carving_json), faceUrl: assetUrl(row.face_key),
    recipientName: row.recipient_name, dedication: row.dedication,
  };
}

export async function plantedGift(env: Env, id: string) {
  const row = await env.DB.prepare(`SELECT id,favorite_tree,family_json,seed,age,carving_json,face_key,
    recipient_name,dedication FROM gifts WHERE id=? AND status='planted'`).bind(id).first();
  if (!row) throw new Refusal("Gift tree unavailable", 404);
  return Response.json({ ...publicTree(row), favoriteTree: row.favorite_tree }, { headers: NO_STORE });
}

/** Only gifts planted in the valley: no token, no hash, no draft. */
export async function landscapeGifts(env: Env) {
  const { results } = await env.DB.prepare(`SELECT id,slot_index,family_json,seed,age,carving_json,face_key,
    recipient_name,dedication FROM gifts WHERE status='planted' AND in_landscape=1 ORDER BY slot_index`).all();
  const gifts = results.map(row => ({
    ...publicTree(row), slotIndex: Number(row.slot_index), placement: { clearing: Number(row.slot_index) },
  }));
  return Response.json({ gifts }, { headers: { "Cache-Control": "public, max-age=60" } });
}

export async function giftAsset(env: Env, name: string) {
  const object = await env.THUMBS.get("gifts/" + name);
  if (!object) return Response.json({ error: "Asset unavailable" }, { status: 404 });
  return new Response(object.body, { headers: {
    "Content-Type": "image/webp", "Cache-Control": "public, max-age=31536000, immutable",
    "X-Content-Type-Options": "nosniff", "Content-Security-Policy": "default-src 'none'; sandbox",
  } });
}
