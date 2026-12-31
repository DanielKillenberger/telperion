import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';

const repo = 'https://github.com/DanielKillenberger/telperion/';
const master = repo + 'blob/master/';
const raw = 'https://raw.githubusercontent.com/DanielKillenberger/telperion/master/docs/readme/';
const read = path => readFileSync(path, 'utf8');
export const digest = file => createHash('sha256').update(readFileSync(file)).digest('hex');

// The entire README is one page, its installation and two alternatives.
// Adding a fence needs another case in the browser run.
export function examples(text) {
  const blocks = [...text.matchAll(/^```(\w+)\n([\s\S]*?)^```$/gm)];
  assert.equal(text.match(/^\s*(?:```|~~~)/gm)?.length, 2 * blocks.length, 'Unsupported README fence');
  assert.deepEqual(blocks.map(m => m[1]), ['sh', 'js', 'html', 'js', 'js'], 'Run every README block');
  const [install, config, page, forest, cut] = blocks.map(m => m[2].trim());
  assert(page.endsWith('</script>'), 'Append the examples inside the module');
  return { install, config, page, forest, cut };
}

// Only run the three expected commands, with versions from package.json.
export function installation(install) {
  const pkg = JSON.parse(read('package.json'));
  const three = /<(\d+)\.(\d+)\.0/.exec(pkg.peerDependencies.three);
  const vite = /\d+/.exec(pkg.devDependencies.vite)[0];
  assert.equal(install, [
    'npm init -y', `npm install telperion three@${three[1]}.${Number(three[2]) - 1}`, `npm install -D vite@${vite}`
  ].join('\n'), 'README installation disagrees with package.json');
}

// A new figure in prose needs a source here.
export function figures(text, presets) {
  const pkg = JSON.parse(read('package.json'));
  const unreal = /UE_(\d+\.\d+)/.exec(read('scripts/ue-release-zip.sh'))[1];
  assert(/\b[\d,]+ leaves/.test(text), 'Missing oak measurement');
  const prose = text.replace(/\b[\d,]+ leaves/, '').replace(/^```\w+\n[\s\S]*?^```$/gm, '').replace(/\]\([^)]*\)/g, ']');
  assert.deepEqual(prose.match(/\b\d+(?:\.\d+)*\b/g), [pkg.version, String(presets), '100', '0.4', unreal],
    'Check the Telperion version, preset count, Studio settings and Unreal version in README.md');
}

function anchor(text, name) {
  return [...text.matchAll(/^#+ (.+)$/gm)].some(([, title]) =>
    title.trim().toLowerCase().replace(/[^\w -]/g, '').replaceAll(' ', '-') === name);
}

export async function external(link, request = fetch) {
  let reason;
  for (let i = 0; i < 2; i++) {
    let response;
    try {
      response = await request(link, { signal: AbortSignal.timeout(6000) });
      await response.body?.cancel();
    } catch (error) {
      reason = error.message;
      continue;
    }
    if (response.ok) return;
    if ([404, 410].includes(response.status)) throw Error(`${link} returned ${response.status}`);
    reason = response.status;
  }
  console.warn(`Could not verify ${link} (${reason})`);
}

export async function links(text, manifest, request = fetch) {
  const { version } = JSON.parse(read('package.json'));
  assert.equal(manifest.version, version, 'Redraw the README pictures with npm run readme:draw');
  const pictures = {}, outside = new Set();
  for (const [, image, href, definition] of text.matchAll(/(!?)\[[^\]]*\]\(([^)]+)\)|^\[[^\]]+\]:\s*(\S+)/gm)) {
    const link = href ?? definition;
    if (image) {
      assert(link.startsWith(raw), `Use a public README image URL: ${link}`);
      const name = link.slice(raw.length);
      assert(/^[a-z-]+\.webp$/.test(name), 'Use a gallery file name');
      pictures[name] = digest('docs/readme/' + name);
    } else if (link.startsWith(master) || link.startsWith('#')) {
      const [path, hash] = link.replace(master, '').split('#');
      const source = path ? read(path) : text;
      if (hash) assert(anchor(source, hash), `No heading for ${link}`);
    } else {
      assert(link.startsWith('https://') && (!link.startsWith(repo) || link === repo + 'releases'),
        `Use the full master URL for ${link}`);
      outside.add(link);
    }
  }
  assert(Object.keys(pictures).length, 'No README pictures');
  assert.deepEqual(pictures, manifest.pictures, 'README pictures differ from npm run readme:draw');
  await Promise.all([...outside].map(link => external(link, request)));
}
