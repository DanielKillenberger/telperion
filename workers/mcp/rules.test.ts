import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { beyond, coded, points, proposal, proven, specimens } from "./src/rules";

/* The cases scripts/tree-check/test_cases.py runs against the Python rules. */
const cases = JSON.parse(readFileSync(new URL("../../scripts/tree-check/cases.json", import.meta.url), "utf8"));

describe("the tree check's rules, as the repository has them", () => {
  it("tries the same values", () => {
    for (const { row, values } of cases.points) expect(points(row)).toEqual(values.map((v: number) => expect.closeTo(v, 9)));
  });
  it("asks the same proof of a row", () => {
    for (const { note, row, entry, start, tried, defect, missing } of cases.proven) {
      expect(proven("/a/b", row, entry, start, tried), note).toEqual({ defect, missing });
    }
  });
  it("asks the same of a proposed parameter", () => {
    for (const { note, proposal: next, tree, rows, missing } of cases.proposal) expect(proposal(next, tree, rows), note).toEqual(missing);
  });
  it("reads numbers the same way", () => {
    for (const { args, found } of cases.beyond) expect(beyond(...args as Parameters<typeof beyond>)).toEqual(found);
    for (const { seeds, found } of cases.specimens) expect(specimens(seeds)).toEqual(found);
  });
  it("puts a judge's answer together the same way", () => {
    for (const { found, own, verdict } of cases.coded) expect(coded(found, own)).toBe(verdict);
  });
});
