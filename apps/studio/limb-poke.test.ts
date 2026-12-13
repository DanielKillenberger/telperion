import { createElement, useRef } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { LimbPoke, pushBlock, useLimbPoke } from "./LimbPoke";

function Controls({ active = false, unavailable = "", drawer = false, started = false }) {
  const tool = useLimbPoke(useRef(null), unavailable, drawer);
  return createElement(LimbPoke, { tool: { ...tool, enabled:active, hint:started ? null : "start" } });
}

it("offers two named modes, defaulting to Orbit", () => {
  const html = renderToStaticMarkup(createElement(Controls));
  expect(html).toContain('role="group"');
  expect(html).toMatch(/aria-pressed="true".*Orbit.*aria-pressed="false".*Push branches/);
  expect(html.match(/<button/g)).toHaveLength(2);
  expect(html).not.toContain('poke-hint');
});

it("shows only a translucent circular halo over the moving branches", () => {
  const html = renderToStaticMarkup(createElement(Controls, { active:true, started:true }));
  const guide = html.match(/<svg[^>]*class="poke-guide".*?<\/svg>/)?.[0];
  expect(guide).toContain('<circle');
  expect(guide).toContain('fill="url(#poke-fill)"');
  expect(guide).not.toContain('<path');
});

it("explains the first drag only while Push is selected and waiting", () => {
  const html = renderToStaticMarkup(createElement(Controls, { active:true }));
  expect(html).toMatch(/aria-pressed="false".*Orbit.*aria-pressed="true".*Push branches/);
  expect(html).toContain("poke-hint");
  expect(html).toContain("Drag across a branch, then let go.");
  expect(renderToStaticMarkup(createElement(Controls, { active:true, started:true }))).not.toContain("poke-hint");
});

it("keeps Orbit available on a leaf and hides the row behind the mobile drawer", () => {
  const html = renderToStaticMarkup(createElement(Controls, { unavailable:"Choose Whole or Bare" }));
  expect(html).toMatch(/Orbit.*disabled="".*Choose Whole or Bare.*Push branches/);
  expect(renderToStaticMarkup(createElement(Controls, { drawer:true }))).toBe("");
});

it("lets the drawn tree be pushed on every tab, Blend included, and names what blocks it", () => {
  expect(pushBlock("whole", false, false, true)).toBe("");
  expect(pushBlock("bare", false, false, true)).toBe("");
  expect(pushBlock("leaf", false, false, true)).toBe("Choose Whole or Bare to push branches");
  expect(pushBlock("whole", true, false, true)).toBe("Timing in progress");
  expect(pushBlock("whole", false, true, true)).toBe("Growth in progress");
  expect(pushBlock("whole", false, false, false)).toBe("Waiting for a tree");
  const html = renderToStaticMarkup(createElement(Controls, { unavailable:pushBlock("whole", false, false, true) }));
  expect(html).not.toContain("disabled");
});
