import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

/* The package in a stranger's project: the tarball npm would publish, from
 * the built dist, unpacked beside the repository's own three.js and its types.
 * A small TypeScript consumer of every entry compiles as `module: nodenext`
 * and as `moduleResolution: bundler`, the declarations checked with it, and
 * with it the example of every npm row of the import table in docs/imports.md, which
 * the site's /use page repeats. The table links are checked and the Unreal plugin carries the package's version. */
const root = fileURLToPath(new URL('../', import.meta.url)), at = path => join(root, path);
const failures = [];

const project = mkdtempSync(join(tmpdir(), 'telperion-consumer-'));
try {
  const [{ filename }] = JSON.parse(execFileSync('npm', ['pack', '--json', '--ignore-scripts', '--pack-destination', project], { cwd: root, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }));
  const own = join(project, 'node_modules/telperion');
  mkdirSync(own, { recursive: true });
  execFileSync('tar', ['-xzf', join(project, filename), '--strip-components=1', '-C', own]);
  for (const name of ['three', '@types/three']) {
    mkdirSync(dirname(join(project, 'node_modules', name)), { recursive: true });
    symlinkSync(at(`node_modules/${name}`), join(project, 'node_modules', name));
  }
  const { exports: entries, peerDependencies: peers, peerDependenciesMeta: meta } = JSON.parse(readFileSync(join(own, 'package.json'), 'utf8'));
  const guide = readFileSync(at('docs/imports.md'), 'utf8');
  compile(Object.keys(entries).filter(entry => entries[entry].types), examples(guide));
  if (!peers['@types/three'] || peers['@types/three'] !== peers.three || !meta['@types/three']?.optional)
    failures.push(`@types/three must be an optional peer with three's own range, ${peers.three}; it is ${peers['@types/three'] ?? 'not named'}`);
  links(guide);
  table(guide);
  const { version } = JSON.parse(readFileSync(at('package.json'), 'utf8')), { VersionName } = JSON.parse(readFileSync(at('plugins/unreal/Telperion/Telperion.uplugin'), 'utf8'));
  if (VersionName !== version) failures.push(`plugins/unreal/Telperion/Telperion.uplugin says ${VersionName}, package.json says ${version}: they carry one version`);
} finally {
  rmSync(project, { recursive: true });
}
if (failures.length) throw Error(failures.join('\n'));
console.log("The tarball: a TypeScript consumer of every entry and the example of every npm row of the import table compile as nodenext and as bundler, the import guide's links hold, the site repeats the table, and the Unreal plugin carries the package's version.");

/** The example each npm row of the import table in docs/imports.md links to, as files to
 * compile: the first TypeScript block under the heading the link names, or of
 * the page where it names none. It has to import what its row says. */
