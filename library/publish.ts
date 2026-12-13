import { Refusal } from "./schema";
import { upload } from "./upload";

type Result = { results: Record<string, string | number>[]; meta: { changes: number } };
interface Statement {
  bind(...args: (string | number)[]): Statement;
  run(): Promise<Result>;
  all(): Promise<Result>;
  first(): Promise<Result["results"][number] | null>;
}
export interface Env {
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
}

async function identity(request: Request, env: Env) {
  const hostname = new URL(request.url).hostname;
  const local = env.LOCAL_DEV === "true" && ["localhost", "127.0.0.1", "[::1]"].includes(hostname);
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
  const hash = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(salt + ":" + ip));
  return Array.from(new Uint8Array(hash), byte => byte.toString(16).padStart(2, "0")).join("");
}

function cap(raw: string | undefined, fallback: number) {
  if (raw === undefined) return fallback;
  const n = Number(raw);
  return Number.isSafeInteger(n) && n >= 0 ? n : 0;
}

const hour = 3600000;
const day = 24 * hour;

export async function publish(request: Request, env: Env) {
  const { tree: t, image } = await upload(request);
  const hash = await identity(request, env);
  const id = crypto.randomUUID();
  const key = id + ".webp";
  const now = Date.now();
  const db = env.DB;
  // D1 batches are transactions. Both competing writers and the rate
  // ledger see a reservation before any bytes leave for R2.
  const [, rates, reserve] = await db.batch([
    db.prepare("DELETE FROM rate_limits WHERE window_start <= ?").bind(now - day),
    db.prepare("SELECT window_start,count FROM rate_limits WHERE ip_hash=? ORDER BY window_start").bind(hash),
    db.prepare(`INSERT INTO trees
      SELECT ?,?,'community','reserved',?,?,?,?,?,?,?,?,?,?,?,?,?,?,?, ?,?
      FROM capacity WHERE trees < ? AND bytes + ? <= ?
      AND (SELECT coalesce(sum(count),0) FROM rate_limits WHERE ip_hash=?) < 20
      AND (SELECT coalesce(sum(count),0) FROM rate_limits WHERE ip_hash=? AND window_start>?) < 5`)
      .bind(id, id, t.common_name, t.scientific_name, JSON.stringify(t.tags), t.author, t.licence, t.summary,
        JSON.stringify(t.family), t.seed, t.age, t.core_version, t.params_revision, JSON.stringify(t.provenance),
        JSON.stringify(t.metrics), key, image.length, now, now, cap(env.MAX_COMMUNITY_TREES, 10000),
        image.length, cap(env.MAX_R2_BYTES, 1073741824), hash, hash, now - hour),
    db.prepare(`INSERT INTO rate_limits SELECT ?,?,1 WHERE EXISTS (SELECT 1 FROM trees WHERE id=?)
      ON CONFLICT(ip_hash,window_start) DO UPDATE SET count=count+1`).bind(hash, now, id),
  ]);
  if (!reserve.meta.changes) {
    const times = rates.results.flatMap(row => Array(Number(row.count)).fill(Number(row.window_start)));
    const retry = Math.max((times.at(-5) ?? -Infinity) + hour, (times.at(-20) ?? -Infinity) + day) - now;
    if (retry > 0) return Response.json({ error: "Publish limit reached" },
      { status: 429, headers: { "Retry-After": String(Math.ceil(retry / 1000)) } });
    throw new Refusal("Library storage limit reached", 503);
  }
  try {
    await env.THUMBS.put(key, image);
    await db.prepare("UPDATE trees SET status='published' WHERE id=?").bind(id).run();
  } catch (error) {
    await env.THUMBS.delete(key);
    await db.prepare("DELETE FROM trees WHERE id=?").bind(id).run();
    throw error;
  }
  const url = "/?tree=" + id;
  return Response.json({ id, url }, { status: 201, headers: { Location: url } });
}
