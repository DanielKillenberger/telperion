import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { readdir } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

/* The package as Node loads it: dist/telperion.js and dist/field.js import
 * with no Wasm source given, so each entry reads its module from beside
 * itself through a `file:` URL, which is the README's first example. Runs on
 * a built dist and builds nothing itself.
 *
 * Every shipped preset at seeds 1, 7 and 42 builds through telperion.js
 * with surface and foliage, each case in its own process, because Wasm
 * memory only grows: a case's `memoryBytes` is its own high-water mark, held
 * at or under 3.5 GiB of the 32-bit binding's 4 GiB (fn-291), and printed:
 * the check that every shipped preset at its own seed (42) builds in Wasm,
 * in place of the kept-phytomer ceiling (fn-369). The 24 cases take about
 * four minutes on the owner's desk (fn-291 PROBE.md). One more case must be
 * refused by name: a tree the machine cannot hold. One moves: an oak
 * built with `motion` sways under wind and stands at rest without it. And
 * one is drawn: `telperion/three`, imported by the package's own name as a
 * consumer does, makes that oak a Three.js group that moves. */
const dist = new URL('../dist/', import.meta.url);
const LIMIT = 3.5 * 2 ** 30;
const REFUSED_AGE = 80;
const SEEDS = [1, 7, 42];

/** One case: build it, check its wood chunks and its memory, report a row. */
async function one(id, seed) {
  const { TreeEngine, PRESETS } = await import(new URL('telperion.js', dist));
  const family = structuredClone(PRESETS.find(p => p.id === id));
  family.skeleton.seed = seed;
  const engine = await TreeEngine.create();
  const started = performance.now();
  const tree = engine.build(family, { surface: true, foliage: true });
  const seconds = (performance.now() - started) / 1000;
  const nodes = tree.diagnostics.nodes;
  const { chunks } = tree.surface;
  if (!(nodes > 0) || chunks.length === 0 || chunks.length !== tree.diagnostics.surfaceChunks) throw Error('built no tree');
  // The wood in chunks: none past 65,536 vertices, two oct components a
  // vertex, every 16-bit index inside its own chunk.
  for (const [k, c] of chunks.entries()) {
    const vertices = c.positions.length / 3;
    const whole = vertices > 0 && vertices <= 65536 && c.normals.length === vertices * 2 && c.indices.length > 0;
    if (!whole || !c.indices.every(i => i < vertices)) throw Error(`wood chunk ${k} is malformed`);
  }
  // The flowers beside the leaves (fn-294): present exactly where the core
  // names their reference, three words a floret and a whole flower mesh.
  const organ = tree.organ, reference = tree.diagnostics.organReference;
  if (Boolean(organ) !== (reference !== null)) throw Error('flowers and their reference disagree');
  if (organ && (organ.leaves.length === 0 || organ.leaves.length % 3 || !organ.indices.every(i => i < organ.positions.length / 3))) throw Error('flowers are malformed');
  const memory = engine.memoryBytes;
  if (memory > LIMIT) throw Error(`Wasm memory ${mib(memory)} MiB is over the ${mib(LIMIT)} MiB bar`);
  return { nodes, chunks: chunks.length, memory, seconds };
}

/** A tree 32-bit Wasm cannot hold (fn-369 step 2, updated fn-385.4): the
 * closed-loop grower's ~25x memory reduction fits a plain age-118 spruce in
 * 186 MiB, so an extreme-productivity spruce at `REFUSED_AGE` pushes past
 * 32-bit Wasm's 4 GiB wall, is refused by name with the bytes it asked for,
 * and the next request on the same engine builds cleanly. */
