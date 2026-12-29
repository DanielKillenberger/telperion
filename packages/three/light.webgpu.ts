/* The crown's light (`./light`) under `WebGPURenderer`, whose materials are
 * node graphs: the same functions, in WGSL, or in GLSL where the renderer
 * falls back to WebGL 2, asked from inside Three.js's own lighting model.
 *
 * `WebGPURenderer` copies a standard material's own properties onto the node
 * material it draws with, `setupLightingModel` among them, so nothing here
 * imports `three/webgpu`; the caller hands over the `three/tsl` it uses. */
import { Color, ShaderChunk, Vector3, type Matrix4, type AmbientLight, type BufferGeometry, type DirectionalLight, type HemisphereLight, type Light, type LightProbe, type MeshStandardMaterial, type Texture } from "three";
import type * as TSL from "three/tsl";
import { LIGHT_GLSL, LIGHT_WGSL } from "./light.generated";
import { BLADE_STEP, type Blade } from "./leaf";
import type { LightRows } from "./light";
import type { Bark } from "./bark";
import type { Stalk } from "./stalk";
import { closeNodes, readable } from "./surface.webgpu";

type Tsl = typeof TSL;
/** A node of the graph. Three.js's own types name each kind of expression;
 * here only the calls between them matter. */
// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Node = any;
interface Builder { geometry: BufferGeometry; renderer: { backend: { isWebGPUBackend?: boolean } }; lightsNode: { getLights(): Light[] }; environmentNode?: Node; material: { envNode?: Node; flatShading?: boolean }; context: Record<string, Node> }
interface LightingModel { start(b: Builder): void; direct(input: Record<string, Node>, b: Builder): void; indirect(b: Builder): void }

/** What a placement's petals carry behind their colour (`packed` of `./cone`):
 * how large its scales are and how far they stand open. */
export function coneState(t: Record<string, Node>): { size: Node; open: Node } {
  const both = t.attribute("aPetal", "vec4").w, high = both.div(256).floor();
  return { size: both.sub(high.mul(256)).div(255), open: high.div(255) };
}
/** How much of a placement has become a cone. */
export const coneWood = (t: Record<string, Node>): Node => t.attribute("aStage", "vec4").x.div(coneState(t).size.max(1e-3)).clamp().oneMinus();
/** How much of the point is a scale's wood. */
export const scaleWood = (t: Record<string, Node>): Node => t.varying(t.select(t.attribute("aTurn", "vec3").length().greaterThan(0), coneWood(t), 0));

/** Which language a material was drawn in, once it was: WGSL, or GLSL where
 * the renderer fell back. What is fetched later comes in that one alone. */
export const DRAWN = new WeakMap<object, boolean>();

