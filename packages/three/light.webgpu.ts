/* The crown's light (`./light`) under `WebGPURenderer`, whose materials are
 * node graphs: the same functions, in WGSL, or in GLSL where the renderer
 * falls back to WebGL 2, asked from inside Three.js's own lighting model.
 *
 * `WebGPURenderer` copies a standard material's own properties onto the node
 * material it draws with, `setupLightingModel` among them, so nothing here
 * imports `three/webgpu`; the caller hands over the `three/tsl` it uses. */
import { Color, Vector3, type AmbientLight, type BufferGeometry, type DirectionalLight, type HemisphereLight, type Light, type LightProbe, type MeshStandardMaterial, type Texture } from "three";
import type * as TSL from "three/tsl";
import { LIGHT_GLSL, LIGHT_WGSL } from "./light.generated";
import type { LightRows } from "./light";

type Tsl = typeof TSL;
/** A node of the graph. Three.js's own types name each kind of expression;
 * here only the calls between them matter. */
// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Node = any;
interface Builder { geometry: BufferGeometry; renderer: { backend: { isWebGPUBackend?: boolean } }; lightsNode: { getLights(): Light[] }; environmentNode?: Node; material: { envNode?: Node }; context: Record<string, Node> }
interface LightingModel { start(b: Builder): void; direct(input: Record<string, Node>, b: Builder): void; indirect(b: Builder): void }

