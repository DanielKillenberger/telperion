/* A standing tree cut in place, and the piece that falls. A worker holds the
 * tree once more (`src/browser/cut.ts`) and says which triangles and leaves
 * fall. No vertex moves: the stump and the heaviest piece draw from the buffers
 * the tree has, by index lists of their own, and each other piece takes a copy of
 * the few vertices it has, so that it is one mesh of wood.
 *
 * What is new is added over what it stands for, which looks the same, a little
 * in every frame. Once all of it is there the old leaves in one frame. */
import { BufferAttribute, InstancedMesh, Mesh, type BufferGeometry, type Group, type InterleavedBufferAttribute, type Object3D } from "three";
import type { CutAnswer, CutFaces, CutHeld, CutMade, CutOptions, CutPlane, CutRegion, CutRequest, CutTool } from "telperion";
import { faceGeometries, faceMaterial, heard, SPECK, spoken, type Ends, type Skin } from "./cutface";
import { byRow, bytes, copied, dealt, filled, frame, free, like, numbered, parted, pieces, rows, some, spread, type Crown, type Part } from "./cutmesh";
import { DRAWN } from "./light.webgpu";
import { falling, still, take, type CutPiece, type Fall } from "./cutpiece";
import { Stems } from "./cutstems";

export type { CutOptions, CutPiece, CutPlane, CutRegion, CutTool };

/** What the adapter lets a cut have of its tree: the lists it frees by. */
export interface Standing { skin: Skin; tree: Group; parts: Mesh[]; meshes: Object3D[]; instanced: InstancedMesh[]; materials: { dispose(): void }[]; ready: Promise<void>; gone(): boolean }

/** Runs `work` to its end at once, for what it makes. */
function whole<T>(work: Generator<unknown, T>): T {
  for (;;) {
    const { done, value } = work.next();
    if (done) return value as T;
  }
}

const failed = (why: string) => Error(`Cutting a tree failed: ${why}`);
const RELEASED = "the tree held for it was released";

/** The cuts of one tree, one after another. */
export class Cutter {
  private worker?: Worker;
  private readonly waits: { done(answer: CutAnswer): void; failed(error: Error): void }[] = [];
  private held?: Promise<void>;
  private specks?: Mesh[];
  /** What the tree's cuts are drawn by, from the first time it was held. */
  private skin?: Skin;
  private turn: Promise<unknown> = Promise.resolve();
  /** The wood's meshes by the held tree's chunks; none where all of one fell. */
  private readonly wood: (Mesh | undefined)[];
  private readonly crowns: Crown[][];
  /** The faces of earlier cuts that still stand, and the limb each ends. */
  private faces: { mesh: Mesh; rows: readonly number[]; runs: readonly number[] }[] = [];
  /** The last cut's finer faces, once they are in place. */
  private finer: Promise<void> = Promise.resolve();
  /** What the tree was made of, and what was cut since: a tree held anew is cut the same. */
  private readonly whole: string;
  /** Whether it was drawn with leaves, with flowers and with prickles: a cut may take them all. */
  private readonly clad: boolean[];
  private readonly made: CutRequest[] = [];

  constructor(private readonly of: Standing) {
    this.wood = of.parts.filter(part => !(part instanceof InstancedMesh));
    this.crowns = ["foliage", "flowers", "prickles"].map(name => of.instanced.filter(mesh => mesh.name === name)
      .map(mesh => ({ mesh, held: numbered(mesh.count) })));
    // Some of a placement's rows are the tree output's own, which stays as it is.
    for (const { mesh } of this.crowns.flat()) for (const { from } of rows(mesh)) from.array = from.array.slice();
    this.clad = this.crowns.map(crown => crown.length > 0);
    this.whole = String([...this.wood.map(mesh => {
      const { index, attributes: { position: { array } } } = mesh!.geometry;
      let sum = 0;
      for (let k = 0; k < array.length; k++) sum += array[k];
      return [array.length / 3, index!.count, sum];
    }), ...this.crowns.map(([crown]) => crown?.mesh.count)]);
  }

  private ask(request?: CutRequest): Promise<CutAnswer> {
    return new Promise((done, refused) => {
      if (!this.worker) throw failed(RELEASED);
      if (request) this.worker.postMessage(request);
      this.waits.push({ done, failed: refused });
    });
  }
  private refuse(why: string): void {
    for (const wait of this.waits.splice(0)) wait.failed(failed(why));
  }

