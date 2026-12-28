/* A standing tree cut in place, and the piece that falls. A worker holds the
 * tree once more (`src/browser/cut.ts`) and says which triangles and leaves
 * fall. No vertex moves: both parts draw from the buffers the tree has, by
 * index lists of their own, and only the triangles the cut goes through are new.
 *
 * What is new is added over what it stands for, which looks the same, a little
 * in every frame. Once all of it is there the old leaves in one frame. */
import { Group, InstancedMesh, Mesh, type Material, type Object3D } from "three";
import type { CutAnswer, CutFaces, CutHeld, CutMade, CutRegion, CutRequest, CutTool } from "telperion";
import { poseTexture } from "./bend";
import { faceGeometry, faceMesh, SPECK, stilled, type Ends, type Skin } from "./cutface";
import { bytes, BYTES, dealt, divided, like, moved, numbered, pieces, rows, some, spread, type Crown, type Points } from "./cutmesh";

export type { CutRegion, CutTool };

/** What the adapter lets a cut have of its tree: the lists it frees by. */
export interface Standing { skin: Skin; tree: Group; parts: Mesh[]; meshes: Object3D[]; instanced: InstancedMesh[]; materials: { dispose(): void }[]; ready: Promise<void>; gone(): boolean }

/** The wood and the leaves a cut took off a tree, standing where they stood, in
 * the tree's own space. It is drawn with the tree's materials, so the tree is
 * disposed of after it; `dispose()` frees what is its own. */
export class CutPiece extends Group {
  /** Settled once this cut shows its finest faces on both sides, which a break
   * has a moment later than the piece. It refuses where they will not come: the
   * tree was disposed of, or let go of by `releaseCut`, before they were made. */
  ready: Promise<void> = Promise.resolve();
  constructor(private readonly parts: Mesh[] = [], private readonly own: { dispose(): void }[] = []) { super(); }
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
/** A piece while it is made, with the lists it frees by. */
interface Fall { piece: CutPiece; parts: Mesh[]; own: { dispose(): void }[] }
const take = ({ piece, parts }: Fall, ...meshes: Mesh[]) => {
  parts.push(...meshes);
  for (const mesh of meshes) piece.add(mesh);
};
/** Holds a piece in the pose the tree has now. */
function still({ parts, own }: Fall, { moving, tsl }: Skin): void {
  // `WebGPURenderer` draws every tree at rest, and these materials' nodes with it.
  if (!moving || tsl) return;
  const poses = poseTexture((moving.telperionPoses.value.image.data as Float32Array).slice());
  const pose = { telperionPoses: { value: poses }, telperionMoving: { value: moving.telperionMoving.value } };
  const made = new Map<Material, Material>(), of = <M extends Material | undefined>(material: M): M => {
    if (material && !made.has(material)) made.set(material, stilled(material, pose));
    return material && made.get(material) as M;
  };
  for (const part of parts) {
    part.material = of(part.material as Material);
    part.customDepthMaterial = of(part.customDepthMaterial);
    part.customDistanceMaterial = of(part.customDistanceMaterial);
  }
  own.push(poses, ...made.values());
}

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
  /** Whether it was drawn with leaves, and with flowers: a cut may take them all. */
  private readonly clad: boolean[];
  private readonly made: CutRequest[] = [];

