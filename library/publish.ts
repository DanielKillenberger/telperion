import { claimed, FIND, HAS_TAG } from "./claim";
import { Refusal } from "./schema";
import { upload } from "./upload";

type Result = { results: Record<string, string | number | null>[]; meta: { changes: number } };
interface Statement {
  bind(...args: (string | number | null)[]): Statement;
  run(): Promise<Result>;
  all(): Promise<Result>;
  first(): Promise<Result["results"][number] | null>;
}
export interface Env {
  CHNL_PLATFORM_TOKEN?: string;
  CHNL_PLATFORM_DESK?: string;
  CHNL_PLATFORM_URL?: string;
  DB: { prepare(sql: string): Statement; batch(statements: Statement[]): Promise<Result[]> };
  THUMBS: {
    put(key: string, data: Uint8Array): Promise<unknown>;
    get(key: string): Promise<{ body: ReadableStream } | null>;
    delete(key: string): Promise<void>;
  };
  MAX_COMMUNITY_TREES?: string;
  MAX_R2_BYTES?: string;
  LOCAL_DEV?: string;
  TURNSTILE_SECRET?: string;
  IP_SALT?: string;
  ADMIN_TOKEN?: string;
  TELPERION_LOCAL_BATCH_PUBLISH?: string;
}

/** A loopback host that says it is local development. Production leaves LOCAL_DEV unset. */
export function loopback(request: Request, env: Env) {
  return env.LOCAL_DEV === "true" && ["localhost", "127.0.0.1", "[::1]"].includes(new URL(request.url).hostname);
}

/** Whether two secrets match. Both are hashed first, so the comparison's
 *  time depends on neither their lengths nor where they differ. */
export async function sameSecret(given: string, secret: string) {
  const [a, b] = await Promise.all([given, secret].map(async text =>
    new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)))));
  let differing = 0;
  for (let i = 0; i < a.length; i++) differing |= a[i] ^ b[i];
  return differing === 0;
}

/** Whether the request carries the admin token. */
export async function admin(request: Request, env: Env) {
  const header = request.headers.get("Authorization");
  return !!env.ADMIN_TOKEN && header !== null && sameSecret(header, "Bearer " + env.ADMIN_TOKEN);
}

/** Who publishes without Turnstile and the rate ledger: the admin token's
 *  bearer, or a loopback dev host started for batches. A bearer that is not
 *  the token is refused outright and never falls back to the public path. */
export async function trusted(request: Request, env: Env) {
  if (request.headers.has("Authorization")) {
    if (!await admin(request, env)) throw new Refusal("Unauthorized", 401);
    return true;
  }
  return loopback(request, env) && env.TELPERION_LOCAL_BATCH_PUBLISH === "1";
}

/** Who sends this, once the human check for this very site has passed. Never stored: only its `digest` is. */
export async function visitor(request: Request, env: Env) {
  const hostname = new URL(request.url).hostname;
  const local = loopback(request, env);
  const ip = request.headers.get("CF-Connecting-IP") || (local && "127.0.0.1");
  const salt = env.IP_SALT || (local && "local");
  if (!ip || !salt || (!env.TURNSTILE_SECRET && !local)) throw new Refusal("Publishing unavailable", 503);
  if (env.TURNSTILE_SECRET) {
    const response = request.headers.get("X-Turnstile-Token");
    if (!response) throw new Refusal("Complete Turnstile", 403);
    const verified = await fetch("https://challenges.cloudflare.com/turnstile/v0/siteverify", {
      method: "POST", body: new URLSearchParams({ secret: env.TURNSTILE_SECRET, response, remoteip: ip }),
    });
    const proof = await verified.json() as { success?: boolean; hostname?: string };
    if (!verified.ok || proof.success !== true || proof.hostname !== hostname)
      throw new Refusal("Turnstile verification failed", 403);
  }
  return salt + ":" + ip;
}

export async function digest(text: string) {
  const hash = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text));
  return Array.from(new Uint8Array(hash), byte => byte.toString(16).padStart(2, "0")).join("");
}

function cap(raw: string | undefined, fallback: number) {
  if (raw === undefined) return fallback;
  const n = Number(raw);
  return Number.isSafeInteger(n) && n >= 0 ? n : 0;
}

const HOUR = 3600000;
export const DAY = 24 * HOUR;

