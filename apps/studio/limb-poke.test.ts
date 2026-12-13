import { createElement, useRef } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { LimbPoke, pushState, useLimbPoke } from "./LimbPoke";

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

const drawn = { blending:false, view:"whole" as const, pair:false, measuring:false, growing:false, built:true };

it("lets the blended tree be pushed, whatever view Sculpt last chose", () => {
  for (const view of ["whole", "bare", "leaf"] as const)
    expect(pushState({ ...drawn, blending:true, view })).toEqual({ unavailable:"", resting:false });
  const html = renderToStaticMarkup(createElement(Controls, { unavailable:pushState({ ...drawn, blending:true }).unavailable }));
  expect(html).not.toContain("disabled");
});

it("still names what blocks a push on a leaf, during timing or growth and before a tree", () => {
  expect(pushState({ ...drawn, view:"leaf" }).unavailable).toBe("Choose Whole or Bare to push branches");
  for (const blending of [false, true]) {
    expect(pushState({ ...drawn, blending, measuring:true }).unavailable).toBe("Timing in progress");
    expect(pushState({ ...drawn, blending, growing:true }).unavailable).toBe("Growth in progress");
    expect(pushState({ ...drawn, blending, built:false }).unavailable).toBe("Waiting for a tree");
  }
});

it("rests the brush beside a pair on every tab without forgetting the chosen mode", () => {
  // An empty reason keeps the selection; only a reason clears it (useLimbPoke).
  for (const blending of [false, true])
    expect(pushState({ ...drawn, blending, view:"leaf", pair:true })).toEqual({ unavailable:"", resting:true });
});
