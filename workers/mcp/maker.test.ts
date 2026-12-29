import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { TOOLS } from "./src/tools";

type Schema = { properties: Record<string, Schema & { enum?: string[]; items?: Schema; required?: string[] }>; required?: string[] };
const maker = (file: string) => readFileSync(new URL(`../../crates/telperion-maker/src/${file}.rs`, import.meta.url), "utf8");
/** The names a table of the maker's code lists. */
const listed = (file: string, table: string) => {
  const text = maker(file), from = text.indexOf(`pub const ${table}`), open = text.indexOf("[", text.indexOf("= [", from));
  return [...text.slice(open, text.indexOf("];", from)).matchAll(/^\s*\(\s*"(\w+)"/gm)].map(([, name]) => name);
};
const tool = (name: string) => TOOLS.find(t => t.name === name)!.inputSchema as unknown as Schema;

describe("the tree maker's tools", () => {
  it("ask for what the maker reads, under its names", () => {
    const start = tool("start_tree"), seen = listed("aims", "SEEN");
    expect(seen).toHaveLength(17);
    expect(Object.keys(start.properties.seen.properties)).toEqual(seen);
    expect(tool("finish_tree").properties.stands.required).toEqual(listed("belief", "PARTS"));
    const words = maker("tools");
    for (const name of ["flowers", "fruit", "bark", "keep_bark", "leaves", "leaf_breadth", "leaflets", "from", "wood"]) {
      expect(words).toContain(`"${name}"`);
      for (const field of Object.keys(start.properties[name].properties ?? {})) expect(words).toContain(`"${field}"`);
    }
    for (const field of Object.keys(tool("improve_tree").properties).filter(name => name !== "session_code")) expect(words).toContain(`"${field}"`);
  });

  it("come first, so that an AI meets the short way first", () => {
    expect(TOOLS.slice(0, 6).map(t => t.name)).toEqual(["begin_tree", "start_tree", "look_at_tree", "tree_causes", "improve_tree", "finish_tree"]);
  });
});