async function refused() {
  const { TreeEngine, PRESETS } = await import(new URL('telperion.js', dist));
  const spruce = PRESETS.find(p => p.id === 'norway-spruce');
  const family = structuredClone(spruce);
  family.age = REFUSED_AGE;
  family.traits.wood.pMax = 5.0;
  family.traits.wood.lmaC = 0.005;
  family.traits.form.shootMaxM = 2.0;
  family.traits.form.branchReadiness = 15.0;
  family.traits.form.twigForkProb = 1.0;
  // Weaker apical control lets this stress tree sustain a wide crown.
  // With the preset value even age 250 fits in 32-bit Wasm.
  family.traits.form.apicalControl = 0.55;
  const engine = await TreeEngine.create();
  let said;
  try {
    engine.build(family, { surface: true, foliage: true });
  } catch (e) {
    said = e instanceof Error ? e.message : String(e);
  }
  if (said === undefined) throw Error('built a tree it should have refused');
  const named = /^Tree core: the [\w' ]+ needs (\d+) bytes and the machine did not give them(?: \((\d+) bytes live\))?$/.exec(said);
  if (!named) throw Error(`not refused by name: ${said}`);
  const live = named[2] === undefined ? null : Number(named[2]);
  const next = engine.build(spruce, { surface: true, foliage: true });
  if (!(next.diagnostics.nodes > 0)) throw Error('the next request built no tree');
  return { said, live, next: next.diagnostics.nodes, memory: engine.memoryBytes };
}

/** The package's motion as Node loads it: every wood vertex and leaf of an
 * oak has a limb, wind carries the trunk's tip off its rest point by the
 * exported `deformPoint`, and calm air puts every pose back at rest. */
async function moves() {
  const { TreeEngine, PRESETS, POSE_FLOATS, deformPoint } = await import(new URL('telperion.js', dist));
  const family = { ...structuredClone(PRESETS.find(p => p.id === 'oregon-white-oak')), age: 14 };
  const tree = (await TreeEngine.create()).build(family, { surface: true, foliage: true, motion: true });
  const { motion, surface, foliage } = tree;
  const limbs = motion.limbCount, inside = ids => ids.every(id => id < limbs);
  if (!(limbs > 1) || motion.poses().length !== limbs * POSE_FLOATS) throw Error('the poses are not 20 floats a limb');
  if (!surface.chunks.every(c => c.limbIds.length === c.positions.length / 3 && inside(c.limbIds))) throw Error('a wood vertex has no limb');
  if (foliage.limbIds.length !== foliage.leaves.length / 3 || !inside(foliage.limbIds)) throw Error('a leaf has no limb');
  const rest = motion.poses().slice(), tip = motion.limbs[0].tipRest;
  motion.setWind(0.7);
  let poses = rest;
  for (let k = 1; k <= 90; k++) poses = motion.advance(k / 60);
  const swayed = Math.hypot(...deformPoint(poses, 0, tip).map((v, k) => v - tip[k]));
  if (!(swayed > 1e-3) || motion.settled()) throw Error('the wind moved nothing');
  motion.setWind(0);
  poses = motion.advance(91 / 60);
  if (!motion.settled() || !poses.every((v, k) => v === rest[k])) throw Error('calm air did not put the tree at rest');
  return { limbs, swayed };
}

/** `telperion/three` through the export map: the entry reads Three.js from
 * the consumer's install and the main entry by the package's name, so the
 * engine imported beside it is the one module its `deformPoint` comes from.
 * An oak built with motion becomes a mesh a wood chunk and one of leaves,
 * and wind moves them. */
async function three() {
  const [{ buildThreeTree }, { TreeEngine, PRESETS }] = await Promise.all([import('telperion/three'), import('telperion')]);
  const family = { ...structuredClone(PRESETS.find(p => p.id === 'oregon-white-oak')), age: 14 };
  const output = (await TreeEngine.create()).build(family, { surface: true, foliage: true, motion: true });
  const tree = buildThreeTree(output, family), meshes = tree.children.length;
  if (meshes !== output.surface.chunks.length + 1) throw Error(`the group holds ${meshes} meshes for ${output.surface.chunks.length} wood chunks and the leaves`);
  if (!tree.children.every(mesh => mesh.geometry.hasAttribute('aLimbId'))) throw Error('a mesh rides no limb');
  tree.setWind(0.7);
  let moving = false;
  for (let k = 1; k <= 90; k++) moving = tree.updateMotion(k / 60);
  const tip = output.motion.limbs[0].tipRest;
  const swayed = Math.hypot(...tree.deformPoint(0, tip).map((v, k) => v - tip[k]));
  if (!moving || !(swayed > 1e-3)) throw Error('the wind moved nothing');
  tree.dispose();
  return { meshes, swayed };
}

const mib = bytes => Math.round(bytes / 2 ** 20).toLocaleString('en');
const args = process.argv.slice(2);
if (args[0] === '--refused') {
  try {
    console.log(JSON.stringify(await refused()));
  } catch (e) {
    console.error(`telperion.js: norway-spruce seed 42 at ${REFUSED_AGE}: ${e instanceof Error ? e.message : e}`);
    process.exitCode = 1;
  }
} else if (args[0] === '--moves') {
  try {
    console.log(JSON.stringify(await moves()));
  } catch (e) {
    console.error(`telperion.js: oregon-white-oak in motion: ${e instanceof Error ? e.message : e}`);
    process.exitCode = 1;
  }
} else if (args[0] === '--three') {
  try {
    console.log(JSON.stringify(await three()));
  } catch (e) {
    console.error(`telperion.js: telperion/three: ${e instanceof Error ? e.message : e}`);
    process.exitCode = 1;
  }
} else if (args[0] === '--case') {
  const [id, seed] = [args[1], Number(args[2])];
  try {
    console.log(JSON.stringify(await one(id, seed)));
  } catch (e) {
    console.error(`telperion.js: ${id} seed ${seed}: ${e instanceof Error ? e.message : e}`);
    process.exitCode = 1;
  }
} else {
  const present = new Set(await readdir(dist));
  for (const file of ['telperion.js', 'telperion.wasm', 'field.js', 'presets.js', 'voxelize.js', 'sight.js', 'three.js', 'three-light.js', 'three-bark.js', 'three-marks.js', 'three-stalk.js', 'forest.js', 'bake.js']) {
    if (!present.has(file)) throw Error(`dist/${file} is missing; run npm run build first`);
  }
  // Every file the export map names is in dist, the declarations among them.
  const { exports: entries } = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'));
  for (const target of Object.values(entries).flatMap(entry => typeof entry === 'string' ? [entry] : Object.values(entry))) {
    if (!existsSync(new URL(`../${target}`, import.meta.url))) throw Error(`package.json exports ${target}, which the build did not write`);
  }
  // The adapter carries neither Three.js nor the package: it imports both
  // by name, so a consumer without Three.js pays nothing for it.
  for (const [file, reads] of [['three.js', './three-bark.js,./three-light.js,telperion,three'], ['three-light.js', './three-bark.js,three'], ['three-bark.js', 'telperion,three'], ['three-marks.js', './three-bark.js'], ['three-stalk.js', './three-bark.js'], ['forest.js', './three-light.js,telperion/three,three']]) {
    const imported = [...readFileSync(new URL(file, dist), 'utf8').matchAll(/(?:^|;)import\b[^"']*["']([^"']+)["']/gm)].map(m => m[1]).sort();
    if (imported.join() !== reads) throw Error(`dist/${file} imports ${imported.join(', ') || 'nothing'}; it reads ${reads} and nothing else`);
  }
  // The marks of some barks and the stalks of flowers are fetched when a tree has them.
  const adapter = readFileSync(new URL('three.js', dist), 'utf8');
  for (const late of ['three-marks', 'three-stalk']) {
    if (!new RegExp(`import\\(["'\`]\\./${late}\\.js["'\`]\\)`).test(adapter)) throw Error(`dist/three.js does not fetch ${late}.js when a tree needs it`);
  }
  for (const absent of ['telperion-render.wasm', 'telperion-studio-export.wasm', 'telperion_studio_export.js', 'module.js', 'browser/render.d.ts', 'browser/module.d.ts']) {
    if (existsSync(new URL(absent, dist))) throw Error(`dist/${absent} must not ship in the npm package`);
  }
  const mainEntry = readFileSync(new URL('telperion.js', dist), 'utf8');
  if (/telperion-render\.wasm|telperion-studio-export\.wasm|createRenderer/.test(mainEntry)) {
    throw Error('dist/telperion.js must not reference telperion-render.wasm, telperion-studio-export.wasm, or createRenderer');
  }
  // The core's module ships without custom sections (fn-366, lever a).
  const core = new WebAssembly.Module(readFileSync(new URL('telperion.wasm', dist)));
  const custom = ['name', 'producers', 'target_features'].filter(n => WebAssembly.Module.customSections(core, n).length);
  if (custom.length) throw Error(`telperion.wasm ships custom sections: ${custom.join(', ')}`);
  const { PRESETS, decodeNormals } = await import(new URL('telperion.js', dist));
  if (typeof decodeNormals !== 'function') throw Error('telperion.js does not export decodeNormals');
  const failures = [];
  for (const { id } of PRESETS) {
    for (const seed of SEEDS) {
      try {
        const out = execFileSync(process.execPath, [fileURLToPath(import.meta.url), '--case', id, String(seed)], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
        const row = JSON.parse(out.trim().split('\n').pop());
        console.log(`telperion.js: ${id} seed ${seed}: ${row.nodes} nodes, ${row.chunks} wood chunks, ${mib(row.memory)} MiB, ${row.seconds.toFixed(1)} s`);
      } catch (e) {
        const said = String(e.stderr ?? '').trim().split('\n').findLast(l => l.startsWith('telperion.js:'));
        const failure = said ?? `telperion.js: ${id} seed ${seed}: the case process ${e.signal ? `was killed by ${e.signal}` : `exited ${e.status}`}`;
        console.error(failure);
        failures.push(failure);
      }
    }
  }
  try {
    const out = execFileSync(process.execPath, [fileURLToPath(import.meta.url), '--refused'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
    const row = JSON.parse(out.trim().split('\n').pop());
    console.log(`telperion.js: norway-spruce seed 42 at ${REFUSED_AGE}: ${row.said}; the next request built ${row.next} nodes in ${mib(row.memory)} MiB`);
  } catch (e) {
    const said = String(e.stderr ?? '').trim().split('\n').findLast(l => l.startsWith('telperion.js:'));
    const failure = said ?? `telperion.js: norway-spruce seed 42 at ${REFUSED_AGE}: the case process ${e.signal ? `was killed by ${e.signal}` : `exited ${e.status}`}`;
    console.error(failure);
    failures.push(failure);
  }
  try {
    const out = execFileSync(process.execPath, [fileURLToPath(import.meta.url), '--moves'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
    const row = JSON.parse(out.trim().split('\n').pop());
    console.log(`telperion.js: oregon-white-oak in motion: ${row.limbs} limbs, the trunk's tip swayed ${row.swayed.toFixed(3)} m in wind and stood at rest in calm air`);
  } catch (e) {
    const said = String(e.stderr ?? '').trim().split('\n').findLast(l => l.startsWith('telperion.js:'));
    const failure = said ?? `telperion.js: oregon-white-oak in motion: the case process ${e.signal ? `was killed by ${e.signal}` : `exited ${e.status}`}`;
    console.error(failure);
    failures.push(failure);
  }
  try {
    const out = execFileSync(process.execPath, [fileURLToPath(import.meta.url), '--three'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
    const row = JSON.parse(out.trim().split('\n').pop());
    console.log(`telperion.js: telperion/three: ${row.meshes} meshes by the package's own name, the trunk's tip swayed ${row.swayed.toFixed(3)} m in wind`);
  } catch (e) {
    const said = String(e.stderr ?? '').trim().split('\n').findLast(l => l.startsWith('telperion.js:'));
    const failure = said ?? `telperion.js: telperion/three: the case process ${e.signal ? `was killed by ${e.signal}` : `exited ${e.status}`}`;
    console.error(failure);
    failures.push(failure);
  }
  if (failures.length) throw Error(`${failures.length} of ${PRESETS.length * SEEDS.length + 3} cases failed:\n${failures.join('\n')}`);
  // The field grows on the CPU (fn-353): in Node, without WebGPU, it reads
  // out the grid the main entry's build reads out, from the Wasm beside it.
  const { growField } = await import(new URL('field.js', dist));
  const { presetById: preset } = await import(new URL('presets.js', dist));
  const { TreeEngine } = await import(new URL('telperion.js', dist));
  const birch = preset('silver-birch');
  const grid = await growField(birch, 36);
  const built = (await TreeEngine.create()).build(birch, { field: { n: 36 } }).field;
  if (grid.n !== 36 || !grid.answer.flags.some(f => f & 1) || JSON.stringify(grid) !== JSON.stringify(built)) throw Error('field.js in Node: the grid is not the main entry\'s');
  // Line of sight reads a built tree's arrays and loads no Wasm: neither the
  // entry nor the leaf reader it shares names the engine or the module.
  for (const file of ['sight.js', 'leaf.js']) if (/core\.js|\.wasm/.test(readFileSync(new URL(file, dist), 'utf8'))) throw Error(`${file} names the engine or its Wasm`);
  const { createSight } = await import('telperion/sight');
  const sight = createSight((await TreeEngine.create()).build(birch, { structure: true, foliage: true }));
  const [through, past] = [0, 40].map(x => sight.visible({ x: x - 20, y: 7, z: 0 }, { x: x + 20, y: 7, z: 0 }, 0.4));
  if (!(through < 0.2) || past !== 1) throw Error(`sight.js in Node: ${through} through the birch's crown, ${past} beside it`);
  // The presets are plain data (fn-317 R3): their entry imports nothing,
  // so loading it fetches no Wasm.
  const presets = readFileSync(new URL('presets.js', dist), 'utf8');
  if (/\bimport\b|\.wasm/.test(presets)) throw Error('presets.js imports or names a module');
  const side2 = await growField(birch, 2).then(() => 'grown', e => String(e.message));
  if (!side2.includes('field grid side')) throw Error(`field.js in Node, a side of two: ${side2}`);
  console.log(`dist in Node ${process.version}: telperion.js built all ${PRESETS.length * SEEDS.length} cases from the Wasm beside it, each at or under ${mib(LIMIT)} MiB; field.js grew the birch's grid without WebGPU and refused a side of two by name.`);
}
