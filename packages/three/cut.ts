/* A standing tree cut in place, and the piece that falls. A worker holds the
 * tree once more (`src/browser/cut.ts`) and says which triangles and leaves
 * fall. No vertex moves: both parts draw from the buffers the tree has, by
 * index lists of their own, and only the triangles the cut goes through are new.
 *
 * What is new is added over what it stands for, which looks the same, a little
 * in every frame. Once all of it is there the old leaves in one frame. */
import { Group, InstancedMesh, Mesh, Quaternion, Vector3, type BufferGeometry, type Material, type Object3D } from "three";
import type { CutAnswer, CutFaces, CutHeld, CutMade, CutOptions, CutPlane, CutRegion, CutRequest, CutTool } from "telperion";
import { stilled } from "./bend";
import { faceGeometry, faceMesh, SPECK, type Ends, type Skin } from "./cutface";
import { byRow, bytes, BYTES, dealt, divided, like, moved, numbered, pieces, rows, some, spread, type Crown, type Points } from "./cutmesh";

export type { CutOptions, CutPlane, CutRegion, CutTool };

/** What the adapter lets a cut have of its tree: the lists it frees by. */
export interface Standing { skin: Skin; tree: Group; parts: Mesh[]; meshes: Object3D[]; instanced: InstancedMesh[]; materials: { dispose(): void }[]; ready: Promise<void>; gone(): boolean }

/** Seconds a twig takes to spring back from the wind once it falls. The ground
 * it comes to lie on is told for a twig at rest. */
const SPRING = 0.3;

/** Wood and leaves a cut took off a tree and that still hold together, or all
 * the stems too light to be a piece, standing where they stood, in the tree's own
 * space. It is drawn with the tree's materials, so the tree is disposed of
 * after it; `dispose()` frees what is its own. */
export class CutPiece extends Group {
  /** Settled once this cut shows its finest faces on both sides, which a break
   * has a moment later than the piece. It refuses where they will not come: the
   * tree was disposed of, or let go of by `releaseCut`, before they were made. */
  ready: Promise<void> = Promise.resolve();
  private seconds = 0;
  /** Lets the wind's bend out of its twigs, by the share of the way to rest. */
  springs?: (share: number) => void;
  constructor(
    /** What its green wood weighs, in kilograms, and the middle of that. */
    readonly weight = 0, readonly centre = new Vector3(),
    /** The stems too light to be a piece, each by itself; none in a piece that is
     * one stem. */
    readonly twigs: readonly Group[] = [],
    private readonly ways: Float32Array = new Float32Array(), private readonly parts: Mesh[] = [], private readonly own: { dispose(): void }[] = []) {
    super();
    if (twigs.length) this.add(...twigs);
  }
  /** Lets its `twigs` fall for so many seconds more, and says whether any still
   * does. A piece that is one stem falls as the game has it, not by this. */
  fall(seconds: number): boolean {
    const { twigs, ways } = this, row = 7 * twigs.length, last = ways.length / row - 1;
    if (!row) return false;
    this.seconds = Math.min(this.seconds + seconds, last / 30);
    this.springs?.(Math.min(this.seconds / SPRING, 1));
    const at = Math.min(Math.floor(30 * this.seconds), last - 1), share = 30 * this.seconds - at;
    twigs.forEach((twig, k) => {
      const from = row * at + 7 * k, to = from + row;
      twig.position.fromArray(ways, from).lerp(new Vector3().fromArray(ways, to), share);
      twig.quaternion.fromArray(ways, from + 3).slerp(new Quaternion().fromArray(ways, to + 3), share);
    });
    return this.seconds < last / 30;
  }
  /** Three.js clones through here. A clone is drawn with this piece's meshes and
   * materials, falls by itself, and frees the instance buffers copied for it. The
   * wind's bend is one for both, and goes out with the first that falls. */
  copy(from: this, recursive?: boolean): this {
    super.copy(from, recursive);
    this.traverse(mesh => { if (mesh instanceof InstancedMesh) this.own.push(mesh); });
    return Object.assign(this, { weight: from.weight, centre: from.centre.clone(), ways: from.ways, seconds: from.seconds, ready: from.ready, springs: from.springs, twigs: from.twigs.map(twig => this.children[from.children.indexOf(twig)] ?? new Group()) });
  }
  dispose(): void {
    for (const own of this.own.splice(0)) own.dispose();
    for (const part of this.parts.splice(0)) {
      part.geometry.dispose();
      if (part instanceof InstancedMesh) part.dispose();
      part.removeFromParent();
    }
    this.removeFromParent();
  }
}
/** What falls while it is made: the pieces, with the list each frees its meshes
 * by, the group each stem's meshes are in, and what the pieces share. */
