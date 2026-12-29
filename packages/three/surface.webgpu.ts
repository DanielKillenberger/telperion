/* The bark and the leaves up close (`./bark`, `./leaf`) as nodes for
 * `WebGPURenderer`: the same generated functions over the same maps. What
 * they answer is worked out once, where Three.js asks for the normal, and
 * `./light.webgpu` reads the rest of it from there. */
import type { BufferGeometry, DirectionalLight, InstancedMesh, Light, Matrix4 } from "three";
import type * as TSL from "three/tsl";
import { drawable, type Bark } from "./bark";
import { BARK as BARK_GLSL } from "./bark-glsl.generated";
import { BARK as BARK_WGSL } from "./bark-wgsl.generated";
import type { Blade } from "./leaf";
import type { Surface } from "./surface";

// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Node = any;
interface Builder { geometry: BufferGeometry; object: InstancedMesh; material: object; lightsNode?: { getLights(): Light[] } }
/** What the light reads of a surface, each a node: how far it has turned to
 * its maps, its colour and roughness, the light met head on it mirrors, its
 * sheen, its thickness, and the shares of all light and of the sun's own that
 * its furrows leave it. */
export interface Close { shown: Node; colour: Node; rough: Node; mirror: Node; sheen: Node; thick: Node; open: Node; self: Node }

/** The first three columns of a placement, where they are attributes. */
export const COLUMNS = ["aSide", "aUp", "aFront"];

/** GLSL as Three.js's own reader takes it, which knows a square matrix by its
 * short name alone. */
export const readable = (glsl: string) => glsl.replaceAll("mat4x4", "mat4");

/** `tree_bark` as a callable node that takes its two maps before the rest. */
function barkFunction(t: Record<string, Node>, wgpu: boolean, { marks }: Bark): Node {
  const [entry, handed] = wgpu
    ? ["fn tree_bark(", "barkA:texture_2d<f32>,barkB:texture_2d<f32>,barkS:sampler,"] : ["mat4 tree_bark(", "sampler2D barkA,sampler2D barkB,"];
  // Three.js declares the maps and names a map's sampler after it.
  const source = wgpu ? (marks?.shader?.wgsl ?? BARK_WGSL).replace(/@group\(0\)\s*@binding\(\d\)\s*var bark_\w+:[^;]+;/g, "").replaceAll("bark_repeat", "bark_atlas_a_sampler")
    : readable(marks?.shader?.glsl ?? BARK_GLSL).replace(/uniform[^;]*sampler2D[^;]+;/g, "");
  // In GLSL a map is its own sampler, but Three.js 0.187 hands it over under a sampler's name.
  const own = wgpu ? "" : "#define bark_atlas_a_sampler bark_atlas_a\n#define bark_atlas_b_sampler bark_atlas_b\n", at = source.indexOf(entry);
  return (wgpu ? t.wgslFn : t.glslFn)(entry + handed + source.slice(at + entry.length), [(wgpu ? t.wgsl : t.glsl)(own + source.slice(0, at))]);
}

/** The columns of an instance's matrix, of whichever mesh is drawn: Three.js
 * draws the pieces of a cut tree by the nodes of the first. A cone has them
 * among its attributes (`develop` of `./fruit`), and so as few as it needs. */
export function placedColumns(t: Record<string, Node>, geometry: BufferGeometry): Node[] {
  if (geometry.hasAttribute(COLUMNS[0])) return [...COLUMNS.map(name => t.attribute(name, "vec4")), t.vec4(t.attribute("aOrigin", "vec4").xyz, 1)];
  const placed = t.referenceAttribute("instanceMatrix", "mat4");
  return [0, 1, 2, 3].map(column => placed.element(column));
}

/** Where the tree stands and its size, which its bark is measured from. */
function stand(t: Record<string, Node>, { geometry, object }: Builder): Node {
  const { modelWorldMatrix: world } = t;
  let turned = world.mul(t.vec4(1, 0, 0, 0)).xyz, foot = world.mul(t.vec4(0, 0, 0, 1)).xyz;
  if (object.isInstancedMesh) {
    const placed = placedColumns(t, geometry);
    turned = world.mul(t.vec4(placed[0].xyz, 0)).xyz;
    foot = world.mul(t.vec4(placed[3].xyz, 1)).xyz;
  }
  return t.varying(t.vec4(foot, turned.length()));
}

