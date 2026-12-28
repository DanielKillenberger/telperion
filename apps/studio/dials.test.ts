import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { OPENING_PARAMS } from "@telperion/render/params";
import { Studio } from "./dials";

it("keeps the neighbours' slider at both of its ends", () => {
  for (const neighbourCloseness of [0, 0.4, 1]) {
    const params = structuredClone(OPENING_PARAMS);
    params.family.traits.form.neighbourCloseness = neighbourCloseness;
    const html = renderToStaticMarkup(createElement(Studio, { params, setParams: () => {} }));
    expect(html, `at ${neighbourCloseness}`).toMatch(/aria-label="Grown among neighbours slider"[^>]*min="0" max="1"/);
    expect(html).toContain("in a dense wood");
  }
});