/** The generated functions as callable nodes, the shared ones included. */
function functions(tsl: Tsl, wgpu: boolean): Record<string, Node> {
  const parts = wgpu ? LIGHT_WGSL.split(/^(?=fn )/m) : readable(LIGHT_GLSL).split(/^(?=(?!return)\w+ \w+\()/m);
  const asked = /^(?:fn|\w+) (tree_(?:pigment|leaf|round|shoot|facing|tissue|through|within|ambient|reflected))\(/;
  const shared = parts.filter(part => !asked.test(part)).join("");
  const include = [(wgpu ? tsl.wgsl : tsl.glsl)(shared)];
  return Object.fromEntries(parts.flatMap(part => {
    const name = asked.exec(part)?.[1];
    return name ? [[name, (wgpu ? tsl.wgslFn : tsl.glslFn)(part, include)]] : [];
  }));
}

/** Whether this Three.js lights its materials with a `LightProbe`. 0.188 no
 * longer does and says so on the console: it must not light the tree alone. */
const PROBES = ShaderChunk.lights_pars_begin.includes("getLightProbeIrradiance");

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
      if (isLightProbe && PROBES) for (const [sum, y] of [[above, 1], [below, -1]] as const) {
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
export function lightNodes(
  material: MeshStandardMaterial, rows: LightRows, tsl: Tsl, maps: { bark?: Bark & { rows: Matrix4[] }; leaf?: Blade; stalk?: Stalk } = {},
): void {
  const t = tsl as unknown as Record<string, Node>;
  const row = Object.fromEntries(Object.entries(rows).map(([name, { value }]) => [name, t.uniform(value)]));
  const shade = t.attribute("aShade", "vec4"), hidden = shade.x, { normalWorld } = t;
  const place = t.Fn(({ geometry }: Builder) => geometry.hasAttribute("aAlong") ? t.attribute("aAlong", "vec3") : t.vec3(0))(), along = place.x;
  const within = t.Fn(({ geometry }: Builder) => geometry.hasAttribute("aWithin") ? t.attribute("aWithin", "vec4").w : t.float(1))();
  // A fruit's skin stands past every petal and is lit as wood, as in `./light`.
  // So is a cone's scale once more of it is wood than petal.
  const wood = t.Fn(({ geometry }: Builder) => geometry.hasAttribute("aTurn") ? scaleWood(t) : t.float(0))();
  const kind = t.select(along.greaterThan(1).or(wood.greaterThan(0.5)), 0, shade.y);
  const draws = t.varying(shade.zw.add(place.z.floor().mul(t.vec2(...BLADE_STEP))).fract());
  // A coarser level's flat blade is lit as the round needles it stands for, as in `./light`.
  const flat = place.z.fract().mul(4).round(), front = flat.equal(1).or(flat.notEqual(2).and(t.frontFacing));
  // Which stalk the point is on, as `./stalk` laid it: none, the stalk or its cup.
  const which = t.Fn(() => maps.stalk?.laid ? t.varyingProperty("float", "vStalk") : t.float(0))(), stem = which.greaterThan(0.5);
  const stalkColours = maps.stalk?.colours.map(colour => t.uniform(colour));
  const made = new Map<boolean, Record<string, Node>>();
  const asked = (wgpu: boolean) => {
    const own = made.get(wgpu) ?? functions(tsl, wgpu);
    made.set(wgpu, own);
    return own;
  };
  // Read inside the triangle, as `inside` of `./light` says.
  const inside = t.varying(t.transformNormalToView(t.normalLocal)).setInterpolation("perspective", "centroid");
  const given = (of: Node): Node => t.Fn(({ material: { flatShading } }: Builder) => flatShading ? t.normalViewGeometry : of)().mul(t.faceDirection);
  // `given(inside)` keeps its length: how fast it turns tells a shoot's width.
  const seen = given(inside.normalize());
  const shoots = new Map<boolean, Node>();
  const shoot = (wgpu: boolean): Node => {
    const own = shoots.get(wgpu) ?? asked(wgpu).tree_shoot(kind, given(inside), t.positionViewDirection);
    shoots.set(wgpu, own);
    return own;
  };
  const normal = (wgpu: boolean) => t.select(flat.greaterThan(0), asked(wgpu).tree_round(seen, t.positionView, t.positionViewDirection, place.xy),
    asked(wgpu).tree_facing(seen, t.positionViewDirection, shoot(wgpu)));
  const { normalNode, close } = maps.bark || maps.leaf ? closeNodes(tsl, maps, row, kind, draws, hidden, asked, front, normal)
    : { normalNode: t.Fn((b: Builder) => normal(b.renderer.backend.isWebGPUBackend === true))(), close: undefined };
  Object.assign(material, {
    normalNode,
    // A leaf reads its shadow a step toward the light, as `SHADOW` of `./light`:
    // Three.js then steps along the normal, whichever way the leaf faces. It
    // takes one such place for every light, so beside a second light with a
    // shadow a leaf keeps Three.js's own step.
    receivedShadowPositionNode: t.Fn((builder: Builder) => {
      const [light, other] = builder.lightsNode.getLights().filter(l => l.castShadow) as DirectionalLight[];
      if (other || !light?.isDirectionalLight) return t.positionWorld;
      const away = kind.greaterThan(0.25).and(seen.dot(t.lightTargetDirection(light)).lessThan(0));
      return t.positionWorld.sub(t.vec4(seen, 0).mul(t.cameraViewMatrix).xyz.mul(t.select(away, t.reference("normalBias", "float", light.shadow).mul(2), 0)));
    })(),
    setupLightingModel(this: object, builder: Builder): LightingModel {
      const model: LightingModel = Object.getPrototypeOf(this).setupLightingModel.call(this, builder);
      const wgpu = builder.renderer.backend.isWebGPUBackend === true, ask = asked(wgpu);
      DRAWN.set(material, wgpu);
      const { normalView, positionViewDirection: eye, diffuseContribution: colour } = t;
      const { start, direct, indirect } = Object.getPrototypeOf(model) as LightingModel;
      let passed: Node, sunlit: Node;
      model.start = b => {
        // The maps are read where the normal is: before anything else asks of them.
        if (close) t.normalView.toStack();
        const pigment = ask.tree_pigment(kind, front, row.treeLeaf, row.treeLeafBack, row.treePetalThrough.xyz, row.treePetalBack,
          row.treePetalEye, along, t.fwidth(along), draws, row.treeVariation, row.treeEdge.w, hidden);
        colour.assign(t.select(kind.greaterThan(0.25), t.mix(pigment.mul(t.materialColor.xyz), colour, wood), colour));
        for (const mirrored of [t.specularColor, t.specularColorBlended]) mirrored.assign(t.mix(mirrored, t.vec3(1e-4), wood));
        if (close) {
          colour.assign(t.mix(colour, close.colour, close.shown));
          t.roughness.assign(t.roughness.add(close.rough.sub(t.materialRoughness).mul(close.shown)).clamp(0.0525, 1));
          for (const mirrored of [t.specularColor, t.specularColorBlended]) mirrored.assign(t.vec3(close.mirror));
        }
        if (stalkColours) {
          colour.assign(t.select(stem, t.select(which.greaterThan(1.0001), stalkColours[1], stalkColours[0]).mul(t.materialColor.xyz), colour));
          for (const mirrored of [t.specularColor, t.specularColorBlended]) mirrored.assign(t.select(stem, t.vec3(1e-4), mirrored));
        }
        passed = ask.tree_tissue(kind, row.treeLeafThrough, row.treePetalThrough, close?.thick ?? row.treeTissue.x).mul(t.select(stem, 0, 1)).toVar();
        sunlit = t.vec3(0).toVar();
        start.call(model, b);
      };
      const first = builder.lightsNode.getLights().find(l => (l as DirectionalLight).isDirectionalLight);
      model.direct = (input, b) => {
        const { lightDirection, reflectedLight } = input;
        const share = close && (input.lightNode?.light === first ? close.open.mul(close.self) : close.open);
        const inside = ask.tree_within(within, eye, lightDirection);
        const lightColor = input.lightColor.mul(share ? share.mul(inside) : inside).toVar();
        direct.call(model, { ...input, lightColor }, b);
        const through = ask.tree_through(kind, colour, passed, normalView, eye, lightDirection, row.treeRows.w, row.treeTissue.y, shoot(wgpu));
        reflectedLight.directDiffuse.addAssign(through.mul(lightColor).mul(1 / Math.PI));
        sunlit.addAssign(normalView.dot(lightDirection).clamp().mul(lightColor));
      };
      model.indirect = b => {
        // Three.js 0.187 keeps an environment's light apart as `iblIrradiance`; from 0.188 on `irradiance` holds it.
        const { radiance, irradiance, iblIrradiance = t.vec3(0).toVar(), ambientOcclusion, reflectedLight } = b.context;
        const { above, below, sun } = level(tsl, b.lightsNode.getLights());
        const environment = around(t, b);
        // A stalk is lit as green tissue among its flowers, not as a petal.
        const taken = ask.tree_ambient(t.select(stem, 1, kind), hidden, normalWorld.y, colour, passed,
          t.select(kind.greaterThan(0.25).and(kind.lessThan(0.75)), row.treePetalThrough.xyz, row.treeLeaf), row.treeRows, row.treeTissue.y, row.treeTissue.z,
          irradiance.add(iblIrradiance), environment(1).add(above), environment(-1).add(below), sun, sunlit.y.div(sun.y.max(1e-6)).clamp()).toVar();
        irradiance.assign(t.vec3(0));
        iblIrradiance.assign(t.vec3(0));
        const reflected = ask.tree_reflected(kind, hidden, row.treeRows, close ? close.sheen.mul(0.04).div(close.mirror) : row.treeTissue.w);
        radiance.mulAssign((close ? reflected.mul(close.open) : reflected).mul(t.select(stem, 0, 1)));
        indirect.call(model, b);
        // After Three.js's own step, whose occlusion meets only its own light from 0.188 on.
        reflectedLight.indirectDiffuse.addAssign((close ? taken.mul(close.open) : taken).mul(ambientOcclusion).mul(1 / Math.PI));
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
