import { afterEach, expect, it, vi } from "vitest";
import { suspendJob } from "./page-active";

afterEach(() => { vi.unstubAllGlobals(); });

it("pauses unfinished work only for a cached phone page and cancels a pending restart", () => {
  const page = new EventTarget();
  vi.stubGlobal("window", page);
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  const stop = vi.fn(), start = vi.fn();
  const cancel = suspendJob(stop, start);
  const hide = (persisted: boolean) => page.dispatchEvent(Object.assign(new Event("pagehide"), { persisted }));
  const show = () => page.dispatchEvent(new Event("pageshow"));
  hide(false);
  show();
  expect(stop).not.toHaveBeenCalled();
  expect(start).not.toHaveBeenCalled();
  hide(true);
  expect(stop).toHaveBeenCalledOnce();
  show();
  expect(start).toHaveBeenCalledOnce();
  hide(true);
  cancel();
  show();
  expect(stop).toHaveBeenCalledTimes(2);
  expect(start).toHaveBeenCalledOnce();
});
