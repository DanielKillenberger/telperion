import { expect, it, vi } from "vitest";
import { loadModule } from "@telperion/render/module";
import { createViews, type View } from "./views";
import type { Find } from "./finds";
import { candidate } from "./space";

it("remembers a dozen sheets, and leads no way back to one it let go", async () => {
  await loadModule();
  const views = createViews({ stage: () => null, canvas: () => null, hands: 1 });
  const params = candidate(1), find = (n: number): Find => ({ key: "o07~abcd~n0" + n.toString(36), params });
  let view: View = views.all(null);
  const made: View[] = [];
  const gone: View[] = [];
  for (let n = 0; n < 40; n++) {
    view = views.like(find(n), [], view);
    vi.spyOn(view.sheets, "dispose").mockImplementation(() => { gone.push(made[n]); });
    made.push(view);
  }
  expect(gone).toEqual(made.slice(0, 29));
  let steps = 0;
  for (let at: View = view; at.kind !== "all"; at = at.back) { expect(gone).not.toContain(at); steps++; }
  expect(steps).toBe(11);
  expect(views.like(find(39), [], made[2])).toBe(view);
});
