import { assignChannel, draft, giftSession, giftAsset, giftState, landscapeGifts, mint, plant, plantedGift, removeGift, TOKEN } from "../../library/gifts";
import { FIND, HAS_TAG, isMark } from "../../library/claim";
import { admin, loopback, publish, trusted, type Env } from "../../library/publish";
import { report, reports } from "../../library/reports";
import { Refusal } from "../../library/schema";
import { CORE_VERSION, PARAMETERS_REVISION } from "../../src/browser/parameters.generated";
import { CATALOGUE } from "../../src/browser/presets.generated";

const missing = () => Response.json({ error: "Tree unavailable" }, { status: 404 });

/** What a stored row shows. An official tree is the preset this build ships: its
 *  row gives it only its place in the Library, never its values or its names. */
function shown<Row extends Record<string, unknown>>(row: Row): Row {
  const preset = row.tier === "official" && CATALOGUE.find(({ id }) => id === row.id);
  if (!preset) return row;
  const { name, note, family } = preset;
  const current: Record<string, unknown> = {
    common_name: name, summary: note, family_json: JSON.stringify(family), seed: family.skeleton.seed, age: family.age,
    core_version: CORE_VERSION, params_revision: PARAMETERS_REVISION,
  };
  // Only the columns that were read, so a page of cards stays without families.
  return Object.fromEntries(Object.entries(row).map(([key, value]) => [key, current[key] ?? value])) as Row;
}

async function browse(url: URL, { DB }: Env) {
  const params = url.searchParams;
  const conditions = ["status='published'"];
  const args: (string | number)[] = [];
  const limit = Number(params.get("limit") ?? 24);
  if (!Number.isInteger(limit) || limit < 1 || limit > 48) throw new Refusal("Invalid limit");
  const cursor = params.get("cursor");
  if (cursor) {
    if (!/^\d+:[\w-]+$/.test(cursor)) throw new Refusal("Invalid cursor");
    const [stamp, id] = cursor.split(":");
    conditions.push("(created_at,id)<(?,?)");
    args.push(Number(stamp), id);
  }
  const since = params.get("since");
  if (since) {
    if (!/^\d{1,16}$/.test(since)) throw new Refusal("Invalid since");
    conditions.push("created_at>=?");
    args.push(Number(since));
  }
  const families = params.get("families") === "1";
  const q = params.get("q"), tier = params.get("tier"), tag = params.get("tag");
  if (tier) { conditions.push("tier=?"); args.push(tier); }
  if (tag) { conditions.push(HAS_TAG); args.push(tag); }
  // Finds have a shelf of their own: a search for a species never ends at an invented one.
  if (tag !== FIND && !isMark(tag ?? "")) { conditions.push("NOT " + HAS_TAG); args.push(FIND); }
  if (q) {
    conditions.push("instr(lower(common_name || ' ' || scientific_name || ' ' || author),lower(?))>0");
    args.push(q);
  }
  const { results } = await DB.prepare(`SELECT id,tier,common_name,scientific_name,author,tags_json,
    thumb_key,created_at${families ? ",family_json" : ""} FROM trees WHERE ${conditions.join(" AND ")}
    ORDER BY created_at DESC,id DESC LIMIT ?`).bind(...args, limit + 1).all();
  const cards = results.slice(0, limit).map(shown).map(({ tags_json, family_json, ...row }) => ({
    ...row, tags: JSON.parse(String(tags_json)), ...(families && { family_json: JSON.parse(String(family_json)) }),
  }));
  const last = results[limit - 1];
  return Response.json({ cards, cursor: results.length > limit ? last!.created_at + ":" + last!.id : null });
}

/** What a watcher needs to learn that the Library changed: one query, no cards. */
async function summary({ DB }: Env) {
  const row = await DB.prepare(`SELECT COUNT(*) AS total, MAX(created_at) AS latest, SUM(${HAS_TAG}) AS finds
    FROM trees WHERE status='published'`).bind(FIND).first();
  const finds = Number(row?.finds ?? 0);
  const total = Number(row?.total ?? 0) - finds;
  const latestCreatedAt = row?.latest == null ? null : Number(row.latest);
  return Response.json({ total, finds, latestCreatedAt, revision: `${total}+${finds}:${latestCreatedAt ?? ""}` },
    { headers: { "Cache-Control": "no-store" } });
}

/** Empties a local Library before a rehearsal or a recording. Never in
 *  production, whatever the request carries. */
