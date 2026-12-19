import { parseInvite } from "../apps/gift/chnl/url";
import type { Env } from "./publish";
import { Refusal } from "./schema";

const noStore = { "Cache-Control": "no-store" };
const failures: Record<number, string> = {
  403: "The designer desk is paused or unavailable.",
  429: "The designer has reached its session limit. Try again later.",
  503: "No tree designer is available. Try again later.",
  504: "The designer took too long to connect. Please reconnect.",
};

/** Mode A. Only the browser receives the one-time invite. Discard upstream
 *  error text and never include the gift token, prompt or photo in dispatch. */
export async function openSession(env: Env, id: string, direct: unknown) {
  const token = env.CHNL_PLATFORM_TOKEN, desk = env.CHNL_PLATFORM_DESK;
  if (!token) {
    if (parseInvite(direct)) return Response.json({ mode: "chnl", channelUrl: direct }, { headers: noStore });
    if (env.LOCAL_DEV === "true") return Response.json({ mode: "local_dev" }, { headers: noStore });
    throw new Refusal("Tree designer is not configured.", 503);
  }
  if (!/^(?:pk_|cp_partner_)[\x21-\x7e]+$/.test(token) || !desk || !/^[a-z0-9._-]{1,64}$/.test(desk))
    throw new Refusal("Tree designer is not configured.", 503);

  const signal = AbortSignal.timeout(35_000);
  let response: Response;
  try {
    const broker = new URL(env.CHNL_PLATFORM_URL || "https://platform.chnl.dev");
    const local = env.LOCAL_DEV === "true" && ["localhost", "127.0.0.1", "[::1]"].includes(broker.hostname);
    if (broker.protocol !== "https:" && !(local && broker.protocol === "http:"))
      throw new Error("Invalid broker origin");
    response = await fetch(broker.origin + "/v1/sessions", {
      method: "POST", redirect: "manual", signal,
      headers: { Authorization: "Bearer " + token, "Content-Type": "application/json" },
      body: JSON.stringify({
        desk, customer_id: "gift:" + id, summary: "Telperion gift tree design session",
        client_meta: { app_version: "telperion-gift", os: "other" },
      }),
    });
  } catch {
    const status = signal.aborted ? 504 : 503;
    throw new Refusal(failures[status], status);
  }
  if (response.status !== 201) {
    const status = response.status in failures ? response.status : 503;
    const headers = new Headers(noStore);
    const delay = response.headers.get("Retry-After");
    if (status === 429 && delay && /^\d+$/.test(delay)) headers.set("Retry-After", delay);
    return Response.json({ error: failures[status] }, { status, headers });
  }
  const data = await response.json().catch(() => null) as Record<string, unknown> | null;
  const timestamp = (v: unknown) => typeof v === "string" && Number.isFinite(Date.parse(v));
  if (data?.status !== "ready" || data.expected_max_peers !== 2 || !parseInvite(data.channel_url) ||
      typeof data.session_id !== "string" || !data.session_id ||
      !timestamp(data.deadline_at) || !timestamp(data.channel_expires_at))
    throw new Refusal("Designer did not return a two-person session.", 502);
  return Response.json({
    mode: "chnl", sessionId: data.session_id, channelUrl: data.channel_url,
    deadlineAt: data.deadline_at, expiresAt: data.channel_expires_at,
  }, { headers: noStore });
}