  constructor(private readonly of: Standing) {
    this.wood = of.parts.filter(part => !(part instanceof InstancedMesh));
    this.crowns = ["foliage", "flowers"].map(name => of.instanced.filter(mesh => mesh.name === name)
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
    return new Promise((done, failed) => {
      if (!this.worker) throw Error(`Cutting a tree failed: ${RELEASED}`);
      this.waits.push({ done, failed });
      if (request) this.worker.postMessage(request);
    });
  }
  private refuse(why: string): void {
    for (const wait of this.waits.splice(0)) wait.failed(Error(`Cutting a tree failed: ${why}`));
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
      if ("error" in data) this.waits.shift()?.failed(Error(`Cutting a tree failed: ${data.error}`));
      else this.waits.shift()?.done(data);
    };
    worker.onerror = ({ message }) => this.refuse(message || "its worker did not start");
    const { held } = await this.ask({ hold: skin.family }) as { held: CutHeld };
    // Its shape is compared, not its colours: the wood inside was not seen until now, and shows the family's as it is now.
    const placed = [held.leaves, held.flowers].map((count, k) => this.clad[k] ? count : undefined);
    if (String([...held.chunks, ...placed]) !== this.whole) throw Error("Cutting a tree failed: its family no longer grows this tree. Leave it as it was, or cut a copy of the tree built from what it is now");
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
    if (this.of.gone()) throw Error("Cutting a tree failed: the tree was disposed of");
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

  cut(region: CutRegion, tool: CutTool): Promise<CutPiece | null> {
    const cut = this.turn.then(async () => {
      await Promise.all([this.prepare(), this.of.ready.catch(() => {})]);
      const { made, fine } = await this.told({ region, tool });
      if (!made) return null;
      // A face changes its mesh for the finer one before anything parts it.
      await this.finer;
      this.standing();
      this.made.push({ region, tool });
      const parts: Mesh[] = [], own: Fall["own"] = [], fall: Fall = { piece: new CutPiece(parts, own), parts, own };
      this.of.tree.add(fall.piece);
      const old = this.faces, refine = this.bare(made, fall);
      try {
        await this.part(made, fall);
        this.drop(old, made.bared, fall);
        for (const [k, fallen] of [made.leaves, made.flowers].entries()) await this.shed(k, fallen, fall);
      } catch (error) {
        fall.piece.dispose();
        throw error;
      }
      still(fall, this.of.skin);
      if (fine) {
        fall.piece.ready = fine.then(refine);
        // Nobody has to wait for it, and the next cut goes on either way.
        this.finer = fall.piece.ready.catch(() => {});
      }
      return fall.piece;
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
  private bare({ faces, seats, runs }: CutMade, fall: Fall): (faces: CutFaces) => Promise<void> {
    const { materials } = this.of, skin = this.skin!;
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
    take(fall, other);
    return finer => this.spread(function* (this: Cutter) {
      for (const [part, side] of [[mesh, 1], [other, -1]] as const) {
        if (side > 0 ? !this.of.parts.includes(part) : !fall.parts.includes(part)) continue;
        part.geometry.dispose();
        part.geometry = faceGeometry(finer, ends, side);
        yield BYTES;
      }
    }.call(this));
  }

  /** Gives the piece the faces in `old` whose limbs' ends fall with it. */
  private drop(old: Cutter["faces"], bared: readonly number[], fall: Fall): void {
    for (const face of old) {
      const { mesh, rows, runs } = face, gone = new Set(rows.filter((_, k) => bared.includes(runs[k])));
      if (!gone.size) continue;
      this.faces = this.faces.filter(one => one !== face);
      if (gone.size < rows.length) {
        const { geometry } = mesh, index = geometry.index!.array, row = geometry.getAttribute("aCut").array, ways: [number[], number[]] = [[], []];
        for (const vertex of index) ways[gone.has(row[4 * vertex]) ? 1 : 0].push(vertex);
        const [stay, goes] = ways.map(way => like(new Mesh(some(geometry, Uint32Array.from(way)), mesh.material), mesh));
        this.gain(stay);
        const stays = (_: number, k: number) => !gone.has(rows[k]);
        this.faces.push({ mesh: stay, rows: rows.filter(stays), runs: runs.filter(stays) });
        take(fall, goes);
        this.lose(mesh).geometry.dispose();
      } else take(fall, this.lose(mesh));
    }
  }

  /** Parts the wood. */
  private async part({ chunks, added }: CutMade, fall: Fall): Promise<void> {
    const { wood } = this, old: Mesh[] = [], falls: Mesh[] = [], gain = this.gain.bind(this);
    const points = [0, 1].map(side => chunks.flatMap((chunk, k) => typeof chunk === "object" && chunk.divided[side].length
      ? [[wood[k]!.geometry, chunk.divided[side]] as Points] : []));
    const from = wood.find(Boolean)!;
    await this.spread(function* () {
      for (const [k, chunk] of chunks.entries()) {
        const mesh = wood[k]!;
        if (!chunk) continue;
        old.push(mesh);
        wood[k] = undefined;
        if (chunk === 1) {
          falls.push(mesh);
          continue;
        }
        const [stay, goes] = chunk.indices.map(index => index.length ? like(new Mesh(some(mesh.geometry, index), mesh.material), mesh) : undefined);
        if (stay) gain(wood[k] = stay);
        if (goes) take(fall, goes);
        yield chunk.indices[0].byteLength + chunk.indices[1].byteLength;
      }
      // The held tree has the divided triangles that stay in chunks behind its others.
      for (const some of dealt(points[0], added)) {
        const mesh = like(new Mesh(divided(some), from.material), from);
        gain(mesh);
        wood.push(mesh);
        yield bytes(mesh.geometry);
      }
      const all = points[1].reduce((n, [, of]) => n + of.length / 4, 0);
      for (const some of dealt(points[1], pieces(all))) {
        const mesh = like(new Mesh(divided(some), from.material), from);
        take(fall, mesh);
        yield bytes(mesh.geometry);
      }
    }());
    for (const mesh of old) this.lose(mesh);
    take(fall, ...falls);
    for (const mesh of old) if (!falls.includes(mesh)) mesh.geometry.dispose();
  }

  /** Gives the piece the leaves, or the flowers, that fall. Of each mesh the
   * larger part keeps it, and the smaller one moves out. */
  private async shed(kind: number, fallen: Uint32Array, fall: Fall): Promise<void> {
    const stand: Crown[] = [], falls = new Uint8Array((fallen.at(-1) ?? -1) + 1);
    for (const leaf of fallen) falls[leaf] = 1;
    for (const crown of this.crowns[kind]) {
      const { mesh, held } = crown, slots = [new Uint32Array(mesh.count), new Uint32Array(mesh.count)], counts = [0, 0];
      for (let slot = 0; slot < mesh.count; slot++) {
        const way = falls[held[slot]] ? 1 : 0;
        slots[way][counts[way]++] = slot;
      }
      const keeps = counts[1] <= counts[0];
      if (counts[1]) await this.spread(moved(crown, slots[+keeps].subarray(0, counts[+keeps]), part => {
        if (keeps) return take(fall, part.mesh);
        this.gain(part.mesh);
        stand.push(part);
      }));
      if (keeps) stand.push(crown);
      else take(fall, this.lose(mesh));
    }
    this.crowns[kind] = stand;
  }
}