  /** Holds the tree in the worker, unless it is held already. */
  prepare(): Promise<void> {
    if (this.held) return this.held;
    const held = this.held = this.hold().catch(error => {
      // One let go of since has nothing left to release: a worker there now is another's.
      if (this.held === held) this.release();
      throw error;
    });
    return held;
  }
  private async hold(): Promise<void> {
    this.standing();
    const skin = this.skin ?? { ...this.of.skin, family: structuredClone(this.of.skin.family) };
    // The literal names the file for a consumer's bundler, as the core's Wasm is named.
    const worker = this.worker = new Worker(new URL("../../src/browser/cut.ts", import.meta.url), { type: "module" });
    worker.onmessage = ({ data }: MessageEvent<CutAnswer>) => {
      if ("error" in data) this.waits.shift()?.failed(failed(data.error));
      else this.waits.shift()?.done(data);
    };
    worker.onerror = ({ message }) => this.refuse(message || "its worker did not start");
    const told = this.ask({ hold: skin.family }), { tsl } = skin;
    const drawn = () => tsl ? DRAWN.get(this.wood.find(Boolean)!.material) : false;
    // A tree that was not drawn yet mostly is once the worker has grown it.
    const ready = (async () => {
      if (drawn() === undefined) await told;
      const wgpu = drawn();
      // A cone is drawn otherwise once its file is there.
      await Promise.all([this.of.ready.catch(() => {}), ...[true, false].map(one => wgpu === !one || spoken(skin, one))]);
      // Let go of meanwhile: what the tree is held by now is another's.
      if (this.worker !== worker) throw failed(RELEASED);
      this.readied(skin);
    })();
    const [answer] = await Promise.all([told, ready]);
    const { held } = answer as { held: CutHeld };
    // Its shape is compared, not its colours: the wood inside was not seen until now, and shows the family's as it is now.
    const placed = [held.leaves, held.flowers, held.prickles].map((count, k) => this.clad[k] ? count : undefined);
    if (String([...held.chunks, ...placed]) !== this.whole) throw failed("its family no longer grows this tree. Leave it as it was, or cut a copy of the tree built from what it is now");
    this.skin = skin;
    for (const cut of this.made) await (await this.told(cut)).fine;
  }
  /** What a cut brings is drawn by programs of its own, which take the longest
   * to make ready, and a driver waits with them for something to draw: from now
   * on there is a mesh without extent for each, until it was drawn once. */
  private readied(skin: Skin): void {
    if (this.specks || this.of.gone()) return;
    const wood = this.wood.find(Boolean)!, stems = new Stems(new Float32Array(3), skin.tsl), { material, own } = faceMaterial(SPECK, skin, 1);
    const [[, face]] = faceGeometries(SPECK, { colours: [[0, 0, 0]], limbs: skin.moving && [0] }, 1);
    const named = [
      like(new Mesh(face.clone(), material), wood),
      like(new Mesh(whole(filled([{ geometry: wood.geometry, count: 3, runs: Uint32Array.of(0, 3) }], true)), wood.material), wood),
      ...this.crowns.flatMap(([crown]) => {
        const mesh = crown && whole(copied(crown.mesh, new Uint32Array(1), () => 0));
        mesh?.geometry.setIndex([0, 0, 0]);
        return mesh ?? [];
      }),
    ];
    for (const mesh of named) stems.draw(mesh);
    this.specks = [like(new Mesh(face, material), wood), ...named];
    for (const mesh of this.specks) {
      mesh.name = "speck";
      mesh.frustumCulled = false;
      mesh.onAfterRender = () => { mesh.visible = false; };
    }
    this.gain(...this.specks);
    this.of.materials.push(...own, stems);
  }
  /** What the worker says to a cut; the finer faces, where it makes them, come after. */
  private async told(cut: CutRequest): Promise<{ made: CutMade | null; fine?: Promise<CutFaces> }> {
    const told = await this.ask(cut) as { made: CutMade | null; more: boolean };
    const fine = told.more ? this.ask().then(answer => (answer as { faces: CutFaces }).faces) : undefined;
    fine?.catch(() => {});
    return { made: told.made, fine };
  }
  /** Lets the held tree and its memory go. */
  release(): void {
    this.worker?.terminate();
    this.worker = this.held = undefined;
    this.refuse(RELEASED);
  }

  /** Refuses to go on with a tree that was disposed of meanwhile. */
  private standing(): void {
    if (this.of.gone()) throw failed("the tree was disposed of");
  }
  /** Spreads `work` over the frames, as long as the tree stands. */
  private async spread(work: Iterable<number>, since?: number): Promise<void> {
    const standing = this.standing.bind(this);
    await spread(function* () {
      for (const bytes of work) {
        yield bytes;
        standing();
      }
    }(), since);
    standing();
  }

