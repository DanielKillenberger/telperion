import type { LeafReference } from "./leaf";
import type { BakedMaps } from "./maps";
import { TreeMotion, type MotionCore } from "./motion";
import type { Family } from "./presets";
import { finite, wire } from "./wire";
import { wasmSource } from "../wasm-source";
import type { Bounds, FieldGrid, Grid } from "../field/types";
export { presetById, ORDINARY, OREGON_WHITE_OAK, NORWAY_SPRUCE, SILVER_BIRCH, TELPERION, LAURELIN, TWO_TREES, PRESETS } from "./presets";
export type { Family, TreePreset } from "./presets";

export interface Outputs {
  /** The wood. `"limbs"`, beside `steps`, gives only what the gathered twigs
   * of `steps.twigs` leave to draw: the triangles on wood at least `under`
   * metres in radius, for half to two thirds of the memory. `bounds` stays the
   * whole tree's. */
  surface?: boolean | "limbs"; foliage?: boolean; structure?: boolean;
  /** `false` leaves out `foliage.mask`, which takes about 0.1 s the first
   * time a leaf is built, for a consumer that draws no leaf from it. */
  mask?: boolean;
  /** The drawn tree's field read out to a grid of `n` cells a side over its
   * box (`telperion/field/voxelize`'s `Grid`, a whole number from 3 to 256),
   * from the solved tree and the leaf plan: no leaf is placed for it, and a
   * family the plan cannot describe is refused by name. No render buffers
   * transfer unless surface/foliage are requested separately. Limbs are
   * named at the family's `clumpSystemOrder`, or at `limbOrder`, a higher
   * one parting the crown into more and smaller systems. */
  field?: { n: number; limbOrder?: number };
  /** The tree's wind and contact solver beside its buffers: `motion` on the
   * output, and `limbIds` on each wood chunk, the foliage and the flowers
   * that were asked for. Off by default; without it nothing changes. */
  motion?: boolean;
  /** The whole tree as plain meshes from coarse to fine, for a game that
   * draws many: groups of leaves and twigs down to 0.2 m, or down to
   * `finest` metres. Coarser steps alone are quicker made and smaller.
   * Beside `surface`, the tree's twigs come gathered too, for a tree so near
   * that its leaves are drawn one by one. */
  steps?: boolean | { finest: number };
}
export type { Bounds } from "../field/types";
/** What each stage took. `curveMs` is the limbs a tree is drawn from, `surfaceMs` the
 * wood as a mesh beside them. */
export interface Timings { growthMs: number; curveMs: number; surfaceMs: number; planMs: number; foliageMs: number; fieldMs: number; stepsMs: number; coreMs: number; transferMs: number; buildMs: number }
/** Which stages a build ran. `foliage` is the placement and the cull together;
 * `contacts` the wood's contact surface under placement; `plan` the leaf plan
 * a field request read. */
export interface Stages {
  surface: boolean; foliage: boolean; placement: boolean; cull: boolean; contacts: boolean; plan: boolean; field: boolean;
}
/** Half-open prototype ranges exclude connectors; indices are scalar offsets. */
export interface FoliageAnatomy {
  outline: [widestAt: number, baseFullness: number, tipSharpness: number, lobeCount: number,
    lobeDepth: number, palmate: number, serrationDepth: number, serrationCount: number,
    mainVeins: number, lobeBluntness: number, cordation: number, acumination: number];
  unit: "leaf" | "needle"; vertices: [number, number]; indices: [number, number]; sections: [number, number][];
}
/** The leaf's outline as a square texture, `edge` texels a side: white RGBA
 * bytes whose alpha is the outline, with the two texture coordinates of each
 * vertex of the leaf mesh. Clamp to the edges, make each mip level the mean of
 * the one before and the last, a single texel, at least one half, or a leaf
 * may vanish edge-on; drop every fragment whose alpha is below one half. */
