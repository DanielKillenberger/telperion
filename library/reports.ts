/* Reports of offensive names. A visitor says that a tree's name or its maker's
 * is offensive, past the same human check and hourly and daily limits as a
 * publication. A report changes no tree: the admin reads them and decides. */

import { capped, json, words } from "./gifts";
import { admin, DAY, digest, limits, retryAfter, visitor, WITHIN_LIMITS, type Env } from "./publish";
import { Refusal } from "./schema";

/** Runs what reads or writes the reports. The table can come later than this code. */
async function withTable<T>(run: () => Promise<T>) {
  try { return await run(); }
  catch (error) {
    if (/no such table: reports/.test(String(error))) throw new Refusal("Reports are not available yet", 503);
    throw error;
  }
}

export async function report(request: Request, env: Env, tree: string) {
  const reason = words(json(await capped(request, 4096)).reason, "reason", 300);
  const from = await visitor(request, env);
  // Hashes of their own in the ledger of publications: one for what this
  // visitor reported at all, which costs them no publication, and one for this tree.
  const hash = await digest(from + ":report"), seen = await digest(from + ":report:" + tree);
  const id = crypto.randomUUID(), now = Date.now(), db = env.DB;
  const charge = (key: string) => db.prepare("INSERT INTO rate_limits SELECT ?,?,1 WHERE EXISTS (SELECT 1 FROM reports WHERE id=?) " +
    "ON CONFLICT(ip_hash,window_start) DO UPDATE SET count=count+1").bind(key, now, id);
  const [, before, rates, stored] = await withTable(async () => db.batch([
    db.prepare("DELETE FROM rate_limits WHERE window_start <= ?").bind(now - DAY),
    db.prepare("SELECT 1 FROM rate_limits WHERE ip_hash=?").bind(seen),
    db.prepare("SELECT window_start,count FROM rate_limits WHERE ip_hash=? ORDER BY window_start").bind(hash),
    db.prepare(`INSERT INTO reports SELECT ?,id,?,? FROM trees WHERE id=? AND tier='community' AND status IN ('published','stale')
      AND NOT EXISTS (SELECT 1 FROM rate_limits WHERE ip_hash=?) AND ${WITHIN_LIMITS}`)
      .bind(id, reason, now, tree, seen, ...limits(hash, now)),
    charge(hash), charge(seen),
  ]));
  if (!stored.meta.changes && !before.results.length) {
    const wait = retryAfter(rates.results, now);
    if (wait) return Response.json({ error: "Report limit reached" }, { status: 429, headers: { "Retry-After": String(wait) } });
    throw new Refusal("Tree unavailable", 404);
  }
  return Response.json({ reported: true }, { status: 201 });
}

/** Every reported tree once, the latest report first. */
export async function reports(request: Request, env: Env) {
  if (!await admin(request, env)) throw new Refusal("Unauthorized", 401);
  const { results } = await withTable(() => env.DB.prepare(`SELECT t.id,t.common_name,t.scientific_name,t.author,
    COUNT(*) AS count, MAX(r.created_at) AS latest,
    coalesce((SELECT reason FROM reports WHERE tree_id=t.id AND reason<>'' ORDER BY created_at DESC LIMIT 1),'') AS reason
    FROM reports r JOIN trees t ON t.id=r.tree_id GROUP BY t.id ORDER BY latest DESC`).all());
  return Response.json({ reports: results }, { headers: { "Cache-Control": "no-store" } });
}
