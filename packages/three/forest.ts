/* A forest of whole Telperion trees as one Three.js object. A few grown trees
 * are its models, and each placed tree is one of them somewhere: moved, turned
 * and evenly scaled. Every update draws each tree in view at the coarsest
 * detail that keeps two limits in pixels: how wide a group of leaves may be
 * (`buildThreeSteps`), and how far a leaf of its own mesh may stray
 * (`TreeOutput.foliage.levels`). All trees of a model share its data, so a
 * tree costs a matrix. A tree close by draws its own leaves in cells, each at
 * the detail its own distance asks for. */
import {
  Box3, type BufferAttribute, DynamicDrawUsage, Frustum, Group, InstancedBufferAttribute, InstancedMesh, Matrix4, Mesh, Sphere, Vector3,
  type BufferGeometry, type DirectionalLight, type Material, type OrthographicCamera, type PerspectiveCamera,
} from "three";
import type { Family, TreeOutput } from "telperion";
import { buildThreeSteps, buildThreeTree, type TelperionThreeTree, type ThreeTreeOptions, type ThreeTreeSteps } from "telperion/three";
import { cellsOf, letGo, type Cell } from "./cells";
import { limbsOf } from "./limbs";

/** One grown tree the forest repeats, built with `{ surface: "limbs",
 * foliage: true, steps: { finest: 0.07 } }`. A whole surface, `true`, draws
 * the same and takes more memory. A tree closer than its finest step draws its
 * own leaves and limbs, so a coarser `finest` is for a camera that stays
 * away. */
export interface ForestModel { output: TreeOutput; family: Family }

/** The two limits each quality stands for. */
const QUALITIES = {
  ultra: { group: 6, leaf: 1 },
  high: { group: 9, leaf: 1 },
  medium: { group: 12, leaf: 2 },
  low: { group: 16, leaf: 3 },
};
export type ForestQuality = keyof typeof QUALITIES;

export interface ForestOptions extends Pick<ThreeTreeOptions, "tsl" | "crownLight" | "maps"> {
  /** How fine the trees are drawn: a value for `group` and one for `leaf`;
   * "high" unless said. `ThreeForest.quality` changes it while the game runs. */
  quality?: ForestQuality;
  /** The most pixels a group of leaves may be wide in the middle of the
   * picture, in place of the quality's. It goes by the distance to the tree, so turning the
   * camera changes no tree, and perspective stretches it towards the corners. */
  group?: number;
  /** The most pixels a leaf may stray from its finest mesh, measured the same
   * way, in place of the quality's. */
  leaf?: number;
  /** A layer of the scene the forest may use for its shadows. It then draws
   * them from meshes in groups four times as wide, once the light's shadow camera sees
   * that layer: `sun.shadow.camera.layers.enable(layer)`. Without it every
   * tree casts the shadow of the mesh it is drawn with, a tree far away that of
   * a very coarse one. */
  shadowLayer?: number;
  /** How far outside the view, in metres, a tree still casts its shadow; 15
   * unless said. */
  shadowReach?: number;
}

/** A placed tree, to move or remove it by. */
export interface ForestTree { readonly model: number; readonly matrix: Matrix4 }
interface Placed extends ForestTree { scale: number; slot: number; ball: Sphere; back: Matrix4 }

/** What stands nearest is drawn first, so that the card shades little of what
 * it hides: a finer step before a coarser one, and a tree's own leaves first. */
const NEAREST = 100;

/** What a ray does at a mesh of the forest, whose triangles the page may no
 * longer hold: it passes. */
const pass = () => {};

/** Every tree drawn with one geometry, an instance each. */
class List {
  private mesh?: InstancedMesh;
  private room = 0;
  private matrices = new InstancedBufferAttribute(new Float32Array(0), 16);
  count = 0;
  constructor(
    private readonly forest: Group, private readonly geometry: BufferGeometry, private readonly material: Material,
    private readonly cast: boolean, private readonly turn: number, private readonly layer?: number,
  ) {}

  /** Draws one more tree here, of at most `most`. */
  add({ elements }: Matrix4, most: number): void {
    if (this.count === this.room) this.grow(most);
    (this.matrices.array as Float32Array).set(elements, 16 * this.count++);
  }

