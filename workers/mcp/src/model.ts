/* One question to the one model this server pays for (`JUDGE_KEY`), with the
 * shape its answer must have. `JUDGE_API` points it at a stand-in. */

import type { Env } from "./types";

export function question(model: string, system: string, content: object[], schema: object) {
  return {
    model, max_tokens: 16_000, thinking: { type: "adaptive" },
    output_config: { effort: "high", format: { type: "json_schema", schema } },
    system, messages: [{ role: "user", content }],
  };
}

type Reply = { stop_reason?: string; content?: { type: string; text?: string }[] };

/** The parsed answer, or why there is none. */
export async function ask(env: Env, body: ReturnType<typeof question>): Promise<{ said: unknown } | { failed: string; status?: number }> {
  const response = await fetch((env.JUDGE_API ?? "https://api.anthropic.com") + "/v1/messages", {
    method: "POST", body: JSON.stringify(body), signal: AbortSignal.timeout(300_000),
    headers: { "Content-Type": "application/json", "anthropic-version": "2023-06-01", "x-api-key": env.JUDGE_KEY! },
  }).catch(() => null);
  if (!response?.ok) return { failed: `could not be asked (${response?.status ?? "no answer"})`, status: response?.status };
  const unreadable = { failed: "gave no answer that can be read" };
  const reply: Reply = await response.json().catch(() => ({}));
  if (reply.stop_reason !== "end_turn") return unreadable;
  try { return { said: JSON.parse(reply.content!.filter(b => b.type === "text").map(b => b.text).join("")) }; }
  catch { return unreadable; }
}
