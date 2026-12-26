import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

/* The package in a stranger's project: the tarball npm would publish, from
 * the built dist, unpacked beside the repository's own three.js and its types.
 * A small TypeScript consumer of every entry compiles as `module: nodenext`
 * and as `moduleResolution: bundler`, the declarations checked with it. And
 * no link of the README npm shows is dead there. */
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
  compile(Object.keys(entries).filter(entry => entries[entry].types));
  if (!peers['@types/three'] || peers['@types/three'] !== peers.three || !meta['@types/three']?.optional)
    failures.push(`@types/three must be an optional peer with three's own range, ${peers.three}; it is ${peers['@types/three'] ?? 'not named'}`);
  links(readFileSync(join(own, 'README.md'), 'utf8'), own);
} finally {
  rmSync(project, { recursive: true });
}
if (failures.length) throw Error(failures.join('\n'));
console.log("The tarball: a TypeScript consumer of every entry compiles as nodenext and as bundler, and the README's links hold.");

/** Compiles a consumer of `entries` both ways. */
function compile(entries) {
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
      execFileSync(process.execPath, [at('node_modules/typescript/bin/tsc'), '--noEmit', '--strict', '--target', 'es2022', '--lib', 'es2023,dom,dom.iterable', '--module', how[0], '--moduleResolution', how[1], 'main.ts'], { cwd: project, encoding: 'utf8' });
    } catch (e) {
      const said = String(e.stdout).trim().split('\n');
      failures.push(`A consumer with ${name} does not compile, ${said.length} lines:\n${said.slice(0, 8).join('\n')}`);
    }
  }
}

/** A link leads into the tarball or to a full address. One to the repository's
 * own master must name a file that is there. */
function links(readme, own) {
  const master = 'https://github.com/DanielKillenberger/telperion/blob/master/';
  for (const [, inline, defined] of readme.matchAll(/\]\(([^)\s]+)[^)]*\)|^\[[^\]]+\]:\s*(\S+)/gm)) {
    const link = inline ?? defined, [path] = link.split('#');
    if (link.startsWith('#')) continue;
    if (link.startsWith(master) ? !existsSync(at(path.slice(master.length))) : !/^https?:/.test(link) && !existsSync(join(own, path)))
      failures.push(`README.md: the link ${link} leads nowhere for a reader of the npm package`);
  }
}
