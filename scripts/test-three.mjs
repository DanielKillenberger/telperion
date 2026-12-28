import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';
import { commitOf } from './steps-kept.mjs';

/* The Three.js trees alone, moving, lit and at each step of detail: build the
 * core wasm module, serve the source with the workspace's own aliases, and run
 * tests/browser/three-motion.mjs, three-light.mjs, three-versions.mjs and
 * three-steps.mjs, or the one named, in a headless Chromium. It needs WebGL 2, which the software renderer gives, and
 * no WebGPU. BROWSER_URL can target an already-served tree instead.
 *
 * It runs on the installed three, the lowest the peer range allows. With
 * --newest it runs on the newest one published, npm's `latest` tag at that
 * moment, or on the one named, as in --newest=0.188.1, and holds its pictures
 * against the lowest one's: AGENTS.md says when. */
const root = new URL('../', import.meta.url), at = path => fileURLToPath(new URL(path, root));
const read = path => JSON.parse(readFileSync(at(path), 'utf8'));
const { paths } = read('tsconfig.json').compilerOptions;
const own = Object.entries(paths).map(([name, [path]]) => ({ find: new RegExp(`^${name}$`), replacement: at(path) }));
const range = read('package.json').peerDependencies.three, [, lowest, below] = /^>=(\S+) <(\S+)$/.exec(range) ?? [];
const servers = [];

/** The address of the source served with the three.js in `folder`. */
async function serve(folder) {
  const three = [['three', 'three.module.js'], ['three/webgpu', 'three.webgpu.js'], ['three/tsl', 'three.tsl.js']]
    .map(([name, file]) => ({ find: new RegExp(`^${name}$`), replacement: at(`${folder}/build/${file}`) }));
  const server = await createServer({
    configFile: false, cacheDir: at(`.flow/tmp/vite-${servers.length}`), resolve: { alias: [...own, ...three] },
    server: { host: '127.0.0.1', port: 0, hmr: false }, optimizeDeps: { noDiscovery: true },
  });
  servers.push(server);
  await server.listen();
  return `http://127.0.0.1:${server.httpServer.address().port}`;
}

/** The three named, or the one npm's `latest` tag names now, unpacked, its scripts not run. */
function fetchNewest(version) {
  let published;
  try {
    const said = JSON.parse(execFileSync('npm', ['view', 'three', 'dist-tags.latest', 'time', '--json'], { encoding: 'utf8', timeout: 60_000 }));
    version ??= said['dist-tags.latest'];
    published = said.time[version];
    const folder = `.flow/tmp/three-${version}`;
    if (!existsSync(at(`${folder}/node_modules/three/build/three.tsl.js`)))
      execFileSync('npm', ['install', '--prefix', at(folder), '--no-save', '--ignore-scripts', '--no-audit', '--no-fund', `three@${version}`], { stdio: 'inherit', timeout: 300_000 });
    return { version, published, folder: `${folder}/node_modules/three` };
  } catch (cause) {
    throw Error(`inconclusive: npm did not hand over the newest three (${version ?? 'its version is unknown'}), so nothing was drawn. Run this again.`, { cause });
  }
}

const past = (a, b) => a.split('.').map(Number).reduce((order, n, i) => order || n - b.split('.').map(Number)[i], 0) >= 0;

async function draw() {
  const named = process.argv.slice(2).filter(arg => !arg.startsWith('--'));
  const red = [];
  for (const name of named.length ? named : ['three-motion', 'three-light', 'three-versions', 'three-steps']) {
    // One run names all there is to mend.
    try { await import(`../tests/browser/${name}.mjs`); } catch (cause) { red.push({ name, cause }); }
  }
  if (red.length === 1) throw red[0].cause;
  if (red.length) throw new AggregateError(red.map(({ cause }) => cause), red.map(({ name, cause }) => `${name}: ${cause.message}`).join('\n'));
}

/** Draws with the newest three, and says whose fault a red run is. */
async function drawNewest(named) {
  const { version, published, folder } = fetchNewest(named);
  const name = `three ${version}, published ${published},`;
  console.log(`drawn with three ${version}, published ${published}; the peer range is ${range}`);
  process.env.BROWSER_LOWEST = await serve('node_modules/three');
  process.env.BROWSER_URL = await serve(folder);
  try {
    await draw();
  } catch (cause) {
    throw Error(`${name} does not draw the tree as three ${lowest} does. If the run on ${lowest} is green and this change leaves packages/three alone, the cause is that release of three and not this change: `
      + `mend packages/three in a change of its own. ${cause.message}`, { cause });
  }
  if (past(version, below)) throw Error(`${name} draws the tree right, but the peer range ${range} leaves it out. No fault of this change: widen the range in package.json and packages/three/package.json, in a change of its own.`);
}

try {
  const installed = read('node_modules/three/package.json').version;
  if (range !== read('packages/three/package.json').peerDependencies.three || installed !== lowest)
    throw Error(`the peer range ${range} must be the same in package.json and packages/three/package.json, and the installed three ${installed} its lowest`);
  const newest = process.argv.find(arg => /^--newest(=|$)/.test(arg));
  // The commit the grown trees' readings are kept for: only this checkout as it
  // is committed, built here and drawn with the installed three.
  process.env.STEPS_COMMIT = newest || process.env.BROWSER_URL || process.env.WASM_BUILT ? '' : commitOf();
  if (!process.env.BROWSER_URL) execFileSync(process.execPath, ['scripts/build-wasm.mjs'], { stdio: 'inherit', timeout: 600_000 });
  if (newest) await drawNewest(newest.split('=')[1]);
  else {
    process.env.BROWSER_URL ??= await serve('node_modules/three');
    await draw();
  }
} catch (error) {
  // GitHub shows this line on the run's own page.
  if (process.env.GITHUB_ACTIONS) console.log(`::error::${error.message.replaceAll('\n', '%0A')}`);
  throw error;
} finally {
  await Promise.all(servers.map(server => server.close()));
}