interface Fall { pieces: CutPiece[]; parts: Mesh[][]; groups: Group[]; own: { dispose(): void }[] }
const take = ({ groups, parts }: Fall, stem: number, ...meshes: Mesh[]) => {
  parts[Math.min(stem, parts.length - 1)].push(...meshes);
  for (const mesh of meshes) groups[stem].add(mesh);
};
/** The pieces for what `made` says falls, empty yet. */
function falling({ stems, own: heavy, pieces: all, ways }: CutMade): Fall {
  const own: Fall["own"] = [], parts: Mesh[][] = [], groups: Group[] = [], pieces: CutPiece[] = [];
  let left = 0;
  // The last of them to go frees what they share.
  const shared = { dispose() { if (!--left) for (const one of own) one.dispose(); } };
  for (const [k, [kg, ...middle]] of all.entries()) {
    left++;
    parts.push([]);
    const piece = new CutPiece(kg, new Vector3(...middle), k < heavy ? [] : stems.slice(heavy).map(() => new Group()), ways, parts[k], [shared]);
    pieces.push(piece);
    if (k < heavy) groups.push(piece);
    else groups.push(...piece.twigs);
  }
  return { pieces, parts, groups, own };
}
/** Holds the pieces in the pose the tree has now. */
function still({ pieces, parts, own }: Fall, { moving, tsl }: Skin): void {
  // `WebGPURenderer` draws every tree at rest, and these materials' nodes with it.
  if (!moving || tsl) return;
  const hold = (parts: Mesh[]) => {
    const held = stilled(moving);
    for (const part of parts) {
      part.material = held.of(part.material as Material);
      part.customDepthMaterial = held.of(part.customDepthMaterial);
      part.customDistanceMaterial = held.of(part.customDistanceMaterial);
    }
    own.push(held);
    return held.springs;
  };
  const light = pieces.findIndex(piece => piece.twigs.length);
  if (light >= 0) pieces[light].springs = hold(parts[light]);
  hold(parts.filter((_, k) => k !== light).flat());
}

const failed = (why: string) => Error(`Cutting a tree failed: ${why}`);
const RELEASED = "the tree held for it was released";

/** The cuts of one tree, one after another. */
export class Cutter {
  private worker?: Worker;
  private readonly waits: { done(answer: CutAnswer): void; failed(error: Error): void }[] = [];
  private held?: Promise<void>;
  private speck?: Mesh;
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
    // The faces' program takes the longest to make ready, and a driver waits with
    // it for something to draw: a face without extent is there from now on.
    if (!this.speck) {
      const { mesh, own } = faceMesh(SPECK, { colours: [[0, 0, 0]], limbs: [0] }, skin, 1);
      mesh.frustumCulled = false;
      this.gain(this.speck = mesh);
      this.of.materials.push(...own);
    }
    // The literal names the file for a consumer's bundler, as the core's Wasm is named.
    const worker = this.worker = new Worker(new URL("../../src/browser/cut.ts", import.meta.url), { type: "module" });
    worker.onmessage = ({ data }: MessageEvent<CutAnswer>) => {
      if ("error" in data) this.waits.shift()?.failed(failed(data.error));
      else this.waits.shift()?.done(data);
    };
    worker.onerror = ({ message }) => this.refuse(message || "its worker did not start");
    const { held } = await this.ask({ hold: skin.family }) as { held: CutHeld };
    // Its shape is compared, not its colours: the wood inside was not seen until now, and shows the family's as it is now.
    const placed = [held.leaves, held.flowers, held.prickles].map((count, k) => this.clad[k] ? count : undefined);
    if (String([...held.chunks, ...placed]) !== this.whole) throw failed("its family no longer grows this tree. Leave it as it was, or cut a copy of the tree built from what it is now");
    this.skin = skin;
    for (const cut of this.made) await (await this.told(cut)).fine;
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
  private async spread(work: Iterable<number>): Promise<void> {
    const standing = this.standing.bind(this);
    await spread(function* () {
      for (const bytes of work) {
        yield bytes;
        standing();
      }
    }());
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
      const fall = falling(made), { pieces } = fall;
      this.of.tree.add(...pieces);
      const old = this.faces, refine = this.bare(made, fall);
      try {
        await this.part(made, fall);
        this.drop(old, new Map(made.bared), fall);
        await this.spread(this.shed(made, fall));
      } catch (error) {
        for (const piece of pieces) piece.dispose();
        throw error;
      }
      still(fall, this.of.skin);
      // A twig turns about its own middle.
      for (const piece of pieces) {
        for (const [k, twig] of piece.twigs.entries()) for (const mesh of twig.children) mesh.position.fromArray(made.stems[made.own + k], 1).negate();
        piece.fall(0);
      }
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
    const ends: Ends = { colours: read("color"), limbs: skin.moving && read("aLimbId").flat() };
    const from = this.wood[seats[0][0]]!, [mesh, other] = ([1, -1] as const).map(side => {
      const { mesh, own } = faceMesh(faces, ends, skin, side);
      (side > 0 ? materials : fall.own).push(...own);
      return Object.assign(like(mesh, from), { name: "cut" });
    });
    this.gain(mesh);
    this.faces = [...this.faces, { mesh, rows: faces.rows, runs }];
    const split = (geometry: BufferGeometry, rows: readonly number[]) => byRow(geometry, new Map(rows.map((row, k) => [row, ended[k][1]])));
    const others = split(other.geometry, faces.rows).map(([stem, geometry]) => {
      const mesh = like(new Mesh(geometry, other.material), other);
      take(fall, stem, mesh);
      return [stem, mesh] as const;
    });
    return finer => this.spread(function* (this: Cutter) {
      if (this.of.parts.includes(mesh)) {
        mesh.geometry.dispose();
        mesh.geometry = faceGeometry(finer, ends, 1);
        yield BYTES;
      }
      const made = new Map(split(faceGeometry(finer, ends, -1), finer.rows));
      for (const [stem, mesh] of others) {
        const face = made.get(stem)!;
        if (mesh.parent) {
          // A clone may draw it: it goes with the last piece.
          fall.own.push(mesh.geometry);
          mesh.geometry = face;
        } else face.dispose();
        yield BYTES;
      }
    }.call(this));
  }

