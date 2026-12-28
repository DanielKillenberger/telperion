import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { OPENING_PARAMS } from "@telperion/render/params";
import { controls } from "@telperion/render/panel";
import { matchesItem } from "./color";
import { shapeNames, Studio } from "./dials";

it("keeps the neighbours' slider at both of its ends", () => {
  for (const neighbourCloseness of [0, 0.4, 1]) {
    const params = structuredClone(OPENING_PARAMS);
    params.family.traits.form.neighbourCloseness = neighbourCloseness;
    const html = renderToStaticMarkup(createElement(Studio, { params, setParams: () => {} }));
    expect(html, `at ${neighbourCloseness}`).toMatch(/aria-label="Grown among neighbours slider"[^>]*min="0" max="1"/);
    expect(html).toContain("in a dense wood");
  }
});

it("finds a trait by the name the Shape panel gives it", () => {
  const rows = controls(OPENING_PARAMS.preset).flatMap(g => g.controls);
  const found = (filter: string) => rows.filter(row => matchesItem(row, filter, shapeNames.get(row.id))).map(row => row.id);
  expect(found("Grown among neighbours")).toEqual(["/traits/form/neighbourCloseness"]);
  expect(found("neighbour closeness")).toContain("/traits/form/neighbourCloseness");
  expect(found("Bloom opening")).toEqual(expect.arrayContaining(["/bloom/open", "/supernatural/bloom/open"]));
});
