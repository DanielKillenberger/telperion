import { describe, expect, it } from "vitest";
import judged from "./stands-by-eye.json";
import { stands } from "./stands";

const grown = (height: number | null, width: number | null) =>
  ({ height_m: { value: height }, crown_width_m: { value: width } });
type Row = [string, number, number | null, boolean];
const off = (rows: unknown[]) => (rows as Row[]).filter(([, h, w, eye]) => stands(grown(h, w)).stands !== eye).map(([key]) => key);

describe("what stands as a tree", () => {
  it("agrees with the eye on the trees its bounds were set on", () => {
    expect(off(judged.setOn)).toEqual([]);
  });

  it("agrees on at least 54 of the 60 trees it had not seen, and refuses none that stands", () => {
    expect(judged.testedOn).toHaveLength(60);
    // A bare whip 21 m tall, and a tuft on the ground wider than it is high: both let through.
    expect(off(judged.testedOn)).toEqual(["p1-08", "C1-009"]);
  });

  it("says why, in words", () => {
    expect(stands("root plate").why).toBe("the generator refuses it: root plate");
    expect(stands({}).why).toBe("it has no measurable size");
    expect(stands(grown(NaN, 3)).stands).toBe(false);
    expect(stands(grown(1.1, null)).why).toBe("it grew no crown");
    expect(stands(grown(10, 0.4)).why).toBe("it is a bare pole without a crown");
    expect(stands(grown(1.5, 0.5)).why).toBe("it is a stub 1.5 m tall");
    expect(stands(grown(1.5, 3))).toEqual({ stands: true, why: "" });
  });
});
