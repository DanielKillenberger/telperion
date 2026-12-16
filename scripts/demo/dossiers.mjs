#!/usr/bin/env node
// Checks the rehearsal dossiers (docs/demo/rehearsal-dossiers): each is botany
// an author works from, so it names no generator row, preset or tool, and it
// carries what a faithful tree and a cited wood row need: a wood density, the
// mature size, and public references.
//
//   node scripts/demo/dossiers.mjs              the folder's problems, or none
//   node scripts/demo/dossiers.mjs --check-urls also fetch every reference
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { PARAMETERS } from "../../src/browser/parameters.generated.ts";

export const FOLDER = resolve(dirname(fileURLToPath(import.meta.url)), "../../docs/demo/rehearsal-dossiers");
/** The species the rehearsal authors (spec R1). */
const SPECIES = 15;
const SECTIONS = ["Identity", "Architecture and development", "Trunk, base and bark", "Crown and branching",
  "Leaves and seasonal display", "Wood", "Size at showcase age", "References"];
const groups = [...new Set(PARAMETERS.map(row => "/" + row.path.split("/")[1] + "/"))];
/** Row names no botanist writes: the camel-cased last part of a row's path. */
const leaves = [...new Set(PARAMETERS.map(row => row.path.split("/").at(-1)).filter(name => /[a-z][A-Z]/.test(name)))];
/** The product's own words, and any snake_case name: every tool is one. */
const TOOLING = /\b(telperion|preset|wire index|[a-z]+(?:_[a-z]+)+)\b/i;

/** What stops one dossier being botany an author can cite, as sentences.
 *  @param {string} text the Markdown @returns {string[]} */
export function problems(text) {
  const found = [];
  if (!/^# .+\(\*.+\*[^)\n]*\)/.test(text)) found.push("the title is not `# Common name (*Scientific name*)`");
  for (const group of groups) if (text.includes(group)) found.push("names a generator row path under " + group);
  for (const leaf of leaves) if (new RegExp(`\\b${leaf}\\b`).test(text)) found.push("names the generator row " + leaf);
  const tool = TOOLING.exec(text.replace(/https?:\/\/\S+/g, ""));
  if (tool) found.push(`mentions "${tool[0]}": a dossier is botany, not instructions for the tool`);
  const section = name => new RegExp(`^## ${name}\\n([\\s\\S]*?)(?=^## |$(?![\\s\\S]))`, "m").exec(text)?.[1] ?? null;
  for (const name of SECTIONS) if (section(name) === null) found.push(`has no "## ${name}" section`);
  const wood = section("Wood") ?? "", size = section("Size at showcase age") ?? "", refs = section("References") ?? "";
  if (!/\d[\d,.]*\s?kg\/m³/.test(wood)) found.push("gives no wood density in kg/m³");
  if (!/https:\/\//.test(wood) && !/\[\d+\]/.test(wood)) found.push("cites no source for its wood figures");
  for (const [label, pattern] of [["a showcase age in years", /\d+\s+years/], ["a height in metres", /[Hh]eight[^\n]*\d\s?m\b/],
    ["a crown width in metres", /[Cc]rown (?:width|spread)[^\n]*\d\s?m\b/], ["a trunk diameter", /(?:DBH|diameter)[^\n]*\d\s?(?:c?m)\b/]])
    if (!pattern.test(size)) found.push("its size section lacks " + label);
  const urls = refs.match(/https?:\/\/[^\s)>\]]+/g) ?? [];
  if (urls.length < 3) found.push("lists fewer than 3 reference URLs");
  if (urls.length > 12) found.push("lists more than 12 reference URLs, the Library's limit on sources");
  for (const url of urls) if (!url.startsWith("https://") || !URL.canParse(url)) found.push("reference is not a public https URL: " + url);
  if (new Set(urls).size !== urls.length) found.push("lists a reference URL twice");
  return found;
}

/** The reference URLs of a dossier. @param {string} text */
export const references = text => /^## References\n([\s\S]*)/m.exec(text)?.[1].match(/https:\/\/[^\s)>\]]+/g) ?? [];

/** Every problem in the folder, each prefixed with its file.
 *  @param {string} folder */
export function check(folder = FOLDER) {
  const found = [];
  const index = JSON.parse(readFileSync(join(folder, "index.json"), "utf8"));
  const files = readdirSync(folder).filter(name => name.endsWith(".md")).sort();
  const listed = index.species.map(entry => entry.slug + ".md").sort();
  if (JSON.stringify(files) !== JSON.stringify(listed)) found.push("index.json and the folder disagree on the dossiers");
  if (listed.length !== SPECIES) found.push(`index.json lists ${listed.length} species, not the rehearsal's ${SPECIES}`);
  for (const entry of index.species) {
    for (const key of ["slug", "common_name", "scientific_name", "family", "showcase_age_years"])
      if (entry[key] === undefined) found.push(`index.json: ${entry.slug ?? "an entry"} lacks ${key}`);
    if (!files.includes(entry.slug + ".md")) continue;
    const text = readFileSync(join(folder, entry.slug + ".md"), "utf8");
    if (!text.includes(`*${entry.scientific_name}*`)) found.push(`${entry.slug}: the title does not carry ${entry.scientific_name}`);
    if (!new RegExp(`\\b${entry.showcase_age_years} years`).test(text)) found.push(`${entry.slug}: does not state the index's ${entry.showcase_age_years} years`);
    found.push(...problems(text).map(problem => `${entry.slug}: ${problem}`));
  }
  return { species: index.species, found };
}

/** Fetches every reference once; a host that turns scripts away with 401 or
 *  403 is reported as unchecked, any other failure as broken. */
async function checkUrls(folder, species) {
  const urls = new Map();
  for (const { slug } of species)
    for (const url of references(readFileSync(join(folder, slug + ".md"), "utf8"))) urls.set(url, [...(urls.get(url) ?? []), slug]);
  const broken = [], walled = [];
  await Promise.all([...urls].map(async ([url, slugs]) => {
    const status = await fetch(url, { redirect: "follow", signal: AbortSignal.timeout(30_000),
      headers: { "User-Agent": "Mozilla/5.0 (X11; Linux x86_64) reference-check" } }).then(r => r.status, error => error.name);
    if (status === 401 || status === 403) walled.push(`${url} (${status})`);
    else if (status !== 200) broken.push(`${url} answered ${status} (${slugs.join(", ")})`);
  }));
  return { total: urls.size, broken, walled };
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const { species, found } = check();
  for (const problem of found) console.error(problem);
  console.log(`${species.length} dossiers, ${found.length} problems`);
  if (process.argv.includes("--check-urls")) {
    const { total, broken, walled } = await checkUrls(FOLDER, species);
    for (const url of broken) console.error("broken: " + url);
    console.log(`${total} reference URLs: ${total - broken.length - walled.length} answered 200, ${walled.length} turn scripts away, ${broken.length} broken`);
    for (const url of walled) console.log("  open in a browser: " + url);
    if (broken.length) process.exitCode = 1;
  }
  if (found.length) process.exitCode = 1;
}
