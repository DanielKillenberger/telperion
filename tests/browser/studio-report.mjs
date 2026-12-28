// A newcomer says which tree cannot be grown, on a computer and on a phone
// (spec anyone-can-say-which-tree-cannot-be-grown-yet). BROWSER_URL points at
// npm run dev. GitHub never hears of it: a stand-in answers in its place, with the
// boxes of .github/ISSUE_TEMPLATE/1-tree.yml filled in from the link.
// Without REPORT_GPU the renderer is held, so no adapter is needed; with it the tree
// is drawn. SHOTS names a directory for pictures.
import assert from "node:assert/strict";
import { mkdirSync, readFileSync } from "node:fs";
import { chromium } from "playwright";

const url = process.env.BROWSER_URL ?? "http://localhost:5173";
const { SHOTS: shots, REPORT_GPU: gpu } = process.env;
if (shots) mkdirSync(shots, { recursive: true });
const words = { tree: "The old olive tree in our village", wrong: "The trunk. It is hollow, and you can stand inside it." };
const REASON = "No setting for it";

const escape = text => text.replace(/[&<>]/g, c => `&#${c.charCodeAt(0)};`);
const boxes = readFileSync(".github/ISSUE_TEMPLATE/1-tree.yml", "utf8").split(/^ {2}- type: /m).slice(2).map(part => ({
  id: part.match(/id: (\w+)/)[1], label: part.match(/label: (.+)/)[1], long: part.startsWith("textarea"),
  options: [...(part.match(/options:\n((?: {8}- .+\n)+)/)?.[1] ?? "").matchAll(/- (.+)/g)].map(found => found[1]),
  says: part.match(/description: (?:\|\n\s+)?(.+)/)[1], required: part.includes("required: true"),
}));
/** What GitHub's form holds when this link opens it. */
const form = link => {
  const given = new URL(link).searchParams;
  return `<meta name="viewport" content="width=device-width"><title>Stand-in for GitHub</title><style>body{font:15px/1.45 system-ui;max-width:760px;margin:auto;padding:16px;color:#1f2328}
    small{color:#59636e;display:block;margin:2px 0 6px}label,h1{font-weight:600}h1{font-size:20px}em{background:#fff1c2;padding:2px 8px;border-radius:6px}
    input,textarea,select{display:block;box-sizing:border-box;width:100%;font:inherit;padding:7px;margin:0 0 16px;border:1px solid #d1d9e0;border-radius:6px;field-sizing:content}</style>
    <p><em>A stand-in for GitHub's page, filled in from the real link</em></p><h1>A tree that cannot be grown</h1><label>Title</label><input id="title" value="${escape(given.get("title")).replace(/"/g, "&quot;")}">
    ${boxes.map(({ id, label, says, long, required, options }) => `<label>${label}${required ? " *" : ""}</label><small>${escape(says)}</small>
      ${options.length ? `<select id="${id}"><option value="">None</option>${options.map(o => `<option>${o}</option>`).join("")}</select>` : `<textarea id="${id}" rows="${long ? 3 : 1}">${escape(given.get(id) ?? "")}</textarea>`}`).join("")}`;
};

const browser = await chromium.launch({ headless: true, args: gpu ? ["--enable-unsafe-webgpu", "--enable-features=Vulkan",
  "--use-angle=vulkan", "--disable-vulkan-surface", "--ignore-gpu-blocklist"] : [] });

