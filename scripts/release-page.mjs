import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

/* The text of a version's GitHub release page, printed for the version in
 * package.json. It is the opening of that version's section in CHANGELOG.md,
 * so there is no second text to keep. The package job of tests.yml prints it
 * on every pull request, which refuses a version with nothing to say before
 * npm has it; release.yml makes the page from it (docs/prerelease.md).
 *
 *   node scripts/release-page.mjs */

/** The install line, the opening of the version's section, and the link to all of it. */
export function page(version, changelog, readme) {
  const three = /^npm install telperion (three@\S+)$/m.exec(readme)?.[1];
  if (!three) throw Error('README.md names no version of three.js in a line "npm install telperion three@<version>"');
  const [, section] = `\n${changelog}`.split(`\n## ${version}\n`);
  if (section === undefined) throw Error(`CHANGELOG.md has no section "## ${version}"`);
  const opening = section.split(/^##+\s/m)[0].trim().replace(/^\d{1,2} \w+ \d{4}\b.*/, '').trim();
  if (!opening) throw Error(`the section "## ${version}" of CHANGELOG.md says nothing between its date and its first heading`);
  // Outside code every closing bracket belongs to a link that is written out.
  if (/\](?!\([^\s<])/.test(opening.replace(/`[^`]*`/g, ''))) throw Error(`the opening of "## ${version}" in CHANGELOG.md has a link in another form than [text](target)`);
  const all = `https://github.com/DanielKillenberger/telperion/blob/v${version}/CHANGELOG.md`;
  // The changelog's own links start from its folder, a release page's do not.
  const linked = opening.replace(/\]\(([^)\s]+)/g, (_, target) => `](${/^\w+:/.test(target) ? target : new URL(target, all).href}`);
  return `\`npm install telperion@${version} ${three}\`\n\n${linked}\n\n[All changes](${all}#${version.replaceAll('.', '')})\n`;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');
  try {
    process.stdout.write(page(JSON.parse(read('package.json')).version, read('CHANGELOG.md'), read('README.md')));
  } catch (error) {
    console.error(`::error::${error.message}`);
    process.exit(1);
  }
}