  /** Makes room for `most` trees at once: Three.js sizes a mesh's buffer for
   * good, and a new one in the middle of a walk costs a frame. */
  private grow(most: number): void {
    const held = this.matrices.array;
    this.dispose();
    this.room = Math.max(most, 2 * this.room);
    this.matrices = new InstancedBufferAttribute(new Float32Array(16 * this.room), 16).setUsage(DynamicDrawUsage) as InstancedBufferAttribute;
    this.matrices.array.set(held);
    const mesh = this.mesh = new InstancedMesh(this.geometry, this.material, 0);
    mesh.instanceMatrix = this.matrices;
    mesh.frustumCulled = false;
    mesh.castShadow = this.cast;
    mesh.renderOrder = this.turn;
    mesh.raycast = pass;
    mesh.receiveShadow = this.layer === undefined;
    if (this.layer !== undefined) mesh.layers.set(this.layer);
    this.forest.add(mesh);
  }

  show(): void {
    if (!this.mesh) return;
    this.mesh.count = this.count;
    this.mesh.visible = this.count > 0;
    if (!this.count) return;
    this.matrices.clearUpdateRanges();
    this.matrices.addUpdateRange(0, 16 * this.count);
    this.matrices.needsUpdate = true;
  }

  dispose(): void {
    this.mesh?.removeFromParent();
    this.mesh?.dispose();
    this.mesh = undefined;
  }
}

/** What the trees of one model share. */
interface Shared {
  tree: TelperionThreeTree;
  steps: ThreeTreeSteps;
  /** The coarsest step that casts a shadow: one made for a tree a few pixels
   * tall is too rough for the ground beside it. */
  shade: number;
  /** The tree's own limbs, all its thinner wood, and its leaves and its
   * flowers in cells. */
  limbs: Mesh[];
  twigs: BufferGeometry;
  cells: Cell[];
  box: Box3;
  lists: Map<string, List>;
  /** How many trees of the model stand in the forest. */
  trees: number;
}

/** Lets the page's copy of a mesh go once the card has it. `WebGPURenderer`
 * never says when that is, so under it the page keeps the copy. */
function handOver(geometry: BufferGeometry): void {
  geometry.computeBoundingBox();
  geometry.computeBoundingSphere();
  for (const a of [...Object.values(geometry.attributes) as BufferAttribute[], geometry.index!]) a.onUpload(() => letGo(a));
}

export class ThreeForest extends Group {
  private readonly models: Shared[];
  private readonly trees: Placed[] = [];
  private readonly view = new Frustum();
  /** What the sun's shadow map holds. */
  private lit?: Frustum;
  private readonly seen = new Matrix4();
  private readonly eye = new Vector3();
  private readonly at = new Vector3();
  private readonly ball = new Sphere();
  private chosen!: ForestQuality;
  private limits!: { group: number; leaf: number };
  /** Settles when every model wears its bark's and its leaves' maps. */
  readonly ready: Promise<void>;

  constructor(models: readonly ForestModel[], private readonly options: ForestOptions = {}) {
    super();
    this.quality = options.quality ?? "high";
    models.forEach(({ output }, k) => {
      if (!output.surface || !output.foliage || !output.steps?.twigs) throw Error(`Model ${k} of the forest lacks a part: build it with { surface: "limbs", foliage: true, steps: true }`);
    });
    this.models = models.map(({ output, family }) => {
      const { levels, twigs: near } = output.steps!, surface = { bounds: null, chunks: limbsOf(output.surface!.chunks, near!.under) };
      const tree = buildThreeTree({ ...output, surface }, family, options), steps = buildThreeSteps({ ...output, steps: { ...output.steps!, levels: [...levels, near!] } }, family, options);
      const parts = tree.children as Mesh[], limbs = parts.filter(part => !(part instanceof InstancedMesh)), twigs = steps.steps.pop()!.wood;
      twigs.computeBoundingBox();
      const box = new Box3().setFromObject(tree).union(twigs.boundingBox!);
      const cells = parts.filter(part => part instanceof InstancedMesh).flatMap(part => cellsOf(part, { foliage: output.foliage, prickles: output.prickles, flowers: output.organ }[part.name]!));
      for (const geometry of [...limbs.map(l => l.geometry), twigs, ...steps.steps.flatMap(s => [s.foliage, s.wood])]) handOver(geometry);
      return { tree, steps, shade: levels.filter(level => level.far).length, limbs, twigs, cells, box, lists: new Map(), trees: 0 };
    });
    this.ready = Promise.all(this.models.map(m => m.tree.ready)).then(() => {});
  }

