import { execFileSync } from 'node:child_process';
import { chmodSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { delimiter, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { afterEach, describe, expect, it } from 'vitest';
import { page } from './release-page.mjs';

const root = fileURLToPath(new URL('../', import.meta.url)), read = path => readFileSync(join(root, path), 'utf8');
const changelog = read('CHANGELOG.md'), readme = read('README.md'), { version } = JSON.parse(read('package.json'));
const blob = 'https://github.com/DanielKillenberger/telperion/blob';

describe('the text of a release page', () => {
  const three = /telperion (three@\S+)\n/.exec(readme)[1];

  it('is the opening of 0.6.2, up to its first heading', () => {
    const lines = page('0.6.2', changelog, readme).split('\n');
    expect(lines).toHaveLength(6);
    expect(lines[0]).toBe(`\`npm install telperion@0.6.2 ${three}\``);
    expect(lines[2]).toMatch(/^\*\*A tree far away costs a few hundred triangles, .* The same seed grows a slightly different tree\.$/);
    expect(lines[4]).toBe(`[All changes](${blob}/v0.6.2/CHANGELOG.md#062)`);
  });

  it('is the opening of 0.6.1 with its list, and nothing of the Unreal plugin', () => {
    const text = page('0.6.1', changelog, readme);
    expect(text).toContain('\n\n**Spruce trunks no longer zigzag.** You change no code');
    expect(text.match(/^- \*\*/gm)).toHaveLength(4);
    expect(text).not.toMatch(/26 Dec 2026|Unreal|^#/m);
    expect(text).toMatch(/#061\)\n$/);
  });

  const of = (section, at = '1.2.3') => page(at, `# Changelog\n\n## 1.2.3\n\n${section}\n## 1.2.2\n\nOld.\n`, readme);

  it('is the whole section where that has no heading', () => {
    expect(of('1 Jan 2027 · Against 1.2.2.\n\nOne.\n\nTwo.\n')).toContain('\n\nOne.\n\nTwo.\n\n[All changes]');
  });

  it('makes a relative link absolute at the tag and leaves the others', () => {
    const text = of('1 Jan 2027\n\n[a](docs/sight.md#trees) [b](#old) [c](https://example.com/x)\n');
    expect(text).toContain(`[a](${blob}/v1.2.3/docs/sight.md#trees) [b](${blob}/v1.2.3/CHANGELOG.md#old) [c](https://example.com/x)`);
  });

  it('is refused for a link it cannot make absolute', () => {
    expect(() => of('[a](<docs/sight.md>)\n')).toThrow('another form');
    for (const link of ['[a][b]', '[b][]', '[b]']) expect(() => of(`${link}\n\n### Fixed\n\n[b]: docs/sight.md\n`), link).toThrow('another form');
    expect(of('`steps[0]`\n')).toContain('`steps[0]`');
  });

  it('is refused for a version with no section or an empty opening', () => {
    expect(() => of('One.\n', '1.2.4')).toThrow('has no section "## 1.2.4"');
    expect(() => of('One.\n', '1.2')).toThrow('has no section "## 1.2"');
    expect(() => of('')).toThrow('says nothing');
    for (const gap of [' ', '\t']) expect(() => of(`1 Jan 2027 · Against 1.2.2.\n\n###${gap}Fixed\n\n- One.\n`)).toThrow('says nothing');
  });

  it('is asked for in the package check, before anything is built', () => {
    const job = read('.github/workflows/tests.yml').split(/^ {2}package:$/m)[1];
    expect(job.indexOf('run: node scripts/release-page.mjs')).toBeGreaterThan(0);
    expect(job.indexOf('run: node scripts/release-page.mjs')).toBeLessThan(job.indexOf('uses: ./.github/actions/package'));
  });
});

/* The publish job's own steps, run in order with an npm, a gh and a git that
 * only answer from files in a folder of the test's own and note what they were
 * asked. Nothing leaves that folder: no registry, no GitHub, no tag. */
describe('the publish job', () => {
  const folders = [];
  afterEach(() => folders.splice(0).forEach(folder => rmSync(folder, { recursive: true })));
  const job = read('.github/workflows/release.yml').split(/^ {2}publish:$/m)[1].split(/^ {2}prerelease:$/m)[0];
  const steps = job.split(/^ {6}- /m).slice(1).map(text => ({
    name: /^ *name: (.*)$/m.exec(text)?.[1],
    when: /^(?: *)if: (.*)$/m.exec(text)?.[1],
    run: / {8}run: \|\n((?: {10}.*\n|\n)*)/.exec(text)?.[1].replace(/^ {10}/gm, '') ?? /^ *run: (.*)$/m.exec(text)?.[1],
  }));
  const step = name => steps.find(s => s.name === name);
  const DECIDE = 'Decide whether the tested commit publishes', PUBLISH = 'Publish the tested tarball to npm with provenance', PAGE = "Create the version's GitHub release page";

  /** Runs the job on commit `abc`, and gives what npm and gh were told to write. */
  function release({ onNpm, tagged = '', pages = [], at = version, latest = '0.0.1' }) {
    const folder = mkdtempSync(join(resolve(tmpdir()), 'release-page-'));
    folders.push(folder);
    const log = join(folder, 'log'), output = join(folder, 'output');
    writeFileSync(output, '');
    writeFileSync(log, '');
    const fake = (name, body) => { writeFileSync(join(folder, name), `#!/bin/bash\n${body}\n`); chmodSync(join(folder, name), 0o755); };
    fake('npm', `case "$*" in
      "view telperion versions --json") echo '${JSON.stringify(onNpm ? ['0.0.1', at] : ['0.0.1'])}' ;;
      "view telperion dist-tags.latest") echo '${latest}' ;;
      "publish "*) echo "npm $*" >> '${log}' ;;
      *) echo "npm was asked $*" >&2; exit 9 ;; esac`);
    fake('gh', `case "$*" in
      "release list "*) printf '%s\\n' ${pages.join(' ')} ;;
      "release create "*) echo "gh $*" >> '${log}'; cp "\${@: -1}" '${join(folder, 'told')}' ;;
      *) echo "gh was asked $*" >&2; exit 9 ;; esac`);
    fake('git', `case "$*" in
      "ls-remote --tags origin") ${tagged ? `printf '%s\\t%s\\n' ${tagged} refs/tags/v${at}` : ':'} ;;
      *) echo "git was asked $*" >&2; exit 9 ;; esac`);
    // The first step reads the version from package.json where it stands.
    writeFileSync(join(folder, 'package.json'), JSON.stringify({ version: at }));
    const said = {};
    const run = (name, cwd, env) => {
      const { when, run: script } = step(name);
      const asked = when && /^steps\.version\.outputs\.(\w+) == 'true'$/.exec(when)[1];
      if (asked && said[asked] !== 'true') return;
      // The three are the test's own, or nothing runs.
      const own = `for tool in npm gh git; do [ "$(command -v $tool)" = "$RUNNER_TEMP/$tool" ] || exit 99; done\n`;
      execFileSync('bash', ['-e', '-c', own + script], {
        cwd, stdio: 'pipe',
        env: { PATH: folder + delimiter + process.env.PATH, HEAD_SHA: 'abc', RUNNER_TEMP: folder, GITHUB_OUTPUT: output, ...env },
      });
      for (const line of readFileSync(output, 'utf8').split('\n')) if (line) said[line.split('=')[0]] = line.split('=')[1];
    };
    run(DECIDE, folder);
    run(PUBLISH, folder, { TARBALL: `telperion-${at}.tgz` });
    run(PAGE, root, { TAG: said.tag, LATEST: said.latest });
    const told = join(folder, 'told');
    return { wrote: readFileSync(log, 'utf8').trim().replaceAll(folder, '').split('\n').filter(Boolean), text: existsSync(told) ? readFileSync(told, 'utf8') : undefined };
  }

  const PUBLISHED = `npm publish --provenance --access public ./telperion-${version}.tgz`;
  const PAGED = `gh release create v${version} --verify-tag --title ${version} --latest=true --notes-file /page.md`;

  it('makes the page last', () => {
    expect(steps.at(-1).name).toBe(PAGE);
    expect(steps.at(-2).name).toBe(PUBLISH);
  });

  it('publishes a new version and then makes its page', () => {
    const { wrote, text } = release({ onNpm: false });
    expect(wrote).toEqual([PUBLISHED, PAGED]);
    expect(text).toBe(page(version, changelog, readme));
  });

  it('makes the page alone for a version on npm without one, on its own commit', () => {
    expect(release({ onNpm: true, latest: version, tagged: 'abc' }).wrote).toEqual([PAGED]);
    expect(release({ onNpm: true, latest: version, tagged: 'def' }).wrote).toEqual([]);
    expect(release({ onNpm: true, latest: version }).wrote).toEqual([]);
  });

  it('does not call an older version the latest', () => {
    expect(release({ onNpm: true, latest: '999.0.0', tagged: 'abc' }).wrote).toEqual([PAGED.replace('=true', '=false')]);
  });

  it('leaves a page that is there', () => {
    expect(release({ onNpm: true, latest: version, tagged: 'abc', pages: ['v0.0.1', `v${version}`] }).wrote).toEqual([]);
  });

  it('makes no page for a prerelease', () => {
    const next = '9.0.0-next.20270101.abcdef0';
    expect(release({ onNpm: true, at: next, tagged: 'abc' }).wrote).toEqual([]);
    expect(release({ onNpm: false, at: next }).wrote.filter(line => line.startsWith('gh'))).toEqual([]);
    expect(read('.github/workflows/release.yml').split(/^ {2}prerelease:$/m)[1]).not.toContain('gh release');
  });
});
