import { describe, expect, it } from "vitest";

import { PRESETS } from "telperion";
import { PARAMETERS, type Parameter } from "telperion/internal/parameters";

import { admit, readRow, shownRows, slider } from "./rows";

function leaves(value: unknown, at: string, out: Map<string, unknown>): Map<string, unknown> {
  if (typeof value === "object" && value !== null) {
    for (const [key, inner] of Object.entries(value)) leaves(inner, `${at}/${key}`, out);
  } else out.set(at, value);
  return out;
}

function row(path: string): Parameter {
  const found = PARAMETERS.find(p => p.path === path);
  if (found === undefined) throw Error(`no row ${path}`);
  return found;
}

describe("the generated metadata", () => {
  it.each(PRESETS.map(preset => [preset.id, preset] as const))(
    "names every row of %s's wire, and only those, with its type",
    (_id, preset) => {
      const { id: _ignored, name: _name, note: _note, ...family } = preset;
      const wire = leaves(family, "", new Map());
      // An engine species' /space rows are judged by the engine, not the
      // catalogue's metadata; the harness reaches them in fn-198 task 3.
      for (const path of [...wire.keys()]) if (path.startsWith("/space/")) wire.delete(path);
      const paths = new Set(PARAMETERS.map(p => p.path));
      for (const path of wire.keys()) expect(paths, path).toContain(path);
      for (const p of PARAMETERS) {
        const value = readRow(family, p.path);
        if (p.optional && value === undefined) continue;
        expect(typeof value, p.path).toBe(p.kind === "switch" ? "boolean" : "number");
      }
    },
  );
});

describe("shownRows", () => {
  it("draws only the rows the mature build reads", () => {
    const shown = shownRows().map(p => p.path);
    // Read by a stage of the build: the grown tree's trunk, not the scaffold's.
    expect(shown).toContain("/radii/trunkRadius");
    // Checked, never read past the check (fn-212 R2); the engine grows no
    // scaffold habit (fn-198), so neither is a control (fn-284).
    expect(shown).not.toContain("/shellDepth");
    expect(shown).not.toContain("/skeleton/habit/lateralOrders");
    // The engine grows the tree to its age (fn-198).
    expect(shown).toContain("/age");
    expect(shown).not.toContain("/canopy/spacing");
  });
});

describe("the control's arithmetic", () => {
  const stations = row("/skeleton/twigs/twig/stationsPerInternode");
  const contact = row("/canopy/surfaceContact");

  it("groups and labels a row as the catalogue states it", () => {
    expect([contact.group, contact.label]).toEqual(["leaves", "surface contact"]);
    expect([row("/canopy/rosetteFronds").group, row("/canopy/rosetteFronds").label]).toEqual(["leaves", "rosette fronds"]);
    expect(row("/radii/trunkRadius").label).toBe("leaf box: wood radius");
    expect(row("/skeleton/bias/supernatural/writheAmplitude").group).toBe("supernatural");
  });

  it("slides over the tuning window, widened to the value, at a notch that resolves it", () => {
    expect(slider(contact, 0.4)).toEqual({ ends: [0, 1], notch: 0.001 });
    expect(slider(row("/element/lobeCount"), 6)).toEqual({ ends: [0, 8], notch: 1 });
    expect(slider(stations, 1)?.notch).toBe(1);
    const unbounded = { ...PARAMETERS.find(p => p.high === Infinity)!, dial: undefined };
    expect(slider(unbounded, 1)).toBeNull();
    /* Windows as wide as the validation bounds: a notch of metres or of
       millions of degrees cannot move a 5 mm twig or a 137.508 degree
       divergence, so the exact number box serves them alone. */
    expect(slider(row("/skeleton/twigs/twig/diameter"), 0.005)).toBeNull();
    expect(slider(row("/canopy/divergence"), 137.508)).toBeNull();
  });

  it("admits a number as the row does", () => {
    expect(admit(stations, 2.6)).toBe(3);
    expect(admit(stations, 99)).toBe(stations.high);
    expect(admit(contact, -1)).toBe(0);
    expect(admit(contact, Number.NaN)).toBeNull();
    const open = PARAMETERS.find(p => p.lowOpen && !p.zero)!;
    expect(admit(open, open.low)).toBeNull();
  });
});

describe("retired legacy rows", () => {
  it("carries none of the 75 retired scaffold, radii, or shellDepth rows", () => {
    for (const retired of [
      "/shellDepth",
      "/skeleton/attractors",
      "/skeleton/samplingAttemptsPerAttractor",
      "/skeleton/step",
      "/skeleton/habit/apicalDominance",
      "/skeleton/habit/codominance",
      "/skeleton/habit/stemDivergence",
      "/skeleton/envelope/height",
      "/skeleton/growth/maxNodes",
      "/skeleton/bias/gravitropism",
      "/skeleton/bias/lean",
      "/skeleton/twigs/hang",
      "/skeleton/twigs/twig/length",
      "/skeleton/twigs/twig/bearingDiameter",
      "/radii/forkExponent",
      "/radii/lengthTaper",
      "/radii/girthHold",
    ]) {
      expect(PARAMETERS.find(p => p.path === retired), retired).toBeUndefined();
    }
  });
});