  get quality(): ForestQuality { return this.chosen; }

  /** The next `update` draws at the new quality; nothing is made again. A
   * `group` or `leaf` the forest was made with stays. */
  set quality(name: ForestQuality) {
    if (!Object.hasOwn(QUALITIES, name)) throw Error(`The forest knows no quality "${name}", only ${Object.keys(QUALITIES).join(", ")}`);
    const { group, leaf } = QUALITIES[name];
    this.chosen = name;
    this.limits = { group: this.options.group ?? group, leaf: this.options.leaf ?? leaf };
  }

  /** Places a tree of model `model`; `matrix` must scale it evenly. */
  plant(model: number, matrix: Matrix4): ForestTree {
    if (!this.models[model]) throw Error(`The forest has ${this.models.length} models and no model ${model}`);
    const tree: Placed = { model, matrix: new Matrix4(), scale: 1, slot: this.trees.length, ball: new Sphere(), back: new Matrix4() };
    this.trees.push(tree);
    this.models[model].trees++;
    this.move(tree, matrix);
    return tree;
  }

  move(tree: ForestTree, matrix: Matrix4): void {
    const own = this.own(tree);
    own.matrix.copy(matrix);
    own.scale = matrix.getMaxScaleOnAxis();
    own.back.copy(matrix).invert();
    this.models[tree.model].box.getBoundingSphere(own.ball).applyMatrix4(matrix);
  }

  /** Takes a tree out. No other tree is rebuilt. */
  fell(tree: ForestTree): void {
    const own = this.own(tree), last = this.trees.pop()!;
    this.models[own.model].trees--;
    if (last === own) return void (own.slot = -1);
    this.trees[own.slot] = last;
    last.slot = own.slot;
    own.slot = -1;
  }

  private own(tree: ForestTree): Placed {
    const placed = tree as Placed;
    if (this.trees[placed.slot] !== placed) throw Error("The tree does not stand in this forest");
    return placed;
  }

