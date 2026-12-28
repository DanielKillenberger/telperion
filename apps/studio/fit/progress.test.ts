import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { OPENING_PARAMS } from "@telperion/render/params";
import type { Look, State } from "../maker/state";
import { comparison, Progress } from "./Progress";

function look(n: number, height: number): Look {
  return {
    n, picture: "data:image/webp;base64,AAAA", said: "Look at the leaves.",
    tree: OPENING_PARAMS, met: 1, asked: 2, season: "leaf",
    measures: [
      { name: "height_m", is: height, low: 8, high: 20, met: true },
      { name: "trunk_m", is: 0.32, low: 0.4, high: 0.8, met: false },
    ],
  };
}

const state: State = {
  species: "Paper birch", scientific: "Betula papyrifera", trees: 4,
  doing: "growing", said: "The tip is too narrow.",
  looks: [look(1, 14.1), look(2, 12.6)],
  facts: [{ name: "height_m", low: 15, high: 20, source: "Field notes" }],
};
const html = (patch: Partial<State>, connection?: string, restoreDisabled = false) => renderToStaticMarkup(createElement(Progress, {
  state: { ...state, ...patch }, connection, restoreDisabled, restore: () => {}, actions: "Take over", children: null,
}));

it("compares published facts with the retained look, even if the last look was different", () => {
  const out = html({ doing: "finished", finish: {
    tree: OPENING_PARAMS, look: 1, belief: "second look", stands: {}, gaps: ["Bark too flat"], left: [],
  } });
  for (const text of ["Needs review", "Look 1 · Kept by eye", "Look 1 · Average across seeds", "Field notes", "14.1 m", "15–20 m", "Bark too flat", "Use look 1", "Use look 2"]) {
    expect(out).toContain(text);
  }
  expect(out).not.toContain("12.6 m");
  expect(out.match(/<img /g)).toHaveLength(2);
  expect(out).toContain('data-active="false"');
});

it("keeps one-sided and absent measurements distinct and converts both columns", () => {
  expect(comparison({ name: "trunk_diameter_m", low: 0.4, source: "" }, state.looks[0]))
    .toEqual({ label: "Trunk diameter", published: "at least 40 cm", actual: "32 cm" });
  expect(comparison({ name: "leaf_width_m", high: 0.01, source: "" }, state.looks[0]))
    .toMatchObject({ published: "up to 1 cm", actual: "—" });
  expect(comparison({ name: "height_m", source: "" })).toMatchObject({ published: "—", actual: "—" });
});

it("shows actual activity without inventing a percentage or a reference", () => {
  for (const doing of ["thinking", "growing", "drawing"] as const) {
    const out = html({ doing, facts: [], looks: [] });
    expect(out).toContain('data-active="true"');
    expect(out).toContain(state.said);
    expect(out).not.toMatch(/%|Published|History/);
  }
  expect(html({}, "Disconnected")).toContain("Disconnected");
  expect(html({}, "Disconnected")).toContain('data-active="false"');
});

it("never turns malformed bounds into a number", () => {
  const fact = JSON.parse('{"name":"height_m","source":"","low":null,"high":18}');
  expect(comparison(fact).published).toBe("up to 18 m");
  expect(comparison({ ...fact, low: 7, high: Infinity }).published).toBe("at least 7 m");
});

it("leaves out malformed sources from the client", () => {
  const facts = JSON.parse('[{"name":"height_m","source":{"title":"Guide"}}]');
  expect(html({ facts })).not.toContain("Sources");
});

it("keeps history while waiting for the AI and can pause restoration while the canvas is in use", () => {
  const waiting = html({}, "Waiting for AI…");
  expect(waiting).toContain("Waiting for AI…");
  expect(waiting).toContain("Use look 1");
  expect(waiting).toContain('data-active="false"');
  const restoreDisabled = html({ doing: "taken" }, undefined, true);
  expect(restoreDisabled.match(/<button[^>]+disabled[^>]+aria-label="Use look/g)).toHaveLength(2);
});
