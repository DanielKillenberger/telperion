import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { EMPTY_STATS } from "@telperion/render/metrics";
import { forestStart, LandscapeHud } from "./landscape-hud";

it("starts small on phones while keeping explicit densities and desktop parallelism", () => {
  expect(forestStart(0, true)).toEqual({ density: 8, workers: 2 });
  expect(forestStart(0, false)).toEqual({ density: 256, workers: undefined });
  expect(forestStart(8, true)).toEqual({ density: 8, workers: 2 });
  expect(forestStart(8, false)).toEqual({ density: 256, workers: undefined });
  expect(forestStart(37, true)).toEqual({ density: 8, workers: 2 });
  for (const density of [64, 256, 512, 1024]) {
    expect(forestStart(density, true)).toEqual({ density, workers: 2 });
    expect(forestStart(density, false)).toEqual({ density, workers: undefined });
  }
});

it.each([true, false])("keeps gusts available in calm with wind field %s", windField => {
  const noop = () => {};
  const html = renderToStaticMarkup(createElement(LandscapeHud, {
    debug: true, hud: { fps: 0, frameMs: 0, gpuMb: 0, stats: EMPTY_STATS },
    progress: null, density: 64, mood: "golden", windStrength: 0, windField,
    tourPlaying: false, tourTime: 0, duration: 30, hudHidden: false,
    onToggleTour: noop, onSeekTour: noop, onSelectDensity: noop, onSelectMood: noop,
    onWindChange: noop, onToggleWindField: noop, onGust: noop, onToggleHud: noop,
  }));
  expect(html).toContain(`aria-pressed="${windField}">Wind field</button>`);
  expect(html).toMatch(/<button [^>]*class="ls-btn">Send gust<\/button>/);
});
