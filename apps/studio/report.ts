import { entryOf, sourceTree } from "./trees";
import { changes } from "./fit/tools";
import { encodeRoute, routeFromStudioState, type StudioRoute } from "./router";
import type { GrowerParams } from "@telperion/render/params";

/* A tree that cannot be grown yet, as a filled-in issue on GitHub. The person
   reads it there and sends it; nothing leaves the Studio by itself. The fields
   are those of `.github/ISSUE_TEMPLATE/1-tree.yml`. */

export const SITE = "https://telperion.killenberger.com";
const FORM = "https://github.com/DanielKillenberger/telperion/issues/new?template=1-tree.yml";

/** The longest link, percent-encoded once more as GitHub's sign-in page carries it.
 *  Measured on 26 Dec 2026: 6,802 characters came through, 7,002 did not. */
export const LINK_MAX = 6000;
export const TREE_MAX = 100, WRONG_MAX = 1500;

export interface Words { tree: string; wrong: string }

/** The tree on the canvas, for whoever opens the report. */
export interface Seen {
  params: GrowerParams;
  /** A blend still in the Blend tab: its species and weights, and those in words. */
  blend: { ids: string[]; weights: number[]; says: string } | null;
  /** The obstacles and cuts it stands with, which no address holds. */
  scene: string | null;
  version: string;
}

/** The address that opens this tree for anybody. A gift's own address and a look
 *  kept on this computer are left out: the tree is written out in full instead. */
export function address({ params, blend }: Seen): string {
  const bare = { view: "whole", wind: 0, colliders: false, panelHidden: false } as const;
  const route: StudioRoute = routeFromStudioState({
    ...bare, params, tab: blend ? "Blend" : "Trees", communityId: params.library?.id ?? null, giftId: null, look: null,
    explorerIds: blend?.ids ?? [], explorerWeights: blend?.weights ?? [], twoTreesPair: null,
  });
  const entry = params.library && entryOf(params);
  // A slash may stand as it is in a query, and is shorter.
  return SITE + encodeRoute(route, entry && { seed: entry.seed, age: entry.family.age }).replace(/%2F/g, "/");
}

/** What the Studio knows of the tree, a line each. */
function facts({ params, blend, scene, version }: Seen, list: boolean): string {
  const { library, family } = params;
  const from = blend ? "Blended from " + blend.says : params.blend
    ?? (library ? `${library.name} by ${library.author}, from the library` : sourceTree(params)?.name ?? "a tree of its own");
  const changed = blend ? [] : Object.entries(changes({ ...params, family: params.preset }, params))
    .filter(([path]) => path !== "/age" && path !== "/skeleton/seed");
  return [
    `Started from: ${from}`, `Age: ${family.age} years`, `Seed: ${params.seed}`,
    ...(scene ? [`Also in the scene: ${scene} (the address does not hold them)`] : []),
    `Version: ${version}`,
    `Changed parameters: ${changed.length || "none"}${changed.length && !list ? ", all of them in the address" : ""}`,
    ...(list ? changed.map(([path, value]) => `${path} = ${value ?? "automatic"}`) : []),
  ].join("\n");
}

/** The link to GitHub's filled-in form. `paste` is what did not fit into it, to be
 *  copied first, and `into` the box it belongs in. */
export function report({ tree, wrong }: Words, seen: Seen): { url: string; paste?: string; into?: string } {
  const at = address(seen), full = facts(seen, true);
  const link = (fields: Record<string, string>) => `${FORM}&${new URLSearchParams({ title: `Cannot be grown yet: ${tree}`, tree, ...fields })}`
    .replace(/\+/g, "%20").replace(/%2F/g, "/");
  const all = `Address: ${at}\n${full}`;
  const ways = [
    { url: link({ wrong, address: at, details: full }) },
    { url: link({ wrong, address: at, details: facts(seen, false) }) },
    { url: link({ wrong }), paste: all, into: "From Tree Studio" },
  ];
  return ways.find(({ url }) => encodeURIComponent(url).length <= LINK_MAX)
    ?? { url: link({}), paste: `${wrong}\n\n${all}`, into: "What is wrong or missing?" };
}
