import { PRESETS } from "telperion";
import type { GrowerParams } from "@telperion/render/params";
import { wait, type Trouble } from "./add-tree";
import type { Named } from "./explore/FindView";
import type { Claimed } from "./explore/session";
import { Refused } from "./publish";

/** A tree whose name somebody chose, as the report shows it. */
export interface NamedTree { id: string; name: string; author: string }

/** The tree whose name stands on the screen, where a visitor may have given it.
 *  A find goes by its claim; any other tree by the library entry it was opened from. */
export function reportable(library: GrowerParams["library"] | NamedTree, find: boolean, claimed: Claimed, named: Named | null): NamedTree | null {
  const tree = !find || named?.by ? library : typeof claimed === "object" ? claimed : null;
  return tree && !PRESETS.some(({ id }) => id === tree.id) ? tree : null;
}

/** Tells the library that a tree's name or its maker's is offensive. */
export async function reportName(id: string, reason: string, token: string, send: typeof fetch = fetch) {
  const response = await send(`/api/trees/${id}/report`, { method: "POST", body: JSON.stringify({ reason }),
    headers: { "Content-Type": "application/json", "X-Turnstile-Token": token } }).catch(() => null);
  const answer = response?.headers.get("content-type")?.includes("application/json") ? await response.json().catch(() => null) : null;
  if (!response || !answer) throw new Refused("Reporting is offline", 0);
  if (!response.ok) throw new Refused(answer.error, response.status, Number(response.headers.get("Retry-After")) || 0);
}

/** What to do about a report that was not taken. */
export function trouble(error: unknown): Trouble {
  const { status, message, retry } = error as Refused;
  if (status === 403) return { at: "human", say: "The human check did not go through. Do it once more, then send the report again." };
  const say = status === 429 ? `You have reported as many names as the library takes from one place for now. Try again ${wait(retry)}.`
    : status === 404 ? "This tree is no longer in the library."
    : status === 0 ? "The connection was lost before the library answered. Check it, then send the report again."
    : /^Reports are not available/.test(message) ? "Reports are not available yet. Try again another day."
    : status >= 500 ? "The library is not answering. Wait a minute, then send the report again."
    : `Your report was not taken: ${message}.`;
  return { at: "send", say };
}
