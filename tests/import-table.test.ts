import { readFileSync } from "node:fs";
import { expect, it } from "vitest";

/* The table of imports stands in the README and on the site's /use page. */
const plain = (text: string) => text.replace(/<[^>]+>|`/g, "").trim();

it("the site's table of imports is the README's, row for row", () => {
  const section = readFileSync("README.md", "utf8").split("## Where to import from\n")[1].split("\n## ")[0];
  const readme = section.split("\n").filter(line => line.startsWith("| ")).slice(1).map(line => {
    const [task, from, example] = line.slice(1, -1).split("|");
    const [, text, link] = example.match(/\[([^\]]+)\]\(([^)]+)\)/)!;
    return [plain(task), plain(from), text, link];
  });
  const body = readFileSync("apps/use/use.html", "utf8").match(/<tbody>([\s\S]*)<\/tbody>/)![1];
  const page = [...body.matchAll(/<th scope="row">(.*?)<\/th><td>(.*?)<\/td><td><a href="([^"]+)">(.*?)<\/a><\/td>/g)]
    .map(([, task, from, link, text]) => [plain(task), plain(from), text, link]);
  expect(readme.length).toBeGreaterThan(5);
  expect(page).toEqual(readme);
});