async function walk(kind, screen) {
  const context = await browser.newContext(screen), page = await context.newPage(), errors = [], phone = kind === "phone";
  await context.grantPermissions(["clipboard-read", "clipboard-write"], { origin: new URL(url).origin });
  await context.route("https://github.com/**", route => route.fulfill({ contentType: "text/html; charset=utf-8", body: form(route.request().url()) }));
  await context.route("**/api/**", route => route.fulfill({ status: 404, body: "" }));
  if (!gpu) await context.route("**/telperion-render*.wasm*", () => new Promise(() => {}));
  page.on("pageerror", error => errors.push(error.message));
  const dialog = page.getByRole("dialog"), button = name => page.getByRole("button", { name, exact: true });
  const stuck = page.locator(".stuck").filter({ visible: true }), go = dialog.getByRole("link", { name: "Continue on GitHub" });
  const what = dialog.locator("#add-wrong");
  let n = 0;
  const shot = async (name, of = page) => {
    await of.waitForTimeout(400);
    if (shots) await of.screenshot({ path: `${shots}/${kind}-${++n}-${name}.png`, fullPage: of !== page });
  };
  /** The dialog holds its controls, each large enough for a finger. */
  const sound = async () => assert.deepEqual(await page.evaluate(() => {
    const at = document.querySelector("dialog[open]"), box = at.getBoundingClientRect();
    return [...at.querySelectorAll("button,input:not([type=radio]),textarea,a.go,.reasons label")].filter(el => {
      const r = el.getBoundingClientRect();
      return !el.closest(".tags") && (r.left < box.left || r.right > box.right + 1 || r.height < 34 || innerWidth < 500 && r.height < 43.5);
    }).map(el => el.textContent || el.id).concat(at.scrollWidth > at.clientWidth + 1 ? ["scrolls sideways"] : []);
  }), []);
  const stands = () => gpu && page.waitForFunction(() => document.querySelector(".gd-canvas[data-built=true]"), null, { timeout: 120_000 });
  const follow = async () => {
    const [github] = await Promise.all([context.waitForEvent("page"), go.click()]);
    await github.waitForLoadState();
    return github;
  };
  const box = (github, id) => github.locator("#" + id).inputValue();

  await page.goto(url + "/tree/european-beech");
  await stands();
  await button("Shape this tree").click();
  await page.locator(".task").selectOption("Sculpt");
  await page.locator("aside input[type=range]").nth(1).fill("0.9");
  await stands();
  await shot("entry");
  for (const tab of ["Trees", "All Traits", "AI Fit", "Scene", "Sculpt"]) {
    await page.locator(".task").selectOption(tab);
    const { y, height } = await stuck.boundingBox();
    assert(height >= 44 && y + height <= screen.viewport.height, `${tab}: the way out is in view`);
  }

  // A mix has the same report in Tree actions once the shape panel closes.
  await page.locator(".task").selectOption("Blend");
  await dialog.getByRole("button", { name: "Silver birch", exact: true }).click();
  await button("Tree actions").click();
  const report = await stuck.boundingBox();
  assert(report.height >= 44 && report.y + report.height <= screen.viewport.height, "Mix report is in view");
  await button("Close Tree actions").click();
  await button("Leave mix").click();
  await page.locator(".task").waitFor();

  // Asked for what is missing, one box at a time, and nothing opens until both are answered.
  await stuck.click();
  await dialog.getByLabel("Which tree is it?").waitFor();
  await shot("form");
  await sound();
  await go.click();
  await dialog.getByText("Say which tree you want.").waitFor();
  await dialog.getByLabel("Which tree is it?").fill(words.tree);
  await go.click();
  await dialog.getByText("Choose what stops it.").waitFor();
  await shot("no-reason");
  await dialog.getByRole("radio", { name: REASON }).check();
  await go.click();
  await dialog.getByText("Say what exactly stops it.").waitFor();
  assert.equal(context.pages().length, 1);
  await what.fill(words.wrong);
  await shot("filled");
  await sound();
  const github = await follow();
  assert.equal(await box(github, "tree"), words.tree);
  assert.equal(await box(github, "wrong"), words.wrong);
  // GitHub fills no choice from a link: Studio says which one to make again.
  assert.equal(await box(github, "reason"), "");
  await dialog.getByText(`On GitHub, choose ${REASON} once more.`).waitFor();
  assert.match(await box(github, "address"), /^https:\/\/telperion\.killenberger\.com\/tree\/european-beech\?\/traits\//);
  assert.match(await box(github, "details"), /^What stops it\? No setting for it\nStarted from: European beech\nAge: 40 years\nSeed: 1\nVersion: \d+\.\d+\.\d+, commit \w+\nChanged parameters: 1\n\//);
  await shot("github", github);
  await github.close();
  await dialog.getByText("It is not sent until you do.").waitFor();
  await shot("after");

  // Somebody who only misses the tree, or whose tree breaks, has a way of their own.
  const other = async name => new URL(await dialog.getByRole("link", { name }).getAttribute("href")).searchParams;
  const wish = await other("Tell us which one"), broke = await other("Tell us what broke");
  assert.deepEqual([wish.get("template"), wish.get("want")], ["3-idea.yml", `I would like to have this tree: ${words.tree}`]);
  assert.equal(broke.get("template"), "2-broken.yml");
  assert.match(broke.get("address"), /\/tree\/european-beech\?/);

  // Closed and opened again, the words are still there.
  await button("Close").click();
  await dialog.waitFor({ state: "hidden" });
  await stuck.click();
  assert.equal(await what.inputValue(), words.wrong);

  // Too long for a link: copied first, then pasted there.
  const long = "樹".repeat(1500);
  await what.fill(long);
  await shot("too-long");
  await sound();
  await button("Copy the report").click();
  await dialog.getByText("Copied.").waitFor();
  await shot("copied");
  const copied = await page.evaluate(() => navigator.clipboard.readText());
  assert(copied.startsWith(long) && copied.includes("Address: https://"));
  // Something else was copied meanwhile, such as a code to sign in.
  await page.evaluate(() => navigator.clipboard.writeText("123456"));
  await button("Copy again").click();
  await page.waitForFunction(async text => await navigator.clipboard.readText() === text, copied);
  await (await follow()).close();
  await button("Close").click();

  // Without a clipboard the text is there to be copied by hand.
  await page.evaluate(() => Object.defineProperty(navigator, "clipboard", { value: undefined, configurable: true }));
  await stuck.click();
  await button("Copy the report").click();
  assert.equal(await dialog.getByLabel("Text to copy").inputValue(), copied);
  await sound();
  await page.evaluate(() => delete navigator.clipboard);
  await button("Close").click();

  // The library's last tile leads there too.
  await page.locator(".task").selectOption("Trees");
  await button("Browse Library").click();
  const tile = dialog.locator(".shelf .next");
  await tile.scrollIntoViewIfNeeded();
  await shot("library");
  await sound();
  await tile.getByRole("button", { name: "Tell us what stops it" }).click();
  await dialog.getByLabel("Which tree is it?").waitFor();
  assert.equal(await dialog.count(), 1);
  await button("Close").click();
  if (phone) {
    await button("Close Shape").click();
    await button("Tree actions").click();
    await shot("menu");
    await stuck.click();
    await dialog.getByLabel("Which tree is it?").waitFor();
  }
  assert.deepEqual(errors, []);
  await context.close();
  console.log(`PASS ${kind}: found, asked, filled in, too long, from the library.`);
}

try {
  await walk("computer", { viewport: { width: 1280, height: 900 } });
  await walk("phone", { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true });
} finally { await browser.close(); }