/** Whether a hash in the rate ledger is under 20 a day and 5 an hour, in SQL. It binds `limits`. */
export const WITHIN_LIMITS = `(SELECT coalesce(sum(count),0) FROM rate_limits WHERE ip_hash=?) < 20
    AND (SELECT coalesce(sum(count),0) FROM rate_limits WHERE ip_hash=? AND window_start>?) < 5`;
export const limits = (hash: string, now: number) => [hash, hash, now - HOUR];

/** The seconds until a hash is under both again, from its rows in the ledger; 0 when it is. */
export function retryAfter(rates: Result["results"], now: number) {
  const times = rates.flatMap(row => Array(Number(row.count)).fill(Number(row.window_start)));
  return Math.max(0, Math.ceil((Math.max((times.at(-5) ?? -Infinity) + HOUR, (times.at(-20) ?? -Infinity) + DAY) - now) / 1000));
}

export async function publish(request: Request, env: Env) {
  const free = await trusted(request, env);
  const { tree: t, image, ending } = await upload(request);
  const hash = free ? "" : await digest(await visitor(request, env));
  const tags = await claimed(t.tags, t.family);
  // A find is known by the mark in its second tag; no other tree is asked about.
  const mark = tags[0] === FIND ? tags[1] : "";
  const id = crypto.randomUUID();
  const key = `${id}.${ending}`;
  const now = Date.now();
  const db = env.DB;
  // D1 batches are transactions. Both competing writers and the rate
  // ledger see a reservation before any bytes leave for R2. A trusted
  // publish reserves against the same storage caps and skips the ledger.
  const reserve = db.prepare(`INSERT INTO trees
    SELECT ?,?,'community','reserved',?,?,?,?,?,?,?,?,?,?,?,?,?,?,?, ?,?
    FROM capacity WHERE trees < ? AND bytes + ? <= ?
    AND (?='' OR NOT EXISTS (SELECT 1 FROM trees WHERE ${HAS_TAG}))` + (free ? "" : " AND " + WITHIN_LIMITS))
    .bind(id, id, t.common_name, t.scientific_name, JSON.stringify(tags), t.author, t.licence, t.summary,
      JSON.stringify(t.family), t.seed, t.age, t.core_version, t.params_revision, JSON.stringify(t.provenance),
      JSON.stringify(t.metrics), key, image.length, now, now, cap(env.MAX_COMMUNITY_TREES, 10000),
      image.length, cap(env.MAX_R2_BYTES, 1073741824), mark, mark, ...(free ? [] : limits(hash, now)));
  const [reserved, rates] = free ? await db.batch([reserve]) : (await db.batch([
    db.prepare("DELETE FROM rate_limits WHERE window_start <= ?").bind(now - DAY),
    db.prepare("SELECT window_start,count FROM rate_limits WHERE ip_hash=? ORDER BY window_start").bind(hash),
    reserve,
    db.prepare(`INSERT INTO rate_limits SELECT ?,?,1 WHERE EXISTS (SELECT 1 FROM trees WHERE id=?)
      ON CONFLICT(ip_hash,window_start) DO UPDATE SET count=count+1`).bind(hash, now, id),
  ])).slice(1, 3).reverse();
  if (!reserved.meta.changes) {
    const retry = retryAfter(rates?.results ?? [], now);
    const taken = !mark ? null : await db.prepare(`SELECT id,status FROM trees WHERE ${HAS_TAG}`).bind(mark).first();
    if (taken?.status === "reserved") throw new Refusal("Somebody is claiming this tree at this moment", 503);
    if (taken) return Response.json({ error: "Somebody has claimed this tree", id: taken.id }, { status: 409 });
    if (retry > 0) return Response.json({ error: "Publish limit reached" },
      { status: 429, headers: { "Retry-After": String(retry) } });
    throw new Refusal("Library storage limit reached", 503);
  }
  try {
    await env.THUMBS.put(key, image);
    // Dated at publication, and inside the one write that publishes it, later
    // than every row the Library has: a reader asking for what is newer than
    // the newest card it holds can never be behind a slow portrait or a slow write.
    const published = Date.now();
    await db.prepare(`UPDATE trees SET status='published',updated_at=?,
      created_at=max(?,coalesce((SELECT max(created_at)+1 FROM trees WHERE id<>?),0)) WHERE id=?`)
      .bind(published, published, id, id).run();
  } catch (error) {
    await env.THUMBS.delete(key);
    await db.prepare("DELETE FROM trees WHERE id=?").bind(id).run();
    throw error;
  }
  const url = "/?tree=" + id;
  return Response.json({ id, url }, { status: 201, headers: { Location: url } });
}