  /** Chooses what is drawn for `camera`, whose picture is `height` pixels
   * high. Call it once a frame, before the frame is rendered. The forest
   * itself must stand unmoved in the scene. With `shadowLayer`, `sun` is the
   * light that casts its shadows: what its shadow map cannot hold is not drawn
   * into it. */
  update(camera: PerspectiveCamera | OrthographicCamera, height: number, sun?: DirectionalLight): void {
    const { shadowLayer, shadowReach = 15 } = this.options;
    camera.updateWorldMatrix(true, false);
    this.view.setFromProjectionMatrix(this.seen.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse), camera.coordinateSystem, camera.reversedDepth);
    this.eye.setFromMatrixPosition(camera.matrixWorld);
    if (sun) {
      sun.updateWorldMatrix(true, false);
      sun.target.updateWorldMatrix(true, false);
      sun.shadow.updateMatrices(sun);
    }
    this.lit = sun?.shadow.getFrustum();
    // Pixels a metre spans one metre away, or anywhere for a camera without perspective.
    const focal = camera.projectionMatrix.elements[5] * height / 2, deep = "isPerspectiveCamera" in camera;
    for (const { lists, cells } of this.models) {
      for (const list of lists.values()) list.count = 0;
      for (const cell of cells) cell.clear();
    }
    for (const tree of this.trees) {
      const inside = this.view.intersectsSphere(tree.ball), near = this.ball;
      if (!inside) {
        near.center.copy(tree.ball.center);
        near.radius = tree.ball.radius + shadowReach;
        if (!this.view.intersectsSphere(near)) continue;
      }
      const away = tree.scale * this.models[tree.model].box.distanceToPoint(this.at.copy(this.eye).applyMatrix4(tree.back));
      const metre = focal * tree.scale / (deep ? Math.max(camera.near, away) : 1);
      if (inside || shadowLayer === undefined) this.draw(tree, metre, deep ? focal * tree.scale : 0);
      if (shadowLayer !== undefined && (!this.lit || this.lit.intersectsSphere(tree.ball))) this.shade(tree, metre, shadowLayer);
    }
    for (const { lists } of this.models) for (const list of lists.values()) list.show();
  }

  /** The first step whose groups are at most `pixels` wide, or none. */
  private step(model: Shared, metre: number, pixels = this.limits.group): number {
    return model.steps.steps.findIndex(s => s.error * metre <= pixels);
  }

  private draw(tree: Placed, metre: number, focal: number): void {
    const model = this.models[tree.model], k = this.step(model, metre), { steps } = model.steps;
    if (k >= 0) {
      this.list(model, `wood ${k}`, -k, steps[k].wood, model.steps.wood).add(tree.matrix, model.trees);
      return this.list(model, `leaves ${k}`, -k, steps[k].foliage, model.steps.foliage).add(tree.matrix, model.trees);
    }
    model.limbs.forEach(({ geometry, material }, i) => this.list(model, `limbs ${i}`, -NEAREST, geometry, material as Material).add(tree.matrix, model.trees));
    this.list(model, "twigs", -NEAREST, model.twigs, model.steps.wood).add(tree.matrix, model.trees);
    for (const cell of model.cells) this.near(cell, tree, metre, focal);
  }

  /** Draws a cell of a tree, or its halves where one of them needs less
   * detail than the other. */
  private near(cell: Cell, tree: Placed, metre: number, focal: number): void {
    const { center, radius } = this.ball.copy(cell.ball).applyMatrix4(tree.matrix), { leaf } = this.limits, { shadowLayer, shadowReach = 15 } = this.options;
    // The mesh that is seen casts the shadow too, so it is drawn as far out as a shadow may fall in view.
    if (shadowLayer === undefined) this.ball.radius += shadowReach;
    if (!this.view.intersectsSphere(this.ball)) return;
    const away = center.distanceTo(this.eye), stray = (metres: number) => leaf * (focal ? Math.max(0.1, metres) / focal : 1 / metre);
    const halves = cell.halves(stray(away - radius), stray(away + radius));
    if (halves.length) return halves.forEach(part => this.near(part, tree, metre, focal));
    const mesh = cell.drawn(stray(away - radius), tree.matrix);
    if (mesh.parent) return;
    mesh.receiveShadow = true;
    mesh.renderOrder = -NEAREST;
    mesh.raycast = pass;
    mesh.castShadow = shadowLayer === undefined;
    this.add(mesh);
  }

  /** In groups four times as wide as the tree is drawn in, for the sun alone. */
  private shade(tree: Placed, metre: number, layer: number): void {
    const model = this.models[tree.model], { steps, foliage, wood } = model.steps, k = this.step(model, metre, 4 * this.limits.group);
    const s = k < 0 ? steps.length - 1 : Math.max(k, model.shade);
    this.list(model, `shade of leaves ${s}`, 0, steps[s].foliage, foliage, layer).add(tree.matrix, model.trees);
    this.list(model, `shade of wood ${s}`, 0, steps[s].wood, wood, layer).add(tree.matrix, model.trees);
  }

  private list(model: Shared, name: string, turn: number, geometry: BufferGeometry, material: Material, layer?: number): List {
    let list = model.lists.get(name);
    if (!list) model.lists.set(name, list = new List(this, geometry, material, layer !== undefined || this.options.shadowLayer === undefined, turn, layer));
    return list;
  }

  /** Frees everything the forest made. */
  dispose(): void {
    for (const { tree, steps, lists, cells } of this.models) {
      for (const list of lists.values()) list.dispose();
      for (const cell of cells) cell.dispose();
      lists.clear();
      tree.dispose();
      steps.dispose();
    }
    this.trees.length = 0;
  }
}