/** The generated functions as callable nodes, the shared ones included. */
function functions(tsl: Tsl, wgpu: boolean): Record<string, Node> {
  const parts = wgpu ? LIGHT_WGSL.split(/^(?=fn )/m) : LIGHT_GLSL.split(/^(?=(?!return)\w+ \w+\()/m);
  const asked = /^(?:fn|\w+) (tree_(?:back|tissue|through|ambient|reflected))\(/;
  const shared = parts.filter(part => !asked.test(part)).join("");
  const include = [(wgpu ? tsl.wgsl : tsl.glsl)(shared)];
  return Object.fromEntries(parts.flatMap(part => {
    const name = asked.exec(part)?.[1];
    return name ? [[name, (wgpu ? tsl.wgslFn : tsl.glslFn)(part, include)]] : [];
  }));
}

/** The scene's lights on a level face: turned to the sky, to the ground,
 * and the sun's alone. Read each frame from the lights themselves. */
function level(tsl: Tsl, lights: Light[]) {
  const above = new Color(), below = new Color(), sun = new Color(), own = new Color(), ground = new Color(), from = new Vector3(), to = new Vector3();
  const read = () => {
    for (const sum of [above, below, sun]) sum.setRGB(0, 0, 0);
    for (const light of lights) {
      const { isAmbientLight, isHemisphereLight, isDirectionalLight, isLightProbe, groundColor, target, sh } = light as AmbientLight & HemisphereLight & DirectionalLight & LightProbe;
      own.copy(light.color).multiplyScalar(light.intensity);
      from.setFromMatrixPosition(light.matrixWorld);
      if (isAmbientLight) { above.add(own); below.add(own); }
      if (isHemisphereLight) {
        const share = 0.5 + 0.5 * from.normalize().y;
        ground.copy(groundColor).multiplyScalar(light.intensity);
        above.add(ground.clone().lerp(own, share));
        below.add(own.lerp(ground, share));
      }
      if (isLightProbe) for (const [sum, y] of [[above, 1], [below, -1]] as const) {
        sh.getIrradianceAt(from.set(0, y, 0), to).multiplyScalar(light.intensity);
        sum.add(own.setRGB(...to.toArray()));
      }
      if (isDirectionalLight) sun.add(own.multiplyScalar(Math.max(from.sub(to.setFromMatrixPosition(target.matrixWorld)).normalize().y, 0)));
    }
  };
  const node = (value: Color): Node => tsl.uniform(value).onRenderUpdate(() => { read(); return value; });
  return { above: node(above), below: node(below), sun: node(sun) };
}

/** Lights `material` as `./light`'s `lightTree` does, in node form. */
export function lightNodes(material: MeshStandardMaterial, rows: LightRows, tsl: Tsl): void {
  const t = tsl as unknown as Record<string, Node>;
  const row = Object.fromEntries(Object.entries(rows).map(([name, { value }]) => [name, t.uniform(value)]));
  const shade = t.attribute("aShade", "vec2"), hidden = shade.x, { normalWorld } = t;
  // A fruit's skin (`./fruit`) lets no light through: it is lit as wood is.
  const kind = t.Fn(({ geometry }: Builder) => geometry.hasAttribute("aFruitSkin") ? shade.y.mul(t.attribute("aFruitSkin", "float").oneMinus()) : shade.y)();
  Object.assign(material, {
    // A leaf reads its shadow a step toward the light, as `SHADOW` of `./light`:
    // Three.js then steps along the normal, whichever way the leaf faces. It
    // takes one such place for every light, so beside a second light with a
    // shadow a leaf keeps Three.js's own step.
    receivedShadowPositionNode: t.Fn((builder: Builder) => {
      const [light, other] = builder.lightsNode.getLights().filter(l => l.castShadow) as DirectionalLight[];
      if (other || !light?.isDirectionalLight) return t.positionWorld;
      const away = kind.greaterThan(0.25).and(t.normalView.dot(t.lightTargetDirection(light)).lessThan(0));
      return t.positionWorld.sub(normalWorld.mul(t.select(away, t.reference("normalBias", "float", light.shadow).mul(2), 0)));
    })(),
    setupLightingModel(this: object, builder: Builder): LightingModel {
      const model: LightingModel = Object.getPrototypeOf(this).setupLightingModel.call(this, builder);
      const ask = functions(tsl, builder.renderer.backend.isWebGPUBackend === true);
      const { normalView, positionViewDirection: eye, diffuseContribution: colour } = t;
      const { start, direct, indirect } = Object.getPrototypeOf(model) as LightingModel;
      let passed: Node, sunlit: Node;
      model.start = b => {
        const leaf = kind.greaterThan(0.75), either = (a: Node, b: Node) => t.select(leaf, a, b);
        const back = ask.tree_back(colour, either(row.treeLeaf, row.treePetalThrough.xyz), either(row.treeLeafBack, row.treePetalBack),
          row.treePetalEye, either(t.float(0), t.vertexColor().w.oneMinus()));
        colour.assign(t.select(kind.greaterThan(0.25).and(t.frontFacing.not()), back, colour));
        passed = ask.tree_tissue(kind, row.treeLeafThrough, row.treePetalThrough, row.treeTissue.x).toVar();
        sunlit = t.vec3(0).toVar();
        start.call(model, b);
      };
      model.direct = (input, b) => {
        direct.call(model, input, b);
        const { lightDirection, lightColor, reflectedLight } = input;
        const through = ask.tree_through(kind, colour, passed, normalView, eye, lightDirection, row.treeRows.w, row.treeTissue.y);
        reflectedLight.directDiffuse.addAssign(through.mul(lightColor).mul(1 / Math.PI));
        sunlit.addAssign(normalView.dot(lightDirection).clamp().mul(lightColor));
      };
      model.indirect = b => {
        const { radiance, irradiance, iblIrradiance, reflectedLight } = b.context;
        const { above, below, sun } = level(tsl, b.lightsNode.getLights());
        const environment = around(t, b);
        const taken = ask.tree_ambient(kind, hidden, normalWorld.y, colour, passed,
          t.select(kind.greaterThan(0.25).and(kind.lessThan(0.75)), row.treePetalThrough.xyz, row.treeLeaf), row.treeRows, row.treeTissue.y, row.treeTissue.z,
          irradiance.add(iblIrradiance), environment(1).add(above), environment(-1).add(below), sun, sunlit.y.div(sun.y.max(1e-6)).clamp()).toVar();
        irradiance.assign(t.vec3(0));
        iblIrradiance.assign(t.vec3(0));
        radiance.mulAssign(ask.tree_reflected(kind, hidden, row.treeRows, row.treeTissue.w));
        reflectedLight.indirectDiffuse.addAssign(taken.mul(1 / Math.PI));
        indirect.call(model, b);
      };
      return model;
    },
  });
}

/** The environment's light on a level face, turned up (1) or down (-1). */
function around(t: Record<string, Node>, { material, environmentNode }: Builder): (y: number) => Node {
  const source: Node = material.envNode ?? environmentNode, texture: Texture | undefined = source?.value;
  if (!texture) return () => t.vec3(0);
  return y => t.pmremTexture(texture, t.vec3(0, y, 0), t.float(1)).mul(Math.PI).mul(t.materialEnvIntensity);
}
