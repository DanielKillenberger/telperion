/* One sun over the trees and the game's own things. Telperion fits the sun's
 * two maps; Three.js draws what the game casts into two depth maps under the
 * same matrices; Telperion joins them with the trees'. Trees are lit through
 * the joined maps, and `shadowNode` lights the game's materials through them,
 * so a tree shades the ground and the boxes, and a box shades the trees. */
import {
  type DepthTexture as Depth, DepthTexture, DoubleSide, FloatType, LessEqualCompare, LinearFilter, Matrix4, OrthographicCamera, RenderTarget, type Scene, WebGPUCoordinateSystem,
} from "three";
import { MeshBasicNodeMaterial, type WebGPURenderer } from "three/webgpu";
import { Fn, float, max, min, mix, normalWorld, positionWorld, smoothstep, step, texture, uniform, vec2, vec4 } from "three/tsl";
import type { WebForestRenderer } from "@telperion/render/bindings";
import type { GPUTexture } from "./gpu";
import { externalDepth } from "./picture";

const SIZE = 2048;

/** One of the sun's maps: the game's side of it, and how a point is read in it. */
class Cascade {
  readonly camera = new OrthographicCamera();
  readonly target = new RenderTarget(SIZE, SIZE, { depthTexture: new DepthTexture(SIZE, SIZE, FloatType) });
  readonly matrix = uniform(new Matrix4());
  readonly offset = uniform(0);
  joined: Depth | undefined;

  constructor() {
    this.camera.matrixAutoUpdate = false;
    this.camera.coordinateSystem = WebGPUCoordinateSystem;
  }

  fit(matrix: Float32Array, offset: number): void {
    this.matrix.value.fromArray(matrix);
    this.camera.projectionMatrix.fromArray(matrix);
    this.camera.projectionMatrixInverse.copy(this.camera.projectionMatrix).invert();
    this.offset.value = offset;
  }

  take(joined: GPUTexture): void {
    this.joined = Object.assign(externalDepth(joined), {
      compareFunction: LessEqualCompare, minFilter: LinearFilter, magFilter: LinearFilter,
    });
  }

  /** Where the point stands in the map: across, down and away from the sun. */
  place() {
    const clip = this.matrix.mul(vec4(positionWorld.add(normalWorld.mul(this.offset)), 1));
    return { uv: vec2(clip.x.mul(0.5).add(0.5), clip.y.mul(-0.5).add(0.5)), z: clip.z };
  }

  /** The share of the sun that reaches it, over four spread taps. */
  lit({ uv, z }: ReturnType<Cascade["place"]>) {
    const tap = (x: number, y: number) => texture(this.joined!, uv.add(vec2(x / SIZE, y / SIZE))).compare(z) as unknown as ReturnType<typeof float>;
    return tap(0.75, 0.25).add(tap(-0.25, 0.75)).add(tap(-0.75, -0.25)).add(tap(0.25, -0.75)).mul(0.25);
  }
}

export class SharedSun {
  private readonly wide = new Cascade();
  private readonly near = new Cascade();
  private readonly nearUsed = uniform(0);
  private readonly caster = new MeshBasicNodeMaterial({
    side: DoubleSide, polygonOffset: true, polygonOffsetFactor: 2, polygonOffsetUnits: 4,
  });
  /** For `light.shadow.shadowNode`, once `join` has run. */
  shadowNode: unknown;

  constructor(private readonly renderer: WebGPURenderer, private readonly forest: WebForestRenderer) {
    this.caster.colorWrite = false;
  }

  /** Draws the game's casters under the sun of the frame about to be drawn. */
  cast(scene: Scene): void {
    const told = this.forest.lights();
    this.wide.fit(told.subarray(0, 16), told[33]);
    this.near.fit(told.subarray(16, 32), told[34]);
    this.nearUsed.value = told[32];
    const { renderer } = this;
    const { background, overrideMaterial, environment } = scene;
    const target = renderer.getRenderTarget();
    Object.assign(scene, { background: null, environment: null, overrideMaterial: this.caster });
    renderer.setRenderObjectFunction((object, ...rest) => {
      if (object.castShadow) renderer.renderObject(object, ...rest);
    });
    for (const cascade of told[32] > 0 ? [this.wide, this.near] : [this.wide]) {
      renderer.setRenderTarget(cascade.target);
      renderer.render(scene, cascade.camera);
    }
    renderer.setRenderTarget(target);
    renderer.setRenderObjectFunction(null);
    Object.assign(scene, { background, environment, overrideMaterial });
    if (!this.shadowNode) this.join();
  }

  private join(): void {
    for (const { target } of [this.wide, this.near]) this.renderer.initRenderTarget(target);
    const maps = [this.wide, this.near].map(({ target }) =>
      (this.renderer.backend as unknown as { get(of: object): { texture: GPUTexture } }).get(target.depthTexture!).texture);
    const [wide, near] = this.forest.joinShade(maps[0], maps[1]) as GPUTexture[];
    this.wide.take(wide);
    this.near.take(near);
    this.shadowNode = this.node();
  }

  /** `forest_sunlight.wgsl` for the game's materials: the near map where it
   * holds the point, eased into the wide one at its rim. */
  private node() {
    return Fn(() => {
      const wide = this.wide.place(), near = this.near.place();
      const rim = (uv: typeof wide.uv) => min(min(uv.x, uv.x.oneMinus()), min(uv.y, uv.y.oneMinus()));
      const within = step(0, rim(wide.uv)).mul(step(0, wide.z)).mul(step(wide.z, 1));
      const far = max(this.wide.lit(wide), within.oneMinus());
      const share = smoothstep(0.02, 0.14, rim(near.uv)).mul(step(0, near.z)).mul(step(near.z, 1)).mul(this.nearUsed);
      return mix(far, this.near.lit(near), share);
    })();
  }
}
