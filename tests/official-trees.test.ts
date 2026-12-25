// An official tree is the shipped preset wherever it is read, whatever the
// Library's database was seeded with; a published tree is the stored one.
import { execFileSync } from "node:child_process";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Card } from "../apps/studio/library-live";
import { CATALOGUE } from "../src/browser/presets.generated";

const ID = "yoshino-cherry";
const NEW_LENGTH = 0.2;
const shipped = CATALOGUE.filter(entry => entry.id !== "ordinary");

let call: (path: string, init?: RequestInit) => Promise<Response>;
let published: string;
let stored: Record<string, unknown>;

/** A Library seeded and published into by this build, then read by a build that ships another cherry. */
beforeEach(async () => {
  const before = await import("./fixtures/library-env");
  const library = before.local();
  library.sql.exec(execFileSync(process.execPath, ["scripts/library-seed.mjs"], { encoding: "utf8" }));
  const { family } = shipped.find(entry => entry.id === ID)!;
  const tree = { ...before.data, common_name: "Yoshino cherry", tags: [ID], family, seed: family.skeleton.seed, age: family.age };
  published = (await (await library.post(tree)).json()).id;
  stored = library.sql.prepare("SELECT * FROM trees WHERE id=?").get(published) as Record<string, unknown>;

  const next = structuredClone(CATALOGUE);
  next.find(entry => entry.id === ID)!.family.element.length = NEW_LENGTH;
  vi.resetModules();
  vi.doMock("../src/browser/presets.generated", () => ({ CATALOGUE: next }));
  vi.doMock("../apps/studio/Portrait", () => ({ Portrait: ({ tree }: { tree: unknown }) => JSON.stringify(tree) }));
  const { onRequest } = await import("../functions/api/[[path]]");
  call = (path, init) => onRequest({ env: library.env, request: new Request("http://localhost/api/" + path, init) });
  vi.stubGlobal("fetch", (path: string, init?: RequestInit) => call(path.replace("/api/", ""), init));
});
afterEach(() => {
  vi.doUnmock("../src/browser/presets.generated");
  vi.doUnmock("../apps/studio/Portrait");
  vi.resetModules();
  vi.unstubAllGlobals();
});

const json = async (path: string) => (await call(path)).json();

it("answers GET /api/trees/<id> with the shipped values", async () => {
  const tree = await json("trees/" + ID);
  expect(tree.family_json.element.length).toBe(NEW_LENGTH);
  expect(tree).toMatchObject({ id: ID, tier: "official", status: "published", tags_json: [ID] });
});

it("answers a page of families with the shipped values", async () => {
  const { cards } = await json("trees?tier=official&families=1");
  expect(cards.find((card: Card) => card.id === ID).family_json.element.length).toBe(NEW_LENGTH);
});

// A library card, a `?tree=` link and the Live page all open a tree through this one call.
it("opens the shipped tree in the Studio", async () => {
  const { libraryTree } = await import("../apps/studio/trees");
  const { params } = await libraryTree("?tree=" + ID, new AbortController().signal, async () => ({ buildMs: 0 }));
  expect(params.family.element.length).toBe(NEW_LENGTH);
  expect(params.preset).toEqual(params.family);
  expect(params.library).toMatchObject({ id: ID, name: "Yoshino cherry", author: "Telperion" });
});

it("draws a card's picture from the shipped tree", async () => {
  const { OfficialPortrait } = await import("../apps/studio/Library");
  const { createElement } = await import("react");
  const { renderToStaticMarkup } = await import("react-dom/server");
  expect(renderToStaticMarkup(createElement(OfficialPortrait, { id: ID }))).toContain(`length&quot;:${NEW_LENGTH},`);
});

it("returns a published tree exactly as it is stored", async () => {
  const parsed = Object.fromEntries(Object.entries(stored).map(([key, value]) =>
    [key.replace(/^(tags)_json$/, "$1"), key.endsWith("_json") ? JSON.parse(String(value)) : value]));
  const { tags, ...rest } = parsed;
  expect(await json("trees/" + published)).toEqual({ ...rest, tags_json: tags });
  const { cards } = await json("trees?tier=community&families=1");
  expect(cards).toEqual([Object.fromEntries(["id", "tier", "common_name", "scientific_name", "author",
    "thumb_key", "created_at", "family_json", "tags"].map(key => [key, parsed[key]]))]);
});

it("lists, searches, tags and pages the same official trees", async () => {
  const ids = async (query: string) => (await json("trees?" + query)).cards.map((card: Card) => card.id);
  const all = shipped.map(entry => entry.id).sort().reverse();
  expect(await ids("tier=official")).toEqual(all);
  expect(await ids("tier=official&q=CHERRY")).toEqual([ID]);
  expect((await ids("tag=" + ID)).sort()).toEqual([published, ID].sort());
  const paged: string[] = [];
  let cursor: string | null = "";
  do {
    const page: { cards: Card[]; cursor: string | null } = await json("trees?tier=official&limit=4" + (cursor && "&cursor=" + cursor));
    paged.push(...page.cards.map(card => card.id));
    cursor = page.cursor;
  } while (cursor);
  expect(paged).toEqual(all);
  expect((await json("trees/summary")).total).toBe(all.length + 1);
});
