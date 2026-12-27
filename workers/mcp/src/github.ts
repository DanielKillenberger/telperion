/* The few GitHub calls that file an engine gap. `GITHUB_API` points them at
 * a stand-in wherever this is tried out. */

import type { Env } from "./types";

export interface Issue { number: number; title: string; html_url: string; body: string | null; pull_request?: unknown }
const PAGE = 100;
/** The label of the form for a tree that cannot be grown (`.github/ISSUE_TEMPLATE/1-tree.yml`).
 *  GitHub leaves it off where the credential may not set labels. */
export const LABEL = "cannot be grown yet";

export const REPOSITORY = "DanielKillenberger/telperion";
export const repository = (env: Env) => env.GITHUB_REPO ?? REPOSITORY;

export function github(env: Env) {
  const base = `${env.GITHUB_API ?? "https://api.github.com"}/repos/${repository(env)}`;
  async function call<T>(path: string, body?: object): Promise<T> {
    const response = await fetch(base + path, {
      method: body ? "POST" : "GET",
      headers: { Authorization: `Bearer ${env.GITHUB_TOKEN}`, Accept: "application/vnd.github+json",
        "X-GitHub-Api-Version": "2022-11-28", "User-Agent": "telperion-mcp" },
      ...(body && { body: JSON.stringify(body) }),
      signal: AbortSignal.timeout(10_000),
    });
    if (!response.ok) throw Error(`GitHub answered ${response.status}`);
    return response.json() as Promise<T>;
  }
  async function all<T>(path: string): Promise<T[]> {
    const out: T[] = [];
    for (let page = 1; ; page++) {
      const got = await call<T[]>(`${path}${path.includes("?") ? "&" : "?"}per_page=${PAGE}&page=${page}`);
      out.push(...got);
      if (got.length < PAGE) return out;
    }
  }
  return {
    open: async () => (await all<Issue>("/issues?state=open")).filter(issue => !issue.pull_request),
    comments: (number: number) => all<{ body: string | null }>(`/issues/${number}/comments`),
    file: (title: string, body: string) => call<Issue>("/issues", { title, body, labels: [LABEL] }),
    comment: (number: number, body: string) => call<{ html_url: string }>(`/issues/${number}/comments`, { body }),
  };
}
