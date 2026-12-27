import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import { loadModule } from "@telperion/render/module";
import { PRESETS, presetById } from "telperion";
import { PARAMETERS } from "telperion/internal/parameters";
import { presetToParams } from "@telperion/render/family";
import type { GrowerParams } from "@telperion/render/params";
import { admit, readRow, writeRow } from "@telperion/render/rows";
import { BOX, LINK_MAX, REASONS, TOO_EARLY } from "../../workers/mcp/src/form";
import { LABEL } from "../../workers/mcp/src/github";
import { address, ASKS, broken, report, SITE, TREE_MAX, wish, WRONG_MAX, type Seen } from "./report";
import { applyBaselineRouteOverrides, decodeRoute, type TreeRoute } from "./router";
import { blend, spaceOf } from "./tree-space";
import { changes } from "./fit/tools";

// The core blends, in the renderer's module.
beforeAll(loadModule);

const beech = presetToParams(presetById("european-beech"));
const seen = (params: GrowerParams, more: Partial<Seen> = {}): Seen => ({ params, blend: null, scene: null, version: "0.6.1, commit abc", ...more });
const typed = { tree: "Olive tree & sons", wrong: "The trunk is not hollow.\nIt has 100% bark + no holes #1" };
const words = { ...typed, reason: TOO_EARLY };
const stops = `What stops it? ${TOO_EARLY}`;
const formOf = (name: string) => readFileSync(`.github/ISSUE_TEMPLATE/${name}`, "utf8");
/** The parts of a form: kind, box and text. */
const parts = (form: string) => form.split(/^ {2}- type: /m).slice(1).map(text => ({ kind: text.match(/^\w+/)![0], id: text.match(/^ {4}id: (\w+)$/m)?.[1], label: text.match(/^ {6}label: (.+)$/m)?.[1], text }));
const edited: GrowerParams = { ...beech, seed: 99, family: { ...writeRow(beech.family, "/traits/form/shootMaxM", 0.5), age: 61 } };
const library = { id: "0f8fad5b-d9cb-469f-a165-70867728950e", name: "Copper oak", author: "Alba", licence: "CC0 1.0", provenance: { notes: "", sources: [], citations: {} } };

/** Every row a link can carry, moved off the preset: the most a person can change. */
const everything = PARAMETERS.reduce((params, row) => {
  if (row.path === "/age" || row.path === "/skeleton/seed") return params;
  const now = readRow(params.family, row.path);
  if (typeof now === "boolean") return { ...params, family: writeRow(params.family, row.path, !now) };
  const next = [0.123456789, 0.5, 1, 2, 3].map(n => (now ?? 0) + n * 0.37).concat(1, 2, 3).map(n => admit(row, n))
    .find(n => n !== null && n !== undefined && n !== now && admit(row, Number(String(n))) === n);
  return next === undefined ? params : { ...params, family: writeRow(params.family, row.path, next) };
}, beech);

const fields = (url: string) => Object.fromEntries(new URL(url).searchParams);
const opened = (at: string) => { const { pathname, search } = new URL(at); return decodeRoute(pathname, search); };
const same = (at: string, params: GrowerParams) => {
  const { params: got, warning } = opened(at);
  expect(warning).toBeNull();
  expect([got.seed, got.family.age]).toEqual([params.seed, params.family.age]);
  expect(changes(params, got)).toEqual({});
};

