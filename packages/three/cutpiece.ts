/* What a cut hands over (`./cut`): a piece that falls as the game has it, or
 * all the stems too light to be one, which fall by themselves. */
import { Group, InstancedMesh, Mesh, Vector3, type Material } from "three";
import type { CutMade } from "telperion";
import { stilled } from "./bend";
import type { Skin } from "./cutface";
import { free } from "./cutmesh";
import { Stems } from "./cutstems";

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
    /** How many stems too light to be a piece it is, which `fall` lets fall each
     * by itself; none in a piece that is one stem. */
    readonly twigs = 0,
    private readonly ways: Float32Array = new Float32Array(), private readonly parts: Mesh[] = [], private readonly own: { dispose(): void }[] = [],
    /** Where they are. */
    private readonly stems?: Stems) {
    super();
  }
  /** Lets its `twigs` fall for so many seconds more, and says whether any still
   * does. A piece that is one stem falls as the game has it, not by this. */
  fall(seconds: number): boolean {
    const { ways, stems } = this, row = 7 * this.twigs, last = ways.length / row - 1;
    if (!stems) return false;
    this.seconds = Math.min(this.seconds + seconds, last / 30);
    this.springs?.(Math.min(this.seconds / SPRING, 1));
    // 31 / 30 * 30 is a little more than 31, past the last row there is.
    const now = Math.min(30 * this.seconds, last), at = Math.floor(now);
    stems.lay(ways, row * at, now - at);
    return this.seconds < last / 30;
  }
  /** Three.js clones through here. A clone is drawn with this piece's meshes,
   * falls by itself, and frees what was copied for it. The wind's bend is one for
   * both, and goes out with the first that falls. */
  copy(from: this, recursive?: boolean): this {
    super.copy(from, recursive);
    const meshes = from.children.filter(child => child instanceof Mesh), copies = this.children.filter(child => child instanceof Mesh);
    for (const [k, { customDepthMaterial, customDistanceMaterial, onBeforeRender }] of meshes.entries()) Object.assign(copies[k] ?? {}, { customDepthMaterial, customDistanceMaterial, onBeforeRender });
    this.own.push(...copies.filter(mesh => mesh instanceof InstancedMesh));
    const stems = from.stems?.twin(copies);
    if (stems) this.own.push(stems);
    return Object.assign(this, { weight: from.weight, centre: from.centre.clone(), twigs: from.twigs, ways: from.ways, seconds: from.seconds, ready: from.ready, springs: from.springs, stems });
  }
  dispose(): void {
    for (const own of this.own.splice(0)) own.dispose();
    for (const part of this.parts.splice(0)) {
      free(part);
      part.removeFromParent();
    }
    this.removeFromParent();
  }
}
/** What falls while it is made: the pieces, with the list each frees its meshes
 * by, what the pieces share, and where the lighter stems are. */
export interface Fall { pieces: CutPiece[]; parts: Mesh[][]; own: { dispose(): void }[]; stems?: Stems }
export function take({ pieces, parts, stems }: Fall, piece: number, mesh: Mesh): void {
  parts[piece].push(mesh);
  pieces[piece].add(mesh);
  // `WebGPURenderer` would build a program for each stem's name it draws by
  // the tree's own materials, and one more once `still` changes them.
  if (stems?.tsl && pieces[piece].twigs) stems.draw(mesh);
}
/** The pieces for what `made` says falls, empty yet. */
export function falling({ stems: all, own: heavy, pieces: bulks, ways }: CutMade, { tsl }: Skin): Fall {
  const own: Fall["own"] = [], parts: Mesh[][] = bulks.map(() => []);
  let left = bulks.length;
  // The last of them to go frees what they share.
  const shared = { dispose() { if (!--left) for (const one of own) one.dispose(); } };
  const light = all.slice(heavy), stems = light.length ? new Stems(Float32Array.from(light.flatMap(([, ...middle]) => middle)), tsl) : undefined;
  const pieces = bulks.map(([kg, ...middle], k) => k < heavy ? new CutPiece(kg, new Vector3(...middle), 0, undefined, parts[k], [shared])
    : new CutPiece(kg, new Vector3(...middle), light.length, ways, parts[k], [shared, stems!], stems));
  return { pieces, parts, own, stems };
}
/** Holds the pieces in the pose the tree has now, and draws the lighter stems
 * by where each is. */
export function still({ pieces, parts, own, stems }: Fall, { moving, tsl }: Skin): void {
  const light = stems ? parts.at(-1)! : [];
  // `WebGPURenderer` draws every tree at rest, and these materials' nodes with it.
  if (moving && !tsl) for (const meshes of [parts.flat().filter(mesh => !light.includes(mesh)), light]) {
    const held = stilled(moving);
    for (const mesh of meshes) {
      mesh.material = held.of(mesh.material as Material);
      mesh.customDepthMaterial = held.of(mesh.customDepthMaterial);
      mesh.customDistanceMaterial = held.of(mesh.customDistanceMaterial);
    }
    own.push(held);
    if (stems && meshes === light) pieces.at(-1)!.springs = held.springs;
  }
  if (!tsl) for (const mesh of light) stems!.draw(mesh);
}