export interface LeafMask { edge: number; texels: Uint8Array; uv: Float32Array }
/** What `bakeMaps` draws a bark's maps from and a leaf's, null without
 * foliage; the share of a leaf its coloured margin covers; and sixteen
 * numbers for the marks a bark carries over its relief, its pores and what it
 * sheds, null on a bark without any. The marks alone are the specimen's own. */
export interface MapInputs { bark: number[]; leaf: number[] | null; margin: number; marks: number[] | null }
/** What a leaf's surface shows where it is too small to show its maps: the
 * mean RGBA8 of each of the two (`bakeMaps`), and how much of all that an eye
 * sees of its parts shows their upper side whatever way they are turned, and
 * how much their underside: a closed needle never shows the inside of it. */
export interface FarLeaf { mean: [number[], number[]]; sides: [upper: number, under: number] }
const farLeaf = (of: number[]): FarLeaf => ({ mean: [of.slice(0, 4), of.slice(4, 8)], sides: [of[8], of[9]] });
/** What a flower's stalks are laid from: the metres of the rachis an
 * inflorescence hangs from, how far it droops, half the stalks' width and the
 * metres of a floret's own stalk in `rows`; how heavily a fruit bends its
 * stalk; and the linear colours of the stalk and of the cup under the petals. */
export interface Stalks { rows: [number, number, number, number]; load: number; colours: [[number, number, number], [number, number, number]] }
export interface Diagnostics {
  biologicalUnits: number | null; foliageAnatomy: FoliageAnatomy | null;
  nodes: number; crossover: number; capped: boolean; levelCapped: boolean;
  attractionCapped: boolean; complete: boolean;
  /** Twig detail kept, in sixteenths of a generation, where the node budget reduced the tree. */
  twigDetail: number | null;
  leavesPlaced: number; instances: number;
  /** Stations the leaf plan counts before any cull; zero without a plan. */
  leavesPlanned: number;
  surfaceBounds: Bounds | null; foliageBounds: Bounds | null;
  /** Chunks the wood is written in; zero without a surface. */
  surfaceChunks: number;
  /** The longest way along the wood from its foot, in metres. */
  surfaceAlong: number;
  /** Where the tree's bark starts on its species' map, by its seed: a share of
   * a turn round the wood and metres along it, to be added to what `barkChart`
   * says, so that the trees of a species carry their marks apart. */
  barkPlace: [turn: number, rise: number];
  /** What the bark's and the leaf's maps are baked from (`TreeOutput.maps`). */
  maps: MapInputs;
  /** The box every packed leaf position is quantised against. */
  foliageReference: LeafReference | null;
  /** The box every packed floret position is quantised against; null where
   * the tree grew no flowers. */
  organReference: LeafReference | null;
  /** The box every packed prickle is quantised against; null where its bark bears none. */
  prickleReference: LeafReference | null;
  /** What the flowers' stalks are laid from; null where the tree grew none. */
  organStalks: Stalks | null;
  /** The grid a field request was read out to; null without one. */
  field: Grid | null;
  revision: number; timings: Timings;
  stages: Stages;
}
/** One chunk of the wood: at most 65,536 vertices, its indices local to it.
 * `positions` holds three f32 a vertex; `normals` two snorm16 a vertex, the
 * unit normal folded onto the octahedron (`decodeNormals` in `./wood`). */
export interface SurfaceChunk {
  positions: Float32Array; normals: Int16Array; indices: Uint16Array;
  /** The limb each vertex rides on, an index into `motion`'s poses; present
   * where the tree was built with `motion`. */
  limbIds?: Uint32Array;
  /** The share of the sky each vertex sees past the crown, 255 for all of it. */
  skyVisibility: Uint8Array;
  /** Two bytes a vertex, each a share out of 255: how far its bark has aged
   * to the family's mature bark, then how far it is still young shoot. */
  barkAges: Uint8Array;
  /** Where each vertex stands on the bark, four unorm16: the metres along the
   * wood from its foot over `range`, the turn round the limb, the square root
   * of the limb's radius over `range`, and `range` itself over 1024 m. */
  barkChart: Uint16Array;
}
/** One whole tree in groups of `error` metres. Draw it where `error` times
 * the pixels a metre spans there is under the size a group may have. */
