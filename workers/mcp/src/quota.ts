/* How often a day one address, and everybody together, may cause a public
 * issue or a paid judgement, and that issues are filed one after another.
 * One object a purpose; addresses are kept as hashes and forgotten the day
 * after. */

import type { Env, State } from "./types";

interface Day { day: string; all: number; by: Record<string, number> }
export const QUOTAS = { gap: { each: 2, all: 20 }, judge: { each: 10, all: 200 } } as const;
export type Purpose = keyof typeof QUOTAS;
const DAY_MS = 86_400_000;
/** After this a turn whose Worker died is given to the next. */
const TURN_MS = 120_000;

export class Quota {
  constructor(private state: State) {}

  async fetch(request: Request): Promise<Response> {
    const { storage } = this.state;
    const path = new URL(request.url).pathname;
    if (path === "/begin") {
      const allowed = (await storage.get<number>("turn") ?? 0) < Date.now();
      if (allowed) await storage.put("turn", Date.now() + TURN_MS);
      return Response.json({ allowed });
    }
    if (path === "/end") {
      await storage.put("turn", 0);
      return Response.json({ allowed: true });
    }
    const { who, each, all } = await request.json() as { who: string; each: number; all: number };
    const day = new Date().toISOString().slice(0, 10);
    const kept = await storage.get<Day>("day");
    const held = kept?.day === day ? kept : { day, all: 0, by: {} };
    const allowed = held.all < all && (held.by[who] ?? 0) < each;
    if (allowed) {
      held.all++;
      held.by[who] = (held.by[who] ?? 0) + 1;
      await storage.put("day", held);
      await storage.setAlarm(Date.now() + DAY_MS);
    }
    return Response.json({ allowed });
  }

  async alarm() { await this.state.storage.deleteAll(); }
}

async function ask(env: Env, purpose: Purpose, what: "spend" | "begin" | "end", body: object = {}): Promise<boolean> {
  const objects = env.QUOTAS;
  const response = await objects.get(objects.idFromName(purpose)).fetch(new Request("https://quota/" + what, { method: "POST", body: JSON.stringify(body) }));
  return (await response.json() as { allowed: boolean }).allowed;
}

/** Counts one use and says whether it was still allowed. */
export const spend = (env: Env, purpose: Purpose, who: string) => ask(env, purpose, "spend", { who, ...QUOTAS[purpose] });

/** Does `work` while nobody else does, or gives nothing when somebody is at it. */
export async function alone<T>(env: Env, purpose: Purpose, work: () => Promise<T>): Promise<T | null> {
  if (!await ask(env, purpose, "begin")) return null;
  try { return await work(); } finally { await ask(env, purpose, "end"); }
}