function examples(guide) {
  const rows = guide.split('\n## Where to import from\n')[1].split('\n## ')[0].split('\n').filter(line => /^\|.*`telperion[`/]/.test(line));
  if (!rows.length) failures.push('docs/imports.md: the import table has no npm row');
  return rows.map((row, k) => {
    const entries = [...row.matchAll(/`(telperion(?:\/[a-z/]+)?)`/g)].map(m => m[1]);
    const [, page, heading] = row.match(/\]\(https:\/\/github\.com\/DanielKillenberger\/telperion\/blob\/master\/([^)#]+)#?([^)]*)\)/) ?? [];
    const text = page && existsSync(at(page)) ? readFileSync(at(page), 'utf8') : '';
    const section = heading ? text.split(/^## /m).slice(1).find(part => slug(part.split('\n')[0]) === heading) : text;
    const code = section?.match(/```ts\n([\s\S]*?)```/)?.[1] ?? '';
    for (const entry of entries) if (!code.includes(`from "${entry}"`)) failures.push(`docs/imports.md: the example of ${entries.join(' and ')}, ${page}#${heading}, does not import ${entry}`);
    const file = `example-${k}.ts`;
    writeFileSync(join(project, file), `${code}\nexport {};\n`);
    return file;
  });
}

/** The site's /use page carries the import table in docs/imports.md, row for row. */
function table(guide) {
  const plain = text => text.replace(/<[^>]+>|`/g, '').trim();
  const rows = guide.split('\n## Where to import from\n')[1].split('\n## ')[0].split('\n').filter(line => line.startsWith('| ')).slice(1).map(line => {
    const [task, from, example] = line.slice(1, -1).split('|'), [, text, link] = example.match(/\[([^\]]+)\]\(([^)]+)\)/) ?? [];
    return [plain(task), plain(from), text, link].join(' | ');
  });
  const page = [...readFileSync(at('apps/use/use.html'), 'utf8').matchAll(/<th scope="row">(.*?)<\/th><td>(.*?)<\/td><td><a href="([^"]+)">(.*?)<\/a><\/td>/g)]
    .map(([, task, from, link, text]) => [plain(task), plain(from), text, link].join(' | '));
  if (page.join('\n') !== rows.join('\n')) failures.push(`apps/use/use.html does not carry the import table in docs/imports.md row for row; they differ in:\n${[...rows.filter(row => !page.includes(row)), ...page.filter(row => !rows.includes(row))].join('\n') || 'the order'}`);
}

/** The anchor GitHub gives a heading. */
function slug(heading) {
  return heading.trim().toLowerCase().replace(/[^\w\- ]/g, '').replaceAll(' ', '-');
}

/** Compiles a consumer of `entries`, and the example files, both ways. */
function compile(entries, files) {
  writeFileSync(join(project, 'package.json'), JSON.stringify({ type: 'module' }));
  writeFileSync(join(project, 'main.ts'), `${entries.map((entry, k) => `import * as entry${k} from "telperion${entry.slice(1)}";`).join('\n')}
import * as tsl from "three/tsl";
import { presetById, TreeEngine, type Family, type TreeOutput } from "telperion";
import { buildThreeTree } from "telperion/three";
import { SightForest, type PlacedSight, type SightBlocker } from "telperion/sight";
export const all = [${entries.map((_, k) => `entry${k}`)}];
const family: Family = presetById("yoshino-cherry");
const output: TreeOutput = (await TreeEngine.create()).build(family, { surface: true, foliage: true });
export const height: number = buildThreeTree(output, family, { tsl }).position.y;
// @ts-expect-error: the names are typed, not \`any\`
export const wrong: string = family.age;
// An empty stand is one of placed trees, to be filled later; a mixed one hands back what it took.
let stand = new SightForest([]);
export const fill = (trees: PlacedSight[]) => { stand = new SightForest(trees); };
export const names = (rocks: (SightBlocker & { name: string })[], at: { x: number; y: number; z: number }) => new SightForest(rocks).each(at, at, 0, rock => { rock.name; });
`);
  for (const [name, how] of [['module: nodenext', ['nodenext', 'nodenext']], ['moduleResolution: bundler', ['esnext', 'bundler']]]) {
    try {
      execFileSync(process.execPath, [at('node_modules/typescript/bin/tsc'), '--noEmit', '--strict', '--target', 'es2022', '--lib', 'es2023,dom,dom.iterable', '--module', how[0], '--moduleResolution', how[1], 'main.ts', ...files], { cwd: project, encoding: 'utf8' });
    } catch (e) {
      const said = String(e.stdout).trim().split('\n');
      failures.push(`A consumer with ${name} does not compile, ${said.length} lines:\n${said.slice(0, 8).join('\n')}`);
    }
  }
}

/** A link leads into the docs or to a full address. One to the repository's
 * own master must name a file that is there. */
function links(guide) {
  const master = 'https://github.com/DanielKillenberger/telperion/blob/master/';
  for (const [, inline, defined] of guide.matchAll(/\]\(([^)\s]+)[^)]*\)|^\[[^\]]+\]:\s*(\S+)/gm)) {
    const link = inline ?? defined, [path] = link.split('#');
    if (link.startsWith('#')) continue;
    if (link.startsWith(master) ? !existsSync(at(path.slice(master.length))) : !/^https?:/.test(link) && !existsSync(at(join('docs', path))))
      failures.push(`docs/imports.md: the link ${link} leads nowhere in the guide`);
  }
}
