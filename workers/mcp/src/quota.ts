/* How often a day one address, and everybody together, may cause a public
 * issue or a paid judgement. One object a purpose; addresses are kept as
 * hashes and forgotten the day after. */

import type { Env, State } from "./types";

interface Day { day: string; all: number; by: Record<string, number> }
export const QUOTAS = { gap: { each: 2, all: 20 }, judge: { each: 10, all: 200 } } as const;
export type Purpose = keyof typeof QUOTAS;
const DAY_MS = 86_400_000;

export class Quota {
  constructor(private state: State) {}

  async fetch(request: Request): Promise<Response> {
    const { who, each, all } = await request.json() as { who: string; each: number; all: number };
    const day = new Date().toISOString().slice(0, 10);
    const { storage } = this.state;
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

/** Counts one use and says whether it was still allowed. */
export async function spend(env: Env, purpose: Purpose, who: string): Promise<boolean> {
  const objects = env.QUOTAS;
  const response = await objects.get(objects.idFromName(purpose)).fetch(new Request("https://quota/spend", {
    method: "POST", body: JSON.stringify({ who, ...QUOTAS[purpose] }),
  }));
  return (await response.json() as { allowed: boolean }).allowed;
}
