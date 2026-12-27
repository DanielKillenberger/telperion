/* The forms on GitHub (`.github/ISSUE_TEMPLATE`) as links with their boxes filled
 * in, and the words of the first one, for Studio and for this server. */

/** What stops a tree. One of these names every report of a tree that cannot be grown. */
export const NO_SETTING = "No setting for it", WRONG = "A setting does the wrong thing", TOO_EARLY = "A setting stops too early";
export const REASONS = [NO_SETTING, WRONG, TOO_EARLY] as const;
export type Reason = typeof REASONS[number];

/** The boxes of `1-tree.yml` as a filed report shows them. */
export const BOX = { reason: "What stops it?", wrong: "What exactly?", address: "The closest tree you reached", details: "From Tree Studio" } as const;

/** The longest link, percent-encoded once more as GitHub's sign-in page carries it.
 *  Measured on 26 Dec 2026: 6,802 characters came through, 7,002 did not. */
export const LINK_MAX = 6000;
export const fits = (url: string) => encodeURIComponent(url).length <= LINK_MAX;

/** GitHub fills text boxes from a link and leaves a choice open, so the reason is not among `fields`. */
export const formLink = (repository: string, form: "1-tree" | "2-broken" | "3-idea", fields: Record<string, string>) =>
  `https://github.com/${repository}/issues/new?${new URLSearchParams({ template: `${form}.yml`, ...fields })}`.replace(/\+/g, "%20").replace(/%2F/g, "/");