async function reset(request: Request, url: URL, env: Env) {
  if (!loopback(request, env)) throw new Refusal("Reset is local only", 403);
  if (!await trusted(request, env)) throw new Refusal("Unauthorized", 401);
  const scope = url.searchParams.get("tier") === "all" ? "" : " WHERE tier='community'";
  const { results } = await env.DB.prepare("DELETE FROM trees" + scope + " RETURNING thumb_key").all();
  await env.DB.prepare("DELETE FROM rate_limits").run();
  for (const { thumb_key } of results) if (thumb_key) await env.THUMBS.delete(String(thumb_key));
  return Response.json({ removed: results.length });
}

async function remove(request: Request, env: Env, id: string) {
  if (!await admin(request, env)) throw new Refusal("Unauthorized", 401);
  const row = await env.DB.prepare(`UPDATE trees SET status='hidden',updated_at=?
    WHERE id=? AND tier='community' AND status!='reserved' RETURNING thumb_key`).bind(Date.now(), id).first();
  if (!row) return missing();
  await env.THUMBS.delete(String(row.thumb_key));
  await env.DB.prepare("DELETE FROM trees WHERE id=?").bind(id).run();
  return new Response(null, { status: 204 });
}

/** Gift trees (`library/gifts.ts`): minted by an admin, redeemed by token. */
function gifts(request: Request, env: Env, path: string) {
  const method = request.method;
  if (method === "POST" && path === "/api/admin/gifts") return mint(request, env);
  const channel = path.match(/^\/api\/admin\/gifts\/([\w-]{1,64})\/channel$/);
  if (method === "PATCH" && channel) return assignChannel(request, env, channel[1]);
  const removed = path.match(/^\/api\/admin\/gifts\/([\w-]{1,64})$/);
  if (method === "DELETE" && removed) return removeGift(request, env, removed[1]);
  if (method === "GET" && path === "/api/landscape/gifts") return landscapeGifts(env);
  const planted = path.match(/^\/api\/gifts\/planted\/([0-9a-f-]{36})$/);
  if (method === "GET" && planted) return plantedGift(env, planted[1]);
  const asset = path.match(/^\/api\/gifts\/assets\/([\w-]{1,96}\.webp)$/);
  if (method === "GET" && asset) return giftAsset(env, asset[1]);
  const [, token, action] = path.match(/^\/api\/gifts\/([^/]+)(?:\/(draft|session|plant))?$/) ?? [];
  if (!token || !TOKEN.test(token)) return null;
  if (method === "GET" && !action) return giftState(env, token);
  if (method === "POST" && action === "draft") return draft(request, env, token);
  if (method === "POST" && action === "session") return giftSession(env, token);
  if (method === "POST" && action === "plant") return plant(request, env, token);
  return null;
}

async function route(request: Request, env: Env) {
  const url = new URL(request.url);
  const path = url.pathname;
  const gift = gifts(request, env, path);
  if (gift) return gift;
  if (request.method === "POST" && path === "/api/trees") return publish(request, env);
  if (request.method === "DELETE" && path === "/api/admin/trees") return reset(request, url, env);
  const moderated = path.match(/^\/api\/admin\/trees\/([\w-]+)$/);
  if (request.method === "DELETE" && moderated) return remove(request, env, moderated[1]);
  const reported = path.match(/^\/api\/trees\/([\w-]+)\/report$/);
  if (request.method === "POST" && reported) return report(request, env, reported[1]);
  if (request.method !== "GET") return missing();
  if (path === "/api/admin/reports") return reports(request, env);
  if (path === "/api/trees") return browse(url, env);
  if (path === "/api/trees/summary") return summary(env);
  const detail = path.match(/^\/api\/trees\/([\w-]+)$/);
  if (detail) {
    const stored = await env.DB.prepare("SELECT * FROM trees WHERE id=? AND status IN ('published','stale')")
      .bind(detail[1]).first();
    if (!stored) return missing();
    const row = shown(stored);
    for (const key of ["family_json", "tags_json", "metrics_json", "provenance_json"]) row[key] = JSON.parse(String(row[key]));
    return Response.json(row);
  }
  const thumb = path.match(/^\/api\/thumbs\/([\w-]+\.(webp|jpg))$/);
  if (thumb) {
    const obj = await env.THUMBS.get(thumb[1]);
    if (obj) return new Response(obj.body, { headers: {
      "Content-Type": thumb[2] === "jpg" ? "image/jpeg" : "image/webp", "Cache-Control": "public, max-age=31536000, immutable",
      "X-Content-Type-Options": "nosniff",
      "Content-Security-Policy": "default-src 'none'; sandbox",
    } });
  }
  return missing();
}

export async function onRequest({ request, env }: { request: Request; env: Env }) {
  try { return await route(request, env); }
  catch (error) {
    const headers = { "Cache-Control": "no-store" };
    if (error instanceof Refusal) return Response.json({ error: error.message }, { status: error.status, headers });
    return Response.json({ error: "Library unavailable" }, { status: 503, headers });
  }
}
