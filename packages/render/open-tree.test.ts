import { readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { TreeEngine } from "telperion";
import stored from "../../tests/fixtures/library-50684d316464c391.json";
import { loadModule, openTree } from "./module";

it("opens a saved tree on a page as the package does", async () => {
  await loadModule();
  const engine = await TreeEngine.create(readFileSync("src/browser/telperion.wasm"));
  for (const saved of Object.values(stored)) expect(openTree(saved)).toEqual(engine.open(saved));
  const refusal = (open: () => unknown) => { try { open(); } catch (error) { return (error as Error).message; } };
  for (const broken of [{ age: 3 }, { ...stored.rosemary, sparkle: 1 }])
    expect(`Tree core: ${refusal(() => openTree(broken))}`).toBe(refusal(() => engine.open(broken)));
  expect(() => openTree({ notes: "x".repeat(2 ** 20) })).toThrow("exceeds 1 MiB");
  expect(() => openTree(undefined)).toThrow("an object of its parameters");
  engine.dispose();
});
