import { expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { check, FOLDER, problems, references } from "./dossiers.mjs";

it("holds fifteen dossiers that are botany an author can cite", () => {
  const { species, found } = check();
  expect(found).toEqual([]);
  expect(species).toHaveLength(15);
  for (const { slug } of species) {
    const text = readFileSync(join(FOLDER, slug + ".md"), "utf8");
    expect(text, slug).not.toMatch(/\/(traits|bark|leaf|crown|bloom|supernatural)\//);
    expect(references(text).length, slug).toBeGreaterThanOrEqual(3);
  }
});

it("names what is wrong with a dossier", () => {
  const good = readFileSync(join(FOLDER, "river-birch.md"), "utf8");
  expect(problems(good)).toEqual([]);
  const broken = (change, said) => expect(problems(change(good)).join("\n")).toContain(said);
  broken(text => text + "\nSet /traits/form/apicalControl low.", "generator row path under /traits/");
  broken(text => text.replace("Fast-growing", "Raise storageParenchyma; fast-growing"), "generator row storageParenchyma");
  broken(text => text.replace("Fast-growing", "Start from the birch preset; fast-growing"), 'mentions "preset"');
  for (const tool of ["get_studio_state", "select_preset", "set_tree_basics", "publish_to_library"])
    broken(text => text.replace("Fast-growing", `Call ${tool}; fast-growing`), "a dossier is botany");
  broken(text => text.replace(/490 kg\/m³/, "light").replace(/590 kg\/m³/, "heavy"), "no wood density in kg/m³");
  broken(text => text.replace("## Crown and branching", "## Crown"), 'no "## Crown and branching" section');
  broken(text => text.replace(/- Crown width:[^\n]*\n/, ""), "lacks a crown width in metres");
  broken(text => text.replace(/^[3-9]\. .*\n/gm, ""), "fewer than 3 reference URLs");
  broken(text => text.replace("https://en.wikipedia.org", "http://en.wikipedia.org"), "not a public https URL");
});
