import { entryOf, sourceTree } from "./trees";
import { changes } from "./fit/tools";
import { encodeRoute, routeFromStudioState, type StudioRoute } from "./router";
import type { GrowerParams } from "@telperion/render/params";
import { BOX, fits, formLink, NO_SETTING, TOO_EARLY, WRONG, type Reason } from "../../workers/mcp/src/form";
import { REPOSITORY } from "../../workers/mcp/src/github";

/* A tree that cannot be grown yet, as a filled-in issue on GitHub. The person
   reads it there and sends it; nothing leaves the Studio by itself. The fields
   are those of `.github/ISSUE_TEMPLATE/1-tree.yml`. */

export const SITE = "https://telperion.killenberger.com";
export const TREE_MAX = 100, WRONG_MAX = 1500;

/** Each reason in one line, and what we then have to know. */
export const ASKS: Record<Reason, { means: string; ask: string; example: string }> = {
  [NO_SETTING]: { means: "The tree has something that no setting makes.",
    ask: "Which part is it, and what does it do on the real tree?", example: "e.g. The trunk. It is hollow, and you can stand inside it." },
  [WRONG]: { means: "You change it, and the tree does something else, or nothing.",
    ask: "Which setting is it? What should it do, and what does it do?", example: "e.g. Twig droop. The twigs should hang, but they stay as they are." },
  [TOO_EARLY]: { means: "It does the right thing, but you cannot turn it far enough.",
    ask: "Which setting is it, and what value does the tree need?", example: "e.g. Root flare stops at 8. The roots of this fig need about 15." },
};

export interface Words { tree: string; reason: Reason | ""; wrong: string }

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
export function report({ tree, reason, wrong }: Words, seen: Seen): { url: string; paste?: string; into?: string } {
  // GitHub takes no choice from a link, so the reason chosen here stands in the text too.
  const says = (list: boolean) => `${BOX.reason} ${reason}\n${facts(seen, list)}`;
  const at = address(seen), full = says(true), all = `Address: ${at}\n${full}`;
  const link = (fields: Record<string, string>) => formLink(REPOSITORY, "1-tree", { title: `Cannot be grown yet: ${tree}`, tree, ...fields });
  const ways = [
    { url: link({ wrong, address: at, details: full }) },
    { url: link({ wrong, address: at, details: says(false) }) },
    { url: link({ wrong }), paste: all, into: BOX.address },
  ];
  // The form asks for an address, so its box says where the pasted one stands.
  return ways.find(({ url }) => fits(url))
    ?? { url: link({ address: `It stands under “${BOX.wrong}”` }), paste: `${wrong}\n\n${all}`, into: BOX.wrong };
}

/** The way for somebody who only misses a tree. */
export const wish = (tree: string) => formLink(REPOSITORY, "3-idea", tree ? { want: `I would like to have this tree: ${tree}` } : {});

/** The way for a tree that fails or comes out broken. */
export function broken(seen: Seen): string {
  const url = formLink(REPOSITORY, "2-broken", { address: address(seen) });
  // The browser's own address may be that of a gift, so nobody is asked to copy it.
  const known = facts(seen, false).split("\n").slice(0, -1).join(", ");
  return fits(url) ? url : formLink(REPOSITORY, "2-broken", { address: `The address is too long for a link. ${known}` });
}