  cut(asked: { region: CutRegion; tool: CutTool } & CutOptions): Promise<CutPiece[]> {
    const cut = this.turn.then(async () => {
      await Promise.all([this.prepare(), this.of.ready.catch(() => {})]);
      const { made, fine } = await this.told(asked);
      if (!made) return [];
      // A face changes its mesh for the finer one before anything parts it.
      await this.finer;
      this.standing();
      this.made.push(asked);
      const since = performance.now(), fall = falling(made, this.skin!), { pieces } = fall;
      this.of.tree.add(...pieces);
      const old = this.faces, refine = this.bare(made, fall);
      try {
        await this.spread(function* (this: Cutter) {
          yield* this.part(made, fall);
          this.drop(old, made, fall);
          yield 0;
          yield* this.shed(made, fall);
        }.call(this), since);
      } catch (error) {
        for (const piece of pieces) piece.dispose();
        throw error;
      }
      still(fall, this.of.skin);
      for (const piece of pieces) piece.fall(0);
      if (fine) {
        const ready = fine.then(refine);
        for (const piece of pieces) piece.ready = ready;
        // Nobody has to wait for it, and the next cut goes on either way.
        this.finer = ready.catch(() => {});
      }
      return pieces;
    });
    this.turn = cut.catch(() => {});
    return cut;
  }

  /** Adds meshes to the tree, which frees them. */
  private gain(...meshes: Mesh[]): void {
    const { tree, parts, meshes: children, instanced } = this.of;
    parts.push(...meshes);
    children.push(...meshes);
    instanced.push(...meshes.filter(mesh => mesh instanceof InstancedMesh));
    if (meshes.length) tree.add(...meshes);
  }
  /** Takes a mesh from the tree, for who frees it now. */
  private lose(mesh: Mesh): Mesh {
    const { tree, parts, meshes, instanced } = this.of;
    for (const list of [parts, meshes, instanced] as Object3D[][]) if (list.includes(mesh)) list.splice(list.indexOf(mesh), 1);
    tree.remove(mesh);
    return mesh;
  }

  /** Shows the faces on both sides, and returns what puts finer ones there. */
  private bare({ faces, seats, runs: ended }: CutMade, fall: Fall): (faces: CutFaces) => Promise<void> {
    const { materials } = this.of, skin = this.skin!, runs = ended.map(([run]) => run);
    const read = (name: string) => seats.map(([chunk, vertex]) => {
      const attribute = this.wood[chunk]!.geometry.getAttribute(name);
      return Array.from({ length: attribute.itemSize }, (_, c) => attribute.getComponent(vertex, c));
    });
    const ends: Ends = { colours: read("color"), limbs: skin.moving && read("aLimbId").flat() }, from = this.wood[seats[0][0]]!;
    const [stump, others] = ([1, -1] as const).map(side => {
      const { material, own } = faceMaterial(faces, skin, side);
      (side > 0 ? materials : fall.own).push(...own);
      return faceGeometries(faces, ends, side).map(([to, geometry]) => [to, Object.assign(like(new Mesh(geometry, material), from), { name: "cut", onBeforeRender: heard(skin) })] as const);
    });
    const [[, mesh]] = stump;
    this.gain(mesh);
    this.faces = [...this.faces, { mesh, rows: faces.rows, runs }];
    for (const [to, mesh] of others) take(fall, to, mesh);
    return finer => frame().then(() => this.spread(function* (this: Cutter) {
      if (this.of.parts.includes(mesh)) {
        const [[, geometry]] = faceGeometries(finer, ends, 1);
        mesh.geometry.dispose();
        yield bytes(mesh.geometry = geometry);
      }
      const made = new Map(faceGeometries(finer, ends, -1));
      let vertices = true;
      for (const [to, mesh] of others) {
        const face = made.get(to)!;
        if (!mesh.parent) {
          face.dispose();
          continue;
        }
        // A clone may draw it: it goes with the last piece.
        fall.own.push(mesh.geometry);
        mesh.geometry = face;
        yield vertices ? bytes(face) : face.index!.array.byteLength;
        vertices = false;
      }
    }.call(this)));
  }

