import { execFileSync } from "node:child_process";
import { expect, it } from "vitest";

it("keeps paths and extensionless module imports unambiguous on case-insensitive disks", () => {
  const names = new Map<string, string>();
  for (const path of execFileSync("git", ["ls-files", "-z"], { encoding: "utf8", maxBuffer: 8 << 20 }).split("\0")) {
    const module = path.replace(/\.[jt]sx?$/, "");
    const key = module.normalize().toLowerCase();
    expect(names.get(key), path).toBeUndefined();
    names.set(key, path);
  }
});
