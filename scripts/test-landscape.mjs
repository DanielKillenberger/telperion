/* Live headless browser verification for Living Forest (/world.html, replacing
 * the legacy /landscape.html and /grove.html pages which now redirect here). */
import { verifyWorld } from "./world-browser.mjs";

const res = await verifyWorld(".flow/evidence/living-forest-cinema", { captureStills: false });
console.log(JSON.stringify(res, null, 2));
if (res.consoleErrors || res.pageErrors || res.webgpuErrors) {
  process.exitCode = 1;
}