  /** Gives the pieces the faces in `old` whose limbs' ends fall with them. */
  private drop(old: Cutter["faces"], { bared: fell, own }: CutMade, fall: Fall): void {
    const bared = new Map(fell);
    for (const face of old) {
      const { mesh, rows, runs } = face;
      if (!runs.some(run => bared.has(run))) continue;
      this.faces = this.faces.filter(one => one !== face);
      this.lose(mesh);
      const stems = new Map(rows.map((row, k) => [row, bared.get(runs[k]) ?? -1]));
      for (const [to, geometry] of byRow(mesh.geometry, new Map([...stems].map(([row, stem]) => [row, Math.min(stem, own)])))) {
        const part = like(new Mesh(geometry, mesh.material), mesh);
        if (to < 0) {
          const stays = (_: number, k: number) => !bared.has(runs[k]);
          this.gain(part);
          this.faces.push({ mesh: part, rows: rows.filter(stays), runs: runs.filter(stays) });
          continue;
        }
        take(fall, to, part);
        if (to < own) continue;
        // The stem each stands for now, in the rows it has for that (`stemmed`).
        const { data } = geometry.getAttribute("aStem") as InterleavedBufferAttribute, cut = geometry.getAttribute("aCut").array, names = new Uint32Array(data.array.buffer);
        for (const vertex of geometry.index!.array) names[2 * vertex + 1] = stems.get(cut[4 * vertex])! - own;
        data.needsUpdate = true;
      }
    }
  }

  /** Parts the wood. */
  private *part({ chunks, added, lots }: CutMade, fall: Fall): Iterable<number> {
    const { wood } = this, had = wood.slice(), old: Mesh[] = [], falls: [number, Mesh][] = [];
    const stay: Part[] = [], goes: Part[] = [];
    const from = wood.find(Boolean)!, made = (geometry: BufferGeometry, of: Mesh) => like(new Mesh(geometry, of.material), of);
    for (const [k, chunk] of chunks.entries()) {
      const mesh = wood[k]!;
      if (!chunk) continue;
      old.push(mesh);
      wood[k] = undefined;
      if (typeof chunk === "number") {
        falls.push([chunk - 1, mesh]);
        continue;
      }
      const { geometry } = mesh, { stays, falls: heaviest } = chunk;
      if (stays.index.length) this.gain(wood[k] = made(some(geometry, stays.index), mesh));
      stay.push({ geometry, count: stays.points.length / 4, points: stays.points });
      yield stays.index.byteLength;
      if (!heaviest) continue;
      if (heaviest.index.length) take(fall, 0, made(some(geometry, heaviest.index), mesh));
      goes.push({ geometry, count: heaviest.points.length / 4, points: heaviest.points });
      yield heaviest.index.byteLength;
    }
    // The held tree has the divided triangles that stay in chunks behind its others.
    for (const some of dealt(stay, added)) {
      const mesh = made(yield* filled(some), from);
      this.gain(mesh);
      wood.push(mesh);
      yield bytes(mesh.geometry);
    }
    for (const some of dealt(goes, pieces(goes.reduce((n, { count }) => n + count, 0)))) {
      const mesh = made(yield* filled(some), from);
      take(fall, 0, mesh);
      yield bytes(mesh.geometry);
    }
    for (const { piece, lot: { index, parts } } of lots) {
      const geometry = yield* filled(parts.map(part => ({ ...part, geometry: had[part.chunk]!.geometry })), !!fall.pieces[piece].twigs);
      geometry.setIndex(new BufferAttribute(index, 1));
      take(fall, piece, made(geometry, from));
      yield bytes(geometry);
    }
    for (const mesh of old) this.lose(mesh);
    for (const [stem, mesh] of falls) take(fall, stem, mesh);
    for (const mesh of old) if (!mesh.parent) free(mesh);
  }

  /** Gives the pieces the leaves, the flowers and the prickles that fall. */
  private *shed({ leaves, flowers, prickles, own }: CutMade, fall: Fall): Iterable<number> {
    for (const [kind, falls] of [leaves, flowers, prickles].entries()) {
      const stand: Crown[] = [];
      for (const crown of this.crowns[kind]) {
        const { mesh } = crown, way = (held: number) => held < falls.length ? Math.min(falls[held], own + 1) : 0, stem = (held: number) => falls[held] - 1 - own;
        const keeps = yield* parted(crown, way, fall.pieces.length + 1, fall.stems && stem, (part, way) => {
          if (way) return take(fall, way - 1, part.mesh);
          this.gain(part.mesh);
          stand.push(part);
        });
        if (keeps || !mesh.count) this.lose(mesh);
        else stand.push(crown);
        if (!mesh.count) free(mesh);
        else if (keeps) take(fall, keeps - 1, mesh);
      }
      this.crowns[kind] = stand;
    }
  }
}