/** Sets `material`'s normal from its maps and returns what else they hold. */
export function closeNodes(
  tsl: typeof TSL, { bark, leaf }: { bark?: Bark & { rows: Matrix4[] }; leaf?: Blade },
  row: Record<string, Node>, kind: Node, draws: Node, hidden: Node, ask: (wgpu: boolean) => Record<string, Node>, front: Node, seen: (wgpu: boolean) => Node,
): { normalNode: Node; close: Close } {
  const t = tsl as unknown as Record<string, Node>;
  const held = (type: string, name: string): Node => t.property(type, name);
  const close: Close = {
    shown: held("float", "treeShown"), colour: held("vec3", "treeColour"), rough: held("float", "treeRough"), mirror: held("float", "treeMirror"),
    sheen: held("float", "treeSheen"), thick: held("float", "treeThick"), open: held("float", "treeOpen"), self: held("float", "treeSelf"),
  };
  const map = (surface: Surface, k: 0 | 1, name: string) => t.texture(surface.maps[k].value).setName(name).onRenderUpdate(() => surface.maps[k].value);
  const shown = (surface: Surface) => t.uniform(0).onRenderUpdate(() => surface.shown.value);
  const barkMaps = bark && [map(bark, 0, "bark_atlas_a"), map(bark, 1, "bark_atlas_b")], barkShown = bark && shown(bark);
  const barkRows = bark ? [...bark.rows, ...bark.marks ? [bark.marks.rows] : []].map(rows => t.uniform(rows)) : [];
  const leafMaps = leaf && [map(leaf, 0, "leaf_atlas_a"), map(leaf, 1, "leaf_atlas_b")], leafShown = leaf && shown(leaf);
  const asked = new Map<boolean, Node>();

  const normalNode = t.Fn((builder: Builder & { renderer: { backend: { isWebGPUBackend?: boolean } } }) => {
    const { geometry, material } = builder, wgpu = builder.renderer.backend.isWebGPUBackend === true;
    const own = seen(wgpu).toVar(), normal = own.toVar();
    close.shown.assign(0);
    close.colour.assign(t.vec3(0));
    close.rough.assign(1);
    close.mirror.assign(0.04);
    close.sheen.assign(row.treeTissue.w);
    close.thick.assign(row.treeTissue.x);
    close.open.assign(1);
    close.self.assign(1);
    if (barkMaps && drawable(bark) && geometry.hasAttribute("aBark")) {
      if (!asked.has(wgpu)) asked.set(wgpu, barkFunction(t, wgpu, bark));
      const at = t.attribute("aBark", "vec4"), range = at.w.mul(1024), start = t.uniform(bark.place), turn = at.y.add(start.x).mul(2 * Math.PI);
      const chart = t.varying(t.vec4(at.x.mul(range).add(start.y), turn.cos(), turn.sin(), at.z.mul(at.z).mul(range)));
      const tree = stand(t, builder), view = t.cameraViewMatrix;
      // A stem that fell off has its own (`./cutstems`).
      const foot = "stemRows" in material ? tree.xyz.add(t.modelWorldMatrix.mul(t.vec4(t.varyingProperty("vec3", "vStemWay"), 0)).xyz) : tree.xyz;
      const sun = builder.lightsNode?.getLights().find(l => (l as DirectionalLight).isDirectionalLight);
      const level = (v: Node) => t.vec4(v, 0).mul(view).xyz;
      t.If(barkShown.greaterThan(0).and(chart.w.greaterThan(0)).and(kind.lessThan(0.25)), () => {
        const drawn = asked.get(wgpu)(...barkMaps, ...wgpu ? [barkMaps[0]] : [], t.positionWorld.sub(foot).div(tree.w), chart, level(own),
          t.cameraPosition.sub(foot).div(tree.w), sun ? level(t.lightTargetDirection(sun)) : t.vec3(0), ...barkRows).toVar();
        close.shown.assign(barkShown);
        close.colour.assign(drawn.element(0).xyz.mul(t.materialColor.xyz));
        close.rough.assign(drawn.element(0).w);
        normal.assign(t.mix(own, view.mul(t.vec4(drawn.element(1).xyz, 0)).xyz, barkShown).normalize());
        close.open.assign(t.mix(1, drawn.element(1).w, barkShown));
        close.self.assign(t.mix(1, drawn.element(2).x, barkShown));
        close.mirror.assign(t.mix(0.04, drawn.element(2).y, barkShown));
      });
    }
    if (leafMaps) {
      const placed = geometry.hasAttribute("aAlong"), at = placed ? t.attribute("aAlong", "vec3").xy : t.vec2(0);
      const uv = t.vec2(at.x, at.y.mul(0.5).add(0.5)), read = (k: 0 | 1) => placed ? leafMaps[k].sample(uv) : leafMaps[k].sample(uv).level(16);
      t.If(leafShown.greaterThan(0).and(kind.greaterThan(0.75)), () => {
        const shape = read(0).toVar();
        const drawn = ask(wgpu).tree_leaf(front, at, shape, read(1), own, t.positionView, t.positionViewDirection,
          row.treeLeaf, row.treeLeafBack, draws, row.treeVariation, row.treeBlade, row.treeEdge, t.uniform(leaf!.margin), row.treeTissue.zw, hidden).toVar();
        close.shown.assign(leafShown);
        close.colour.assign(drawn.element(0).xyz.mul(t.materialColor.xyz));
        close.rough.assign(drawn.element(0).w);
        normal.assign(t.mix(own, drawn.element(1).xyz, leafShown).normalize());
        close.mirror.assign(t.mix(0.04, drawn.element(1).w.max(1e-4), leafShown));
        close.sheen.assign(t.mix(row.treeTissue.w, drawn.element(2).x, leafShown));
        close.thick.assign(t.mix(row.treeTissue.x, shape.w.div(shape.w.oneMinus().max(0.004)), leafShown));
      });
    }
    return normal;
  })();
  return { normalNode, close };
}
