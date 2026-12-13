import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { initialPoke, PokeSettingsPanel } from "./LimbPoke";

it("describes tree-relative metres, force and pinning with native controls", () => {
  const html = renderToStaticMarkup(createElement(PokeSettingsPanel, {
    settings: initialPoke, size:12, update:() => {}, close:() => {},
  }));
  expect(html).toContain('aria-label="Radius"');
  expect(html).toContain('aria-valuetext="1.2 m"');
  expect(html).toContain('aria-valuetext="1.0×"');
  expect(html).toContain('type="checkbox"');
  expect(html).toContain("Pin obstacle");
  expect(html).not.toContain("checked");
});