export interface TreeStep {
  error: number;
  /** Whether it is one of the coarsest, for a tree a few pixels tall: some 80
   * to 300 triangles where it is 15 to 20. A game chooses by `error` alone and
   * needs this for nothing. */
  far?: boolean;
  /** The leaves, then from vertex `flowers` on the flowers. `keys` holds what
   * each vertex's colour varies by: the `leafKey` of the leaf it stands for,
   * or its flower's place in the list. A key is one of 1,024, so many leaves
   * share it: never look a leaf up by it. `coords` is the vertex's place on
   * that leaf, as `TreeOutput`'s own do.
   * Normals are four snorm8, the last the share of the sun that comes through
   * the leaf's group, met from behind; on wood it is 1. */
  foliage: { positions: Float32Array; normals: Int8Array; indices: Uint32Array; coords: Float32Array; keys: Uint32Array; skyVisibility: Uint8Array; flowers: number };
  /** The wood, its thinnest twigs gathered into fewer; `barkAges` is a
   * chunk's own, two unorm8 a vertex. */
  wood: { positions: Float32Array; normals: Int8Array; indices: Uint32Array; barkAges: Uint8Array; skyVisibility: Uint8Array };
}
/** One level of a leaf's or a flower's mesh: triangles over the same
 * vertices as its finest, no point of them farther than `error` metres from
 * where that one has it. */
