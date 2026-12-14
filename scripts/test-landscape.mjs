/* Live headless browser verification for Living Forest (/world.html, replacing
 * the legacy /landscape.html and /grove.html pages which now redirect here).
 * Rebuilds dist-site first so edits are always exercised, and exits with code 2
 * (INCONCLUSIVE) when the host offers only a fallback/software WebGPU adapter. */
import { execFileSync } from "node:child_process";
import { verifyWorld } from "./world-browser.mjs";

execFileSync("npm", ["run", "site:build"], { stdio: "inherit" });
const res = await verifyWorld(".flow/evidence/living-forest-cinema", { captureStills: false });
console.log(JSON.stringify(res, null, 2));
if (res.consoleErrors || res.pageErrors || res.webgpuErrors) {
  process.exitCode = 1;
} else if (res.browserAdapter?.isFallbackAdapter) {
  console.log(`INCONCLUSIVE: headless Chromium WebGPU unavailable (${res.browserMode})`);
  process.exitCode = 2;
}