  /** Gives the pieces the faces in `old` whose limbs' ends fall with them. */
  private drop(old: Cutter["faces"], bared: ReadonlyMap<number, number>, fall: Fall): void {
    for (const face of old) {
      const { mesh, rows, runs } = face;
      if (!runs.some(run => bared.has(run))) continue;
      this.faces = this.faces.filter(one => one !== face);
      this.lose(mesh);
      for (const [stem, geometry] of byRow(mesh.geometry, new Map(rows.map((row, k) => [row, bared.get(runs[k]) ?? -1])))) {
        const part = like(new Mesh(geometry, mesh.material), mesh);
        if (stem < 0) {
          const stays = (_: number, k: number) => !bared.has(runs[k]);
          this.gain(part);
          this.faces.push({ mesh: part, rows: rows.filter(stays), runs: runs.filter(stays) });
        } else take(fall, stem, part);
      }
    }
  }

  /** Parts the wood. */
  private async part({ chunks, added, stems }: CutMade, fall: Fall): Promise<void> {
    const { wood } = this, old: Mesh[] = [], falls: [number, Mesh][] = [], gain = this.gain.bind(this);
    const stay: Points[] = [], goes: Points[][] = stems.map(() => []);
    const from = wood.find(Boolean)!, made = (geometry: BufferGeometry, of: Mesh) => like(new Mesh(geometry, of.material), of);
    await this.spread(function* () {
      for (const [k, chunk] of chunks.entries()) {
        const mesh = wood[k]!;
        if (!chunk) continue;
        old.push(mesh);
        wood[k] = undefined;
        if (typeof chunk === "number") {
          falls.push([chunk - 1, mesh]);
          continue;
        }
        const { geometry } = mesh, { index, points } = chunk.stays;
        if (index.length) gain(wood[k] = made(some(geometry, index), mesh));
        stay.push([geometry, points]);
        yield index.byteLength;
        for (const { stem, index, points } of chunk.falls) {
          if (index.length) take(fall, stem, made(some(geometry, index), mesh));
          goes[stem].push([geometry, points]);
          yield index.byteLength;
        }
      }
      // The held tree has the divided triangles that stay in chunks behind its others.
      for (const some of dealt(stay, added)) {
        const mesh = made(divided(some), from);
        gain(mesh);
        wood.push(mesh);
        yield bytes(mesh.geometry);
      }
      for (const [stem, points] of goes.entries()) for (const some of dealt(points, pieces(points.reduce((n, [, of]) => n + of.length / 4, 0)))) {
        const mesh = made(divided(some), from);
        take(fall, stem, mesh);
        yield bytes(mesh.geometry);
      }
    }());
    for (const mesh of old) this.lose(mesh);
    for (const [stem, mesh] of falls) take(fall, stem, mesh);
    for (const mesh of old) if (!mesh.parent) mesh.geometry.dispose();
  }

  /** Gives the pieces the leaves, the flowers and the prickles that fall. Of each mesh the
   * largest part keeps it, and the others move out. */
  private *shed({ leaves, flowers, prickles }: CutMade, fall: Fall): Iterable<number> {
    for (const [kind, falls] of [leaves, flowers, prickles].entries()) {
      const stand: Crown[] = [];
      for (const crown of this.crowns[kind]) {
        const { mesh, held } = crown, goes = (slot: number) => falls[held[slot]] ?? 0, counts = new Uint32Array(fall.groups.length + 1);
        for (const slot of numbered(mesh.count)) counts[goes(slot)]++;
        const keeps = counts.indexOf(Math.max(...counts));
        for (const [way, count] of counts.entries()) if (count && way !== keeps) yield* moved(crown, numbered(mesh.count).filter(slot => goes(slot) === way), part => {
          if (way) return take(fall, way - 1, part.mesh);
          this.gain(part.mesh);
          stand.push(part);
        });
        if (keeps) take(fall, keeps - 1, this.lose(mesh) as Mesh);
        else stand.push(crown);
      }
      this.crowns[kind] = stand;
    }
  }
}