export interface ElementLevel { indices: Uint32Array; error: number }
export interface TreeOutput {
  /** The wood in chunks, each drawn on its own with 16-bit indices. */
  surface?: { chunks: SurfaceChunk[]; bounds: Bounds | null };
  /** Three u32 words a leaf, decoded against `reference` by `./leaf`. The
   * sixteen-float form is never built here: twelve bytes are the storage.
   * `mask` cuts the mesh to the leaf's outline: null where the mesh is the
   * outline, as a plain blade's or a needle's is. `levels` holds the mesh
   * from coarse to fine; `indices` is the finest. A coarser one draws flat
   * blades for several round needles or leaflets, to be lit as round, and
   * `blades` says how each vertex's shows: 1 its upper side from anywhere, 2
   * its underside, 3 the side seen, and 0 where it is no such blade.
   * `limbIds` holds the limb each leaf rides on, the limb of the wood that
   * bears it, where the tree was built with `motion`; `skyVisibility` the
   * share of the sky each leaf sees past the crown, 255 for all of it. */
  foliage?: { positions: Float32Array; coords: Float32Array; indices: Uint32Array; levels?: ElementLevel[]; blades?: Uint8Array; leaves: Uint32Array; reference: LeafReference | null; mask: LeafMask | null; anatomy: FoliageAnatomy | null; bounds: Bounds | null; limbIds?: Uint32Array; skyVisibility: Uint8Array };
  /** The flowers, a second foliage beside the leaves: one flower mesh and
   * three Uint32 words a floret, decoded against `reference` by `./leaf`.
   * Present only where foliage was asked for and the tree flowers.
   * `coords` pairs each vertex with its place on the flower: x runs from a
   * petal's base to its tip, 2 marks a fruit's skin, -1 a floret's own stalk
   * with the cup that ends it and -2 the rachis, whose places `stalks`
   * describes and a shader lays: here their vertices stand together at the
   * flower's base. A rachis is a placement of its own, marked by the top bit
   * of its third word, that draws nothing else. Developing organs add one word per
   * placement. From low to high byte, normalized petal
   * scale, skin scale, ripeness and stalk emergence, each divided by 255.
   * Flowers that become cones add `hinges`, six floats a vertex, the foot its
   * scale turns about and the axis it turns round to shut, as long as the angle
   * (nought off a scale; `positions` have it open), and `scales`, two bytes a
   * placement: how large its scales are, and how far they stand open.
   * `limbIds` holds the limb nearest each floret's seat, where the tree was
   * built with `motion`. */
  organ?: { coords: Float32Array; development?: Uint32Array; hinges?: Float32Array; scales?: Uint8Array; positions: Float32Array; indices: Uint32Array; levels?: ElementLevel[]; leaves: Uint32Array; reference: LeafReference; limbIds?: Uint32Array; skyVisibility: Uint8Array; stalks: Stalks | null };
  /** The prickles on its bark, one mesh and three Uint32 words each as the
   * flowers have, decoded against `reference` by `./leaf`. Present only where
   * the surface was asked for and the bark bears some. `up` says how far up a
   * prickle each vertex stands, from 0 at the bark, whose colour it has there,
   * to 1 at its point, which is cork. `limbIds` holds the limb of the wood each
   * stands on, where the tree was built with `motion`, and `widths` how wide each
   * is along its own X, across the limb, as a share of its form. */
  prickles?: { positions: Float32Array; up: Float32Array; widths?: Float32Array; indices: Uint32Array; levels: ElementLevel[]; leaves: Uint32Array; reference: LeafReference; limbIds?: Uint32Array; skyVisibility: Uint8Array };
  /** Six f64 values per node: xyz, distal radius, proximal radius, base radius.
   * Three u32 values per node: parent (UINT32_MAX for root), branch, kind (0/1/2).
   * The roots lie outside the nodes, run after run: five f64 values a station
   * (xyz, half-height, half-width), and in `ends` one past each run's last. */
  structure?: { values: Float64Array; topology: Uint32Array; roots: { stations: Float64Array; ends: Uint32Array } };
  /** The field read out to the requested grid, as `telperion/field`'s
   * `growField` returns it: owned copies that outlive the build. */
  field?: FieldGrid;
  /** The tree's wind and contact solver, where `motion` was asked for. It
   * runs in the engine that built it and ends with that build. */
  motion?: TreeMotion;
  /** The tree's steps, coarsest first, where they were asked for, and the
   * mask that cuts their leaves (`foliage.mask`): null where their coarser
   * leaf meshes hardly reach past the outline. `leaf` is what their surface
   * shows from so far, missing from an output stored by 0.6.2. `twigs`, where the surface
   * was asked for too, is a step of all wood under `under` metres in radius
   * and nothing else, for a view from close by: beside it only the thicker
   * wood of `surface` need be drawn. */
  steps?: { levels: TreeStep[]; mask: LeafMask | null; leaf?: FarLeaf; twigs?: TreeStep & { under: number } };
  /** What `bakeMaps` draws the bark's maps from, and the leaf's where foliage
   * was asked for: the same for every specimen of a species at any age. */
  maps: MapInputs;
  diagnostics: Diagnostics;
}
// An address the core returns is an i32: one past 2 GiB of its memory
// reads negative, so each is read unsigned (`>>> 0`).
interface Exports extends WebAssembly.Exports {
  memory: WebAssembly.Memory;
  request_alloc(n: number): number; saved_alloc(n: number): number; request_ptr(): number;
  metadata_ptr(): number; metadata_len(): number; build(): number; open_saved(): number; release(): void;
  buffer_ptr(slot: number): number; buffer_len(slot: number): number;
  chunk_ptr(chunk: number, field: number): number; chunk_len(chunk: number, field: number): number;
  step_ptr(step: number, field: number): number; step_len(step: number, field: number): number;
  /** The request the machine refused, read after a trap: four u32 words,
   * failed, bytes asked, bytes live and the stage's tag. */
  refusal_ptr(): number; stage_name_ptr(tag: number): number; stage_name_len(tag: number): number;
  /** The motion of build `revision`: zero, or a refusal in the metadata. */
  motion_wind(revision: number, strength: number, degrees: number, gust: number): number;
  motion_contacts(revision: number): number; motion_advance(revision: number, seconds: number): number;
  /** Two maps from the f32 in the request buffer, read by `map_ptr`. */
  bake(edge: number): number; map_ptr(map: number): number; map_len(map: number): number;
  /** 1 at rest, 0 moving, 2 refused. */
  motion_settled(revision: number): number;
}
const IMPORTS = { env: { now: () => performance.now() } };
let compiled: WebAssembly.Module | undefined;
/** The module last compiled on this thread, which a worker need not load again. */
export const compiledCore = () => compiled;
export class TreeEngine {
  private exports: Exports | undefined;
  private readonly module: WebAssembly.Module;
  /** Instances this engine has replaced after a trap. */
  private restarts = 0;
  private get e(): Exports {
    if (!this.exports) throw Error("Tree engine is disposed");
    return this.exports;
  }
  get disposed(): boolean { return this.exports === undefined; }
  private constructor(module: WebAssembly.Module, instance: WebAssembly.Instance) {
    this.module = module;
    this.exports = instance.exports as Exports;
  }
  /** Drop the instance, allowing its linear memory to be reclaimed by the host. */
  dispose(): void { this.exports?.release(); this.exports = undefined; }
  /** The core from its bytes, a Response, or a Module compiled once and
   * shared between workers (`telperion/field`'s `compileField`). */
  static async create(source?: BufferSource | Response | WebAssembly.Module): Promise<TreeEngine> {
    if (source instanceof WebAssembly.Module) return new TreeEngine(source, await WebAssembly.instantiate(source, IMPORTS));
    // The literal names the file for a consumer's bundler; the library build
    // leaves it as it is (vite.config.ts) and ships the file beside this one.
    const input = source ?? await wasmSource(new URL("./telperion.wasm", import.meta.url));
    if (input instanceof Response && !input.ok) throw Error(`Tree core load failed: HTTP ${input.status}`);
    const bytes = input instanceof Response ? await input.arrayBuffer() : input;
    const { module, instance } = await WebAssembly.instantiate(bytes, IMPORTS);
    return new TreeEngine(compiled = module, instance);
  }
  private metadata(): unknown {
    const e = this.e;
    return JSON.parse(new TextDecoder().decode(new Uint8Array(e.memory.buffer, e.metadata_ptr() >>> 0, e.metadata_len())));
  }
  private check(code: number): void {
    if (code) throw Error(`Tree core: ${(this.metadata() as { error: string }).error}`);
  }
  /** The core with `bytes` in its request buffer. */
  private request(bytes: Uint8Array, alloc: "request_alloc" | "saved_alloc" = "request_alloc"): Exports {
    const e = this.e;
    this.check(e[alloc](bytes.length));
    new Uint8Array(e.memory.buffer, e.request_ptr() >>> 0, bytes.length).set(bytes);
    return e;
  }
  /** Releases native outputs; JS copies, fields among them, remain usable.
   * Wasm linear memory retains its high-water capacity for allocator reuse. */
  release(): void { this.e.release(); }
  get memoryBytes(): number { return this.e.memory.buffer.byteLength; }
  /** A saved tree as today's parameters, whole and ready to build. `saved` is
   * a family kept from an earlier release, or a Studio export or Library entry
   * that holds one. A parameter younger than the tree takes the value that
   * draws it as it was. A tree that cannot be opened is refused, by the
   * parameter that stopped it. */
  open(saved: unknown): Family {
    if (typeof saved !== "object" || saved === null) throw TypeError("A saved tree is an object of its parameters");
    const e = this.request(new TextEncoder().encode(JSON.stringify(saved, finite)), "saved_alloc");
    this.check(e.open_saved());
    return this.metadata() as Family;
  }
  /** The tree `family` describes, the outputs asked for. A preset is
   * built by passing its parameters (`presetById(id)` or a constant); a
   * preset's id is refused by name. A parameter left out is the default
   * tree's, so a saved tree goes through `open` first. */
  build(family: Family, outputs: Outputs): TreeOutput {
    try {
      return this.built(family, outputs);
    } catch (error) {
      throw this.trapped(error);
    }
  }
  /** Bakes the two maps `inputs` describe (`TreeOutput.maps`), `edge` texels a
   * side, a power of two, on the caller's thread: a second or two for a bark
   * at 512. `bakeMaps` runs it in a worker. */
  bake(inputs: readonly number[], edge: number): BakedMaps {
    try {
      // Wasm would take a fraction or an oversized number as another size.
      if (edge >>> 0 !== edge) throw Error(`A map's edge is a power of two from 4, not ${edge}`);
      const e = this.request(new Uint8Array(Float32Array.from(inputs).buffer));
      this.check(e.bake(edge));
      const map = (n: number) => new Uint8Array(e.memory.buffer, e.map_ptr(n) >>> 0, e.map_len(n)).slice();
      return { edge, maps: [map(0), map(1)] };
    } catch (error) {
      throw this.trapped(error);
    }
  }
  /** After a trap the instance is replaced, so the next request starts on a
   * clean core; a trap the core recorded as a request the machine refused
   * becomes that refusal by name, any other is rethrown as it is. */
  private trapped(error: unknown): unknown {
    if (!(error instanceof WebAssembly.RuntimeError) || !this.exports) return error;
    const refused = this.refusal();
    this.exports = new WebAssembly.Instance(this.module, IMPORTS).exports as Exports;
    this.restarts++;
    return refused ?? error;
  }
  /** The core's record of the request the machine refused, read through
   * exports that touch no engine state; none where it recorded none. */
  private refusal(): Error | undefined {
    const e = this.e;
    const [failed, asked, live, tag] = new Uint32Array(e.memory.buffer, e.refusal_ptr() >>> 0, 4);
    if (!failed) return undefined;
    const name = new TextDecoder().decode(new Uint8Array(e.memory.buffer, e.stage_name_ptr(tag) >>> 0, e.stage_name_len(tag)));
    const stage = name === "growth" ? `growth in year ${tag}` : name;
    return Error(`Tree core: the ${stage} needs ${asked} bytes and the machine did not give them (${live} bytes live)`);
  }
  private built(family: Family, outputs: Outputs): TreeOutput {
    const started = performance.now();
    const e = this.request(new TextEncoder().encode(`{"family":${wire(family)},"outputs":${JSON.stringify(outputs, finite)}}`));
    this.check(e.build());
    const transfer = performance.now();
    type Range = [first: number, end: number, error: number];
    const { steps, stepsCut, stepsLeaf, twigs, foliageLevels, organLevels, prickleLevels, ...rest } = this.metadata() as Diagnostics & { stepsCut?: boolean; stepsLeaf?: number[] | null; steps: { error: number; far: boolean; flowers: number }[]; twigs: { error: number; under: number } | null; foliageLevels: Range[]; organLevels: Range[]; prickleLevels: Range[] };
    const diagnostics: Diagnostics = rest;
    const f32 = (slot: number) => new Float32Array(e.memory.buffer, e.buffer_ptr(slot) >>> 0, e.buffer_len(slot)).slice();
    const u8 = (slot: number) => new Uint8Array(e.memory.buffer, e.buffer_ptr(slot) >>> 0, e.buffer_len(slot)).slice();
    const u32 = (slot: number) => new Uint32Array(e.memory.buffer, e.buffer_ptr(slot) >>> 0, e.buffer_len(slot)).slice();
    const f64 = (slot: number) => new Float64Array(e.memory.buffer, e.buffer_ptr(slot) >>> 0, e.buffer_len(slot)).slice();
    const levels = (slot: number, of: Range[]) => {
      const all = u32(slot);
      return of.map(([first, end, error]) => ({ indices: all.slice(first, end), error }));
    };
    const result: TreeOutput = { maps: diagnostics.maps, diagnostics };
    if (outputs.surface) result.surface = { chunks: this.chunks(diagnostics, outputs.motion), bounds: diagnostics.surfaceBounds };
    if (outputs.foliage) result.foliage = { positions: f32(3), coords: f32(15), indices: u32(4), levels: levels(42, foliageLevels), blades: u8(44), leaves: u32(5), reference: diagnostics.foliageReference, mask: this.mask(f32(15)), anatomy: diagnostics.foliageAnatomy, bounds: diagnostics.foliageBounds, skyVisibility: u8(40) };
    if (outputs.foliage && diagnostics.organReference) result.organ = { positions: f32(27), indices: u32(28), levels: levels(43, organLevels), leaves: u32(29), reference: diagnostics.organReference, coords: f32(35), skyVisibility: u8(41), stalks: diagnostics.organStalks };
    // Bytes are petal scale, skin scale, ripeness, stalk growth.
    if (result.organ && e.buffer_len(36)) result.organ.development = u32(36);
    if (result.organ && e.buffer_len(46)) Object.assign(result.organ, { hinges: f32(45), scales: u8(46) });
    if (outputs.surface && diagnostics.prickleReference) {
      const ladder = levels(49, prickleLevels);
      result.prickles = { positions: f32(47), up: f32(48), widths: f32(53), indices: ladder.at(-1)!.indices, levels: ladder, leaves: u32(50), reference: diagnostics.prickleReference, skyVisibility: u8(51) };
    }
    if (outputs.motion) {
      if (result.foliage) result.foliage.limbIds = u32(31);
      if (result.organ) result.organ.limbIds = u32(32);
      if (result.prickles) result.prickles.limbIds = u32(52);
      result.motion = new TreeMotion(this.moving(diagnostics.revision), f32(33), u32(34));
    }
    if (outputs.steps) result.steps = { levels: steps.map((s, k) => this.step(k, s)), mask: stepsCut === false ? null : this.mask(), ...(stepsLeaf && { leaf: farLeaf(stepsLeaf) }), ...(twigs && { twigs: { ...this.step(steps.length, twigs), under: twigs.under } }) };
    if (outputs.structure) result.structure = { values: f64(6), topology: u32(7), roots: { stations: f64(38), ends: u32(39) } };
    if (diagnostics.field) result.field = {
      ...structuredClone(diagnostics.field),
      answer: { flags: u8(8), woodRadius: f32(25), leaves: f32(19), limbs: u32(20), flowers: f32(30) },
    };
    diagnostics.timings.transferMs = performance.now() - transfer;
    diagnostics.timings.buildMs = performance.now() - started;
    return result;
  }
  /** The mask of the leaf last built, or null where nothing cuts it. Its
   * `coords` run along the blade, and across it from -1 to 1. */
  private mask(coords = new Float32Array()): LeafMask | null {
    const e = this.e, alpha = new Uint8Array(e.memory.buffer, e.buffer_ptr(37) >>> 0, e.buffer_len(37));
    if (!alpha.length) return null;
    const texels = new Uint8Array(4 * alpha.length).fill(255);
    alpha.forEach((a, i) => { texels[4 * i + 3] = a; });
    return { edge: Math.sqrt(alpha.length), texels, uv: coords.map((c, i) => i % 2 ? 0.5 + 0.5 * c : c) };
  }
  /** Step `k` copied out of the core. */
  private step(k: number, { error, far = false, flowers = 0 }: { error: number; far?: boolean; flowers?: number }): TreeStep {
    const e = this.e;
    const own = <T extends { slice(): T }>(type: new (b: ArrayBuffer, at: number, n: number) => T, field: number) =>
      new type(e.memory.buffer, e.step_ptr(k, field) >>> 0, e.step_len(k, field)).slice();
    const mesh = (at: number) => ({ positions: own(Float32Array, at), normals: own(Int8Array, at + 1), indices: own(Uint32Array, at + 2) });
    return {
      error,
      far,
      foliage: { ...mesh(0), coords: own(Float32Array, 3), keys: own(Uint32Array, 4), skyVisibility: own(Uint8Array, 5), flowers },
      wood: { ...mesh(6), barkAges: own(Uint8Array, 9), skyVisibility: own(Uint8Array, 10) },
    };
  }
  /** Each wood chunk copied out of the core, chunk by chunk, with the limb
   * of each vertex where the tree was built with motion. */
  private chunks({ surfaceChunks, surfaceAlong }: Diagnostics, motion?: boolean): SurfaceChunk[] {
    const e = this.e, range = Math.round(surfaceAlong / 1024 * 65535);
    const view = <T>(type: new (b: ArrayBuffer, at: number, n: number) => T, chunk: number, field: number) =>
      new type(e.memory.buffer, e.chunk_ptr(chunk, field) >>> 0, e.chunk_len(chunk, field));
    const chart = (coords: Uint16Array, girths: Uint16Array) => {
      const out = new Uint16Array(4 * girths.length);
      girths.forEach((girth, i) => {
        out[4 * i] = coords[2 * i];
        out[4 * i + 1] = coords[2 * i + 1];
        out[4 * i + 2] = girth;
        out[4 * i + 3] = range;
      });
      return out;
    };
    return Array.from({ length: surfaceChunks }, (_, k) => ({
      positions: view(Float32Array, k, 0).slice(),
      normals: view(Int16Array, k, 1).slice(),
      indices: view(Uint16Array, k, 2).slice(),
      skyVisibility: view(Uint8Array, k, 4).slice(),
      barkAges: view(Uint8Array, k, 5).slice(),
      barkChart: chart(view(Uint16Array, k, 6), view(Uint16Array, k, 7)),
      ...(motion ? { limbIds: view(Uint32Array, k, 3).slice() } : {}),
    }));
  }
  /** The motion of build `revision` as its handle drives it. The core
   * refuses a build it no longer holds; an instance replaced after a trap
   * counts its builds afresh, so the handle is held to its own instance, by
   * count and never by reference: a handle kept past `dispose` holds no
   * instance and none of its memory. */
  private moving(revision: number): MotionCore {
    const restarts = this.restarts;
    const live = () => {
      const e = this.e;
      if (this.restarts !== restarts) throw Error("Tree core: this tree's motion is gone: its engine restarted after a failed build");
      return e;
    };
    /** Refused where the core no longer holds the build, so what follows it
     * is this build's. */
    const settled = () => {
      const state = live().motion_settled(revision);
      if (state > 1) this.check(state);
      return state === 1;
    };
    return {
      wind: (strength, direction, gust) => this.check(live().motion_wind(revision, strength, direction, gust)),
      contacts: packed => {
        live();
        const e = this.request(new Uint8Array(packed.buffer, packed.byteOffset, packed.byteLength));
        this.check(e.motion_contacts(revision));
      },
      advance: seconds => this.check(live().motion_advance(revision, seconds)),
      settled,
      read: into => {
        settled();
        const e = live();
        into.set(new Float32Array(e.memory.buffer, e.buffer_ptr(33) >>> 0, e.buffer_len(33)));
      },
    };
  }
}
let shared: TreeEngine | undefined;
let loading: Promise<TreeEngine> | undefined;
/** Harness convenience; independent consumers can create their own TreeEngine. */
export async function initializeTreeCore(source?: BufferSource | Response): Promise<TreeEngine> {
  if (shared && !shared.disposed) return shared;
  if (shared?.disposed) { shared = undefined; loading = undefined; }
  loading ??= TreeEngine.create(source).then(engine => shared = engine).catch(error => { loading = undefined; throw error; });
  return loading;
}
export function treeCore(): TreeEngine {
  if (!shared) throw Error("Tree core is not initialized");
  return shared;
}
