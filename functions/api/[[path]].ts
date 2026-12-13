import { publish, type Env } from "../../library/publish";
import { Refusal } from "../../library/schema";

const missing = () => Response.json({ error: "Tree unavailable" }, { status: 404 });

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
  const q = params.get("q"), tier = params.get("tier"), tag = params.get("tag");
  if (tier) { conditions.push("tier=?"); args.push(tier); }
  if (tag) { conditions.push("EXISTS (SELECT 1 FROM json_each(tags_json) WHERE value=?)"); args.push(tag); }
  if (q) {
    conditions.push("instr(lower(common_name || ' ' || scientific_name || ' ' || author),lower(?))>0");
    args.push(q);
  }
  const { results } = await DB.prepare(`SELECT id,tier,common_name,scientific_name,author,tags_json,
    thumb_key,created_at FROM trees WHERE ${conditions.join(" AND ")}
    ORDER BY created_at DESC,id DESC LIMIT ?`).bind(...args, limit + 1).all();
  const cards = results.slice(0, limit).map(({ tags_json, ...row }) => ({ ...row, tags: JSON.parse(String(tags_json)) }));
  const last = results[limit - 1];
  return Response.json({ cards, cursor: results.length > limit ? last!.created_at + ":" + last!.id : null });
}

async function remove(request: Request, env: Env, id: string) {
  if (!env.ADMIN_TOKEN || request.headers.get("Authorization") !== "Bearer " + env.ADMIN_TOKEN)
    throw new Refusal("Unauthorized", 401);
  const row = await env.DB.prepare(`UPDATE trees SET status='hidden',updated_at=?
    WHERE id=? AND tier='community' AND status!='reserved' RETURNING thumb_key`).bind(Date.now(), id).first();
  if (!row) return missing();
  await env.THUMBS.delete(String(row.thumb_key));
  await env.DB.prepare("DELETE FROM trees WHERE id=?").bind(id).run();
  return new Response(null, { status: 204 });
}

async function route(request: Request, env: Env) {
  const url = new URL(request.url);
  const path = url.pathname;
  if (request.method === "POST" && path === "/api/trees") return publish(request, env);
  const admin = path.match(/^\/api\/admin\/trees\/([\w-]+)$/);
  if (request.method === "DELETE" && admin) return remove(request, env, admin[1]);
  if (request.method !== "GET") return missing();
  if (path === "/api/trees") return browse(url, env);
  const detail = path.match(/^\/api\/trees\/([\w-]+)$/);
  if (detail) {
    const row = await env.DB.prepare("SELECT * FROM trees WHERE id=? AND status IN ('published','stale')")
      .bind(detail[1]).first();
    if (!row) return missing();
    for (const key of ["family_json", "tags_json", "metrics_json", "provenance_json"]) row[key] = JSON.parse(String(row[key]));
    return Response.json(row);
  }
  const thumb = path.match(/^\/api\/thumbs\/([\w-]+\.webp)$/);
  if (thumb) {
    const obj = await env.THUMBS.get(thumb[1]);
    if (obj) return new Response(obj.body, { headers: {
      "Content-Type": "image/webp", "Cache-Control": "public, max-age=31536000, immutable",
      "X-Content-Type-Options": "nosniff",
      "Content-Security-Policy": "default-src 'none'; sandbox",
    } });
  }
  return missing();
}

export async function onRequest({ request, env }: { request: Request; env: Env }) {
  try { return await route(request, env); }
  catch (error) {
    if (error instanceof Refusal) return Response.json({ error: error.message }, { status: error.status });
    return Response.json({ error: "Library unavailable" }, { status: 503 });
  }
}
