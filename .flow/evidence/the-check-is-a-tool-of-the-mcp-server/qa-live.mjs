// The tree check through a live Studio tab, on hardware WebGPU, against stand-ins (docs/remote-mcp-deploy.md, "Local rehearsal").
//   OUT=<folder> GAP=<gap.json of a run of scripts/tree-check/gap.py> node .flow/evidence/the-check-is-a-tool-of-the-mcp-server/qa-live.mjs
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { chromium } from "playwright";

const STUDIO = "http://127.0.0.1:5189/", RELAY = "http://127.0.0.1:8787", STANDINS = "http://127.0.0.1:8790";
const OUT = process.env.OUT ?? "/tmp/tree-check-live";
await mkdir(OUT, { recursive: true });
const args = ["--no-sandbox", "--enable-unsafe-webgpu", "--enable-features=Vulkan", "--use-angle=vulkan", "--disable-vulkan-surface", "--ignore-gpu-blocklist",
  "--disable-background-timer-throttling", "--disable-renderer-backgrounding"];
const browser = await chromium.launch({ headless: true, args });
const started = Date.now();
const say = (what, value) => console.log(`${((Date.now() - started) / 1000).toFixed(0)}s ${what}: ${typeof value === "string" ? value : JSON.stringify(value)}`);
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  page.on("response", r => { if (r.status() >= 400) errors.push(`${r.status()} ${r.url()}`); });
  page.on("console", m => { if (m.type() === "error") errors.push(m.text()); });
  await page.goto(STUDIO, { waitUntil: "domcontentloaded" });
  if (!await page.evaluate(async () => !!await navigator.gpu?.requestAdapter())) { say("inconclusive", "no WebGPU adapter"); process.exit(2); }
  await page.locator(".gd-note").filter({ hasText: /foliage/ }).first().waitFor({ timeout: 60_000 });
  await page.getByRole("button", { name: "AI Fit", exact: true }).click();
  await page.getByRole("button", { name: "Start live session" }).click();
  await page.getByText("Waiting for AI…").waitFor({ timeout: 15_000 });
  const session_code = (await page.locator(".fit-code strong").innerText()).trim();

  let id = 0;
  const use = async (name, args = {}) => {
    const response = await fetch(RELAY + "/mcp", { method: "POST", body: JSON.stringify({ jsonrpc: "2.0", id: ++id, method: "tools/call", params: { name, arguments: { session_code, ...args } } }) });
    const { result } = await response.json();
    return result.isError ? { error: result.content[0].text } : JSON.parse(result.content[0].text);
  };
  const until = async (name, args) => {
    for (let calls = 1; ; calls++) {
      const got = await use(name, args);
      if (got.status !== "running") { say(name, `answered after ${calls} calls`); return got; }
    }
  };
  const brief = ({ body, ...rest }) => ({ ...rest, ...(body && { body: body.length + " characters" }) });

  // A parameter that should act and does not: a defect, not filed.
  await use("select_preset", { id: "silver-birch" });
  await use("set_tree_basics", { age: 20 });
  const birch = await until("try_parameters", { paths: ["/canopy/upward", "/canopy/cauline"] });
  say("birch", birch);
  const gap = JSON.parse(await readFile(process.env.GAP, "utf8"));
  const asked = ({ title, fault, missing, cause, organ, seeds, acceptance, proposal }) => ({ title, fault: fault.replace(/^\w:\w+:/, ""), missing, cause, organ, seeds, acceptance, proposal });
  say("birch, reported as a gap", brief(await use("file_engine_gap", { ...asked(gap), confirm: true, rows: [
    { path: "/canopy/upward", why: "leaves stand up", awake: "the birch bears no fronds" }, { path: "/canopy/cauline", why: "leaves stand up", awake: "the birch bears leaves along its shoots" }] })));

  // A real gap: a flower stalk that forks.
  await use("select_preset", { id: "yoshino-cherry" });
  await use("set_tree_basics", { age: 12 });
  await use("set_tree_metadata", { common_name: "Yoshino cherry", scientific_name: "Prunus × yedoensis" });
  const rows = gap.rows.map(({ row: path, why, flat, seen, awake }) => ({ path, why, flat, seen, awake }));
  const tried = await until("try_parameters", { paths: rows.map(r => r.path) });
  say("cherry", tried.rows?.map(r => `${r.path} ${r.moved}: ${r.tries.map(t => t.value + (t.refused ? " refused" : t.same_as_start ? " same" : "")).join(", ")}`) ?? tried);
  const first = await use("file_engine_gap", { ...asked(gap), rows });
  say("cherry, shown", brief(first));
  if (first.status === "ready") await writeFile(`${OUT}/issue.md`, `# ${first.title}\n\n${first.body}\n`);
  say("cherry, filed", brief(await use("file_engine_gap", { ...asked(gap), rows, confirm: true })));
  say("cherry, filed again", brief(await use("file_engine_gap", { ...asked(gap), rows, confirm: true })));
  await use("set_tree_basics", { age: 14 });
  await until("try_parameters", { paths: rows.map(r => r.path) });
  say("an older cherry, same gap", brief(await use("file_engine_gap", { ...asked(gap), rows, confirm: true })));

  // The judge's pictures, and Studio as it was afterwards.
  await use("set_view", { camera: "side" });
  const before = await use("get_studio_state");
  const judged = await until("check_tree", { kind: "real", sizes: { height_m: { low: 5, high: 12, source: "stand-in source" } } });
  say("check_tree", judged);
  say("check_tree, imaginary", await until("check_tree", { kind: "imaginary", description: "a cherry that flowers in a cloud above one leaning stem" }));
  const after = await use("get_studio_state");
  const same = ["step", "seed", "view", "camera"].every(k => JSON.stringify(before[k]) === JSON.stringify(after[k]));
  say("Studio as before the check", same || { before: before.camera, after: after.camera, step: [before.step, after.step] });
  const { issues, comments, asked: questions } = await (await fetch(STANDINS + "/seen")).json();
  say("stand-in GitHub", { issues: issues.map(i => i.title), comments });
  for (const [n, block] of questions.at(-2).messages[0].content.filter(b => b.type === "image").entries()) {
    await writeFile(`${OUT}/${["whole", "close"][n]}.jpg`, Buffer.from(block.source.data, "base64"));
  }
  await writeFile(`${OUT}/sheet.txt`, questions.at(-2).messages[0].content.at(-1).text);
  await writeFile(`${OUT}/sheet-imaginary.txt`, questions.at(-1).messages[0].content.at(-1).text);
  await page.screenshot({ path: `${OUT}/studio.png` });
  say("page errors", errors);
} finally { await browser.close(); }
