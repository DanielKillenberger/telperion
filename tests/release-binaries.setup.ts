import { execFileSync } from "node:child_process";

export default function setup(): void {
  execFileSync("cargo", ["build", "--release", "-p", "telperion-core", "--example", "node_buffer"], {
    stdio: "inherit",
  });
}