describe("a report of a tree that cannot be grown", () => {
  it("carries the words, the tree and what was changed", () => {
    const { url, paste } = report(words, seen(edited, { scene: "1 cut" }));
    const got = fields(url);
    expect(paste).toBeUndefined();
    expect(got).toMatchObject({ ...typed, template: "1-tree.yml", title: "Cannot be grown yet: Olive tree & sons" });
    expect(got.details).toBe([stops, "Started from: European beech", "Age: 61 years", "Seed: 99", "Also in the scene: 1 cut (the address does not hold them)",
      "Version: 0.6.1, commit abc", "Changed parameters: 1", "/traits/form/shootMaxM = 0.5"].join("\n"));
    expect(got.address.startsWith(SITE + "/tree/european-beech?")).toBe(true);
    same(got.address, edited);
  });

  it("asks for one of three reasons, in the words Studio and the MCP server use", () => {
    const form = formOf("1-tree.yml"), reason = parts(form).find(p => p.id === "reason")!;
    expect(reason.kind).toBe("dropdown");
    expect([...reason.text.matchAll(/^ {8}- (?!\*)(.+)$/gm)].map(found => found[1])).toEqual(REASONS);
    expect(reason.text).not.toContain("multiple:");
    for (const says of REASONS) {
      expect(ASKS[says].ask).toBeTruthy();
      expect(form.split(`- **${says}:**`)).toHaveLength(3);
    }
    expect(parts(form).filter(p => p.text.includes("required: true")).map(p => p.id)).toEqual(["tree", "reason", "wrong", "address"]);
    for (const [id, label] of Object.entries(BOX)) expect(parts(form).find(p => p.id === id)?.label).toBe(label);
    expect(form).toContain(`labels: ["${LABEL}"]`);
  });

  it("fills in only text boxes the forms on GitHub have", () => {
    for (const url of [report(words, seen(edited)).url, wish("A fig"), broken(seen(edited))]) {
      const { template, title, ...boxes } = fields(url), form = formOf(template);
      if (title) expect(title.startsWith(form.match(/^title: "(.+)"$/m)![1])).toBe(true);
      expect(Object.keys(boxes).length).toBeGreaterThan(0);
      // GitHub leaves a choice open, whatever the link says.
      for (const id of Object.keys(boxes)) expect(parts(form).find(p => p.id === id)?.kind).toMatch(/^(input|textarea)$/);
    }
  });

  it("shows the other ways from the form and from Studio", () => {
    const form = formOf("1-tree.yml");
    for (const link of [wish(""), broken(seen(beech)).split("&")[0]]) expect(form).toContain(`(${link})`);
    expect(fields(broken(seen(everything))).address).toMatch(/^The address is too long for a link\. Started from: European beech, Age: 40 years, Seed: 42, Version: [^,]+, commit abc$/);
    expect(fields(wish("A fig")).want).toContain("A fig");
    same(fields(broken(seen(edited))).address, edited);
  });

  it("opens every built-in tree, a blend and a changed library tree as they stand", () => {
    for (const preset of PRESETS) same(address(seen(presetToParams(preset))), presetToParams(preset));
    const ids = ["european-beech", "norway-spruce"], weights = [0.25, 0.75];
    const mixed = blend(spaceOf(ids.map(id => presetToParams(presetById(id)).family)), weights, 5);
    expect(opened(address(seen(mixed, { blend: { ids, weights, says: "" } }))).route).toMatchObject({ mode: "blend", weights, seed: 5 });
    expect(fields(report(words, seen(mixed, { blend: { ids, weights, says: "European beech 25% & Norway spruce 75%" } })).url).details)
      .toMatch(/^What stops it\? .+\nStarted from: Blended from European beech 25% & Norway spruce 75%\n/);
    // Taken into the editor, it is written out against its first tree.
    same(address(seen({ ...mixed, blend: "Blended from two" })), mixed);

    const published = { ...beech, library, seed: beech.preset.skeleton.seed };
    const changed = { ...published, family: edited.family, seed: 7 };
    const { route, hasExplicitAge: age, hasExplicitSeed: seed } = opened(address(seen(changed)));
    expect(route).toMatchObject({ communityId: library.id });
    const { params } = applyBaselineRouteOverrides(published, route as TreeRoute, { age, seed });
    expect(changes(changed, params)).toEqual({});
    expect(params.seed).toBe(7);
  });

  it("keeps every word when the tree is too long for the link", () => {
    expect(Object.keys(changes(beech, everything)).length).toBeGreaterThan(300);
    const { url, paste, into } = report(words, seen(everything));
    expect(fields(url)).toMatchObject(typed);
    expect(into).toBe(BOX.address);
    expect(paste).toContain(stops);
    same(paste!.match(/^Address: (.+)$/m)![1], everything);
    expect(paste).toContain("/traits/form/shootMaxM = ");
  });

  it("gives longer lists up before the address, and says so", () => {
    const some = Object.entries(changes(beech, everything)).slice(0, 60)
      .reduce((params, [path, value]) => ({ ...params, family: writeRow(params.family, path, value ?? undefined) }), beech);
    const { url, paste } = report(words, seen(some));
    expect(paste).toBeUndefined();
    expect(fields(url).details).toContain("Changed parameters: 60, all of them in the address");
    same(fields(url).address, some);
  });

  it("keeps every word when the words alone are too long, in any script", () => {
    for (const letter of ["樹", "🌳", "%", "a", " x"]) {
      const long = { reason: TOO_EARLY, tree: letter.repeat(TREE_MAX / letter.length), wrong: letter.repeat(WRONG_MAX / letter.length) };
      for (const tree of [seen(beech), seen(everything)]) {
        const { url, paste = "", into } = report(long, tree), got = fields(url);
        expect(encodeURIComponent(url).length).toBeLessThanOrEqual(LINK_MAX);
        expect(got.tree).toBe(long.tree);
        expect(got.wrong ?? paste).toContain(long.wrong);
        expect(`${got.address}\n${paste}`).toContain(address(tree));
        expect(got.details ?? paste).toContain(stops);
        if (!got.wrong) expect(into).toBe(BOX.wrong);
        // The form asks for both, so what the link leaves empty is what gets pasted.
        for (const [box, label] of [["wrong", BOX.wrong], ["address", BOX.address]]) expect(!!got[box] || into === label).toBe(true);
      }
    }
  });
});
